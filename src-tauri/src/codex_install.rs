//! The "Install Codex" button: runs OpenAI's own installer (`chatgpt.com/codex/install.sh`, the
//! command its README gives for macOS) without a terminal. It needs neither Node nor an admin
//! password: it downloads the release, checks its SHA-256, keeps it under `~/.codex/packages`, links
//! `~/.local/bin/codex` to it and adds that folder to PATH in the login profile when it is missing.
//!
//! The installer prints its steps but nothing while it downloads (~170 MB), so the size of the
//! archive it is writing is what shows the download moving.

use anyhow::{Context, Result};
use serde::Serialize;
use std::fs::{self, File};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime};

/// Pushed to the windows while an install runs.
pub const EVENT: &str = "codex-install-progress";

const INSTALLER_URL: &str = "https://chatgpt.com/codex/install.sh";
/// The installer gives up on OpenAI's server after 5 minutes and retries from GitHub with no limit
/// of its own, so a dead connection has to be cut off here.
const TIMEOUT: Duration = Duration::from_secs(30 * 60);
const POLL_EVERY: Duration = Duration::from_millis(400);
/// Read by the installer. Whatever the app inherited must not change what gets installed or where.
/// `CODEX_HOME` matters most: in a terminal synced to an account it is that account's profile dir,
/// and Codex installed in there would disappear when the account is deleted.
const INSTALLER_ENV: [&str; 7] = [
    "CODEX_HOME",
    "CODEX_RELEASE",
    "CODEX_INSTALL_DIR",
    "CODEX_INSTALL_DAEMON_ONLY",
    "CODEX_INSTALL_DEFER_SELECTION",
    "CODEX_INSTALL_IF_LATEST",
    "CODEX_INSTALL_IF_CURRENT",
];

static RUNNING: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum InstallPhase {
    Preparing,
    Downloading,
    Installing,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallProgress {
    pub phase: InstallPhase,
    /// The Codex version being installed, once the installer has looked it up.
    pub version: Option<String>,
    /// Bytes of the package downloaded so far.
    pub downloaded: u64,
}

/// Install the latest Codex CLI for the user whose home is `home`. Blocks until it is done and
/// returns the path of the `codex` command.
pub fn install(home: &Path, on_progress: impl Fn(InstallProgress)) -> Result<PathBuf> {
    if RUNNING.swap(true, Ordering::SeqCst) {
        anyhow::bail!("Codex is already being installed");
    }
    let _running = OnDrop(|| RUNNING.store(false, Ordering::SeqCst));

    let mut progress = InstallProgress {
        phase: InstallPhase::Preparing,
        version: None,
        downloaded: 0,
    };
    on_progress(progress.clone());

    let work = std::env::temp_dir().join(format!("ai-switcher-codex-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&work).context("Couldn't create a temporary folder")?;
    let _cleanup = OnDrop(|| {
        let _ = fs::remove_dir_all(&work);
    });
    let script = work.join("install.sh");
    let steps = work.join("steps.log");
    let errors = work.join("errors.log");
    fs::write(&script, download_installer()?)?;

    let mut command = Command::new("/bin/sh");
    for name in INSTALLER_ENV {
        command.env_remove(name);
    }
    let started = SystemTime::now();
    let mut child = command
        .arg(&script)
        .current_dir(home)
        .env("HOME", home)
        .env("CODEX_NON_INTERACTIVE", "1")
        .stdin(Stdio::null())
        .stdout(File::create(&steps)?)
        .stderr(File::create(&errors)?)
        // Its own process group, so a timeout also stops the download it started.
        .process_group(0)
        .spawn()
        .context("Couldn't start the Codex installer")?;

    let deadline = Instant::now() + TIMEOUT;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() > deadline {
            let _ = Command::new("/bin/kill")
                .args(["-TERM", "--", &format!("-{}", child.id())])
                .status();
            let _ = child.wait();
            anyhow::bail!("Installing Codex took too long and was stopped. Try again.");
        }
        let log = fs::read_to_string(&steps).unwrap_or_default();
        let next = read_progress(&log, || archive_size(&std::env::temp_dir(), started), &progress);
        if next != progress {
            progress = next;
            on_progress(progress.clone());
        }
        std::thread::sleep(POLL_EVERY);
    };

    let binary = home.join(".local/bin/codex");
    // The installer can also stop early with exit code 0, so look for the command itself too.
    if !status.success() || !binary.exists() {
        let log = fs::read_to_string(&errors).unwrap_or_default();
        match failure_reason(&log) {
            Some(reason) => anyhow::bail!("The Codex installer failed: {reason}"),
            None => anyhow::bail!("The Codex installer failed ({status})"),
        }
    }
    Ok(binary)
}

/// Fetched with the system curl, like the installer's own downloads, so both go through the same
/// proxy and certificate settings.
fn download_installer() -> Result<Vec<u8>> {
    let output = Command::new("/usr/bin/curl")
        .args(["-fsSL", "--proto", "=https", "--connect-timeout", "15", "--max-time", "60"])
        .arg(INSTALLER_URL)
        .output()
        .context("Couldn't run curl to download the Codex installer")?;
    if !output.status.success() {
        anyhow::bail!("Couldn't download the Codex installer. Check the internet connection and try again.");
    }
    // A hotel/office login page answers 200 with HTML; never hand that to the shell.
    if !output.stdout.starts_with(b"#!/bin/sh") {
        anyhow::bail!("chatgpt.com answered with something that is not the Codex installer. Check the internet connection and try again.");
    }
    Ok(output.stdout)
}

/// What the installer is doing, from the steps it has printed. `archive` is only asked while a
/// download is running.
fn read_progress(
    log: &str,
    archive: impl FnOnce() -> Option<u64>,
    previous: &InstallProgress,
) -> InstallProgress {
    let version = log
        .lines()
        .find_map(|line| line.strip_prefix("==> Resolved version: "))
        .map(|version| version.trim().to_string());
    if log.contains("==> Installing standalone package") {
        return InstallProgress {
            phase: InstallPhase::Installing,
            version,
            downloaded: previous.downloaded,
        };
    }
    if log.contains("==> Downloading Codex CLI") {
        return InstallProgress {
            phase: InstallPhase::Downloading,
            version,
            downloaded: archive().unwrap_or(previous.downloaded),
        };
    }
    InstallProgress {
        phase: InstallPhase::Preparing,
        version,
        downloaded: 0,
    }
}

/// Size of the package the installer is writing: the largest `<temp>/tmp.XXXX/codex-*` (`mktemp -d`).
/// Not matched by extension: 0.178's installer saves the package under its checksum file's name.
/// Files from before this install are someone else's. `None` when there is nothing yet.
fn archive_size(temp: &Path, since: SystemTime) -> Option<u64> {
    fs::read_dir(temp)
        .ok()?
        .flatten()
        .filter(|dir| dir.file_name().to_string_lossy().starts_with("tmp."))
        .filter_map(|dir| fs::read_dir(dir.path()).ok())
        .flat_map(|files| files.flatten())
        .filter(|file| file.file_name().to_string_lossy().starts_with("codex-"))
        .filter_map(|file| file.metadata().ok())
        .filter(|meta| meta.modified().is_ok_and(|at| at >= since))
        .map(|meta| meta.len())
        .max()
}

/// The line that says why the installer stopped: its last error, not its warnings or the two
/// checksums it lists under a mismatch.
fn failure_reason(errors: &str) -> Option<String> {
    errors
        .lines()
        .map(str::trim)
        .rfind(|line| {
            !line.is_empty()
                && !["WARNING:", "expected:", "actual:"]
                    .iter()
                    .any(|prefix| line.starts_with(prefix))
        })
        .map(str::to_string)
}

struct OnDrop<F: FnMut()>(F);

impl<F: FnMut()> Drop for OnDrop<F> {
    fn drop(&mut self) {
        (self.0)();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start() -> InstallProgress {
        InstallProgress {
            phase: InstallPhase::Preparing,
            version: None,
            downloaded: 0,
        }
    }

    #[test]
    fn progress_follows_the_installer_steps() {
        let mut log = String::new();
        assert_eq!(read_progress(&log, || Some(9), &start()), start());

        log.push_str("==> Installing Codex CLI\n==> Detected platform: macOS (Apple Silicon)\n==> Resolved version: 0.178.0\n");
        let preparing = read_progress(&log, || Some(9), &start());
        assert_eq!(preparing.phase, InstallPhase::Preparing);
        assert_eq!(preparing.version.as_deref(), Some("0.178.0"));

        log.push_str("==> Downloading Codex CLI\n");
        let downloading = read_progress(&log, || Some(1_000), &preparing);
        assert_eq!(downloading.phase, InstallPhase::Downloading);
        assert_eq!(downloading.downloaded, 1_000);
        // A read that finds no archive must not send the number back to zero.
        assert_eq!(read_progress(&log, || None, &downloading), downloading);

        log.push_str("==> Installing standalone package to /Users/me/.codex/packages/standalone/releases/x\n");
        let installing = read_progress(&log, || None, &downloading);
        assert_eq!(installing.phase, InstallPhase::Installing);
        assert_eq!(installing.version.as_deref(), Some("0.178.0"));
    }

    #[test]
    fn failure_reason_is_the_last_real_error() {
        let log = "curl: (6) Could not resolve host: releases.openai.com\n\
                   WARNING: releases.openai.com is unavailable; falling back to GitHub Releases.\n\
                   Could not fetch GitHub release metadata for Codex latest.\n";
        assert_eq!(
            failure_reason(log).as_deref(),
            Some("Could not fetch GitHub release metadata for Codex latest.")
        );
        let mismatch = "Downloaded Codex archive checksum did not match expected digest.\n\
                        expected: aa\nactual:   bb\n";
        assert_eq!(
            failure_reason(mismatch).as_deref(),
            Some("Downloaded Codex archive checksum did not match expected digest.")
        );
        assert_eq!(failure_reason("WARNING: only a warning\n"), None);
    }

    #[test]
    fn archive_size_only_counts_this_install() {
        let temp = std::env::temp_dir().join(format!("aisw_codex_size_{}", std::process::id()));
        let dir = temp.join("tmp.abc");
        fs::create_dir_all(&dir).unwrap();
        fs::create_dir_all(temp.join("other")).unwrap();
        fs::write(dir.join("codex-package_SHA256SUMS"), [0u8; 64]).unwrap();
        fs::write(dir.join("codex-package-aarch64-apple-darwin.tar.gz"), [0u8; 500]).unwrap();
        fs::write(dir.join("unrelated"), [0u8; 700]).unwrap();
        fs::write(temp.join("other/codex-package-x.tar.gz"), [0u8; 900]).unwrap();

        let now = SystemTime::now();
        assert_eq!(archive_size(&temp, now - Duration::from_secs(60)), Some(500));
        assert_eq!(archive_size(&temp, now + Duration::from_secs(60)), None);
        let _ = fs::remove_dir_all(&temp);
    }

    /// The real thing, into a throwaway home: downloads ~170 MB.
    /// `cargo test installs_codex_for_real -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn installs_codex_for_real() {
        let home = std::env::temp_dir().join(format!("aisw_codex_home_{}", std::process::id()));
        let trap = home.join("account-profile");
        fs::create_dir_all(&trap).unwrap();
        // As if the app was started from a terminal synced to an account.
        std::env::set_var("CODEX_HOME", &trap);
        std::env::set_var("SHELL", "/bin/zsh");
        let seen = std::sync::Mutex::new(Vec::new());
        let binary = install(&home, |progress| {
            println!("{progress:?}");
            seen.lock().unwrap().push(progress);
        });
        std::env::remove_var("CODEX_HOME");

        let binary = binary.unwrap();
        assert_eq!(binary, home.join(".local/bin/codex"));
        let version = Command::new(&binary).arg("--version").output().unwrap();
        println!("{}", String::from_utf8_lossy(&version.stdout));
        assert!(version.status.success());
        assert!(fs::canonicalize(&binary)
            .unwrap()
            .starts_with(fs::canonicalize(home.join(".codex/packages/standalone/releases")).unwrap()));
        assert_eq!(fs::read_dir(&trap).unwrap().count(), 0, "installed into the account");
        println!("{}", fs::read_to_string(home.join(".zprofile")).unwrap_or_default());

        let seen = seen.into_inner().unwrap();
        assert!(seen.iter().any(|p| p.phase == InstallPhase::Downloading && p.downloaded > 0));
        assert!(seen.iter().any(|p| p.phase == InstallPhase::Installing));
        let _ = fs::remove_dir_all(&home);
    }
}

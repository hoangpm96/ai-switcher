//! Passive quota feed from running Claude Code sessions.
//!
//! Claude Code hands its statusline command a JSON document on stdin after every assistant message,
//! and for subscription logins that document carries `rate_limits.five_hour` / `rate_limits.seven_day`
//! (`used_percentage` 0–100, `resets_at` epoch seconds) — the numbers it already got from the API
//! response headers. A tiny statusline script saves that document into the session's own config
//! dir, and `quota.rs` reads it back: an account in use then updates after every message without a
//! single request to the rate-limited usage endpoint.
//!
//! Opt-in (Settings): enabling writes `statusLine` into the default config dir's `settings.json`,
//! which the OAuth accounts share by symlink. An existing statusline command is kept — the script
//! runs it and prints its output — and is put back when the feed is turned off.

use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

/// File the script writes inside each config dir (`$CLAUDE_CONFIG_DIR`, or `~/.claude`).
pub(crate) const SNAPSHOT_FILE: &str = ".ai-switcher-statusline.json";
const SCRIPT_NAME: &str = "ai-switcher-statusline";

/// Where the statusline script lives — next to the per-account launchers.
pub(crate) fn script_path() -> PathBuf {
    crate::tools::home_dir().join(".local/bin").join(SCRIPT_NAME)
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

/// The `statusLine.command` value that runs our script.
fn command_for(script: &Path) -> String {
    shell_quote(&script.to_string_lossy())
}

fn is_our_command(command: &str) -> bool {
    command.contains(SCRIPT_NAME)
}

/// The script. It needs nothing beyond `/bin/sh`: no JSON parsing here — the whole stdin document is
/// saved (only once it carries `rate_limits`, so a session that has not answered yet cannot wipe
/// another session's numbers) and the app does the parsing. Written to a temp file and renamed so a
/// reader never sees half a document. With no previous statusline it prints nothing, which leaves the
/// status row blank.
fn script_body(original_command: Option<&str>) -> String {
    let mut body = format!(
        r#"#!/bin/sh
# Installed by AI Account Switcher (Settings > Quota). Saves the quota numbers Claude Code
# already holds so the app can show them without calling Anthropic's usage endpoint.
# Turn it off in the app's Settings; do not edit — the app rewrites this file.
input=$(cat)
case "$input" in
  *'"rate_limits"'*)
    dir="${{CLAUDE_CONFIG_DIR:-$HOME/.claude}}"
    tmp="$dir/{SNAPSHOT_FILE}.$$"
    if (umask 077; printf '%s' "$input" > "$tmp") 2>/dev/null; then
      mv -f "$tmp" "$dir/{SNAPSHOT_FILE}" 2>/dev/null || rm -f "$tmp" 2>/dev/null
    fi
    ;;
esac
"#
    );
    match original_command {
        Some(original) => {
            body.push_str("# The statusline that was configured before — still shown.\n");
            body.push_str(&format!(
                "printf '%s' \"$input\" | sh -c {}\n",
                shell_quote(original)
            ));
        }
        None => body.push_str("exit 0\n"),
    }
    body
}

fn write_script(script: &Path, original_command: Option<&str>) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    if let Some(parent) = script.parent() {
        fs::create_dir_all(parent)?;
    }
    let body = script_body(original_command);
    if fs::read_to_string(script).ok().as_deref() != Some(body.as_str()) {
        fs::write(script, body)?;
    }
    fs::set_permissions(script, fs::Permissions::from_mode(0o755))?;
    Ok(())
}

fn read_settings(settings: &Path) -> Result<serde_json::Value> {
    match fs::read_to_string(settings) {
        Ok(text) if text.trim().is_empty() => Ok(serde_json::json!({})),
        Ok(text) => {
            let value: serde_json::Value = serde_json::from_str(&text)
                .with_context(|| format!("{} is not valid JSON", settings.display()))?;
            anyhow::ensure!(
                value.is_object(),
                "{} is not a JSON object",
                settings.display()
            );
            Ok(value)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(serde_json::json!({})),
        Err(error) => Err(error).with_context(|| format!("couldn't read {}", settings.display())),
    }
}

/// Replace `settings.json` in one rename. Writes to the file a symlink points at (never replaces
/// the link itself) and keeps the file's permissions.
fn write_settings(settings: &Path, value: &serde_json::Value) -> Result<()> {
    let target = fs::canonicalize(settings).unwrap_or_else(|_| settings.to_path_buf());
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    let permissions = fs::metadata(&target).ok().map(|meta| meta.permissions());
    let mut text = serde_json::to_string_pretty(value)?;
    text.push('\n');
    let temporary = target.with_extension("json.ai-switcher-tmp");
    fs::write(&temporary, text)?;
    if let Some(permissions) = permissions {
        let _ = fs::set_permissions(&temporary, permissions);
    }
    fs::rename(&temporary, &target).inspect_err(|_| {
        let _ = fs::remove_file(&temporary);
    })?;
    Ok(())
}

fn current_command(value: &serde_json::Value) -> Option<&str> {
    value
        .get("statusLine")
        .and_then(|status| status.get("command"))
        .and_then(serde_json::Value::as_str)
}

/// Whether `settings.json` currently points its statusline at our script.
pub(crate) fn is_enabled(settings: &Path) -> bool {
    read_settings(settings)
        .ok()
        .as_ref()
        .and_then(current_command)
        .is_some_and(is_our_command)
}

/// What enabling found in `settings.json`.
pub(crate) enum Enabled {
    /// Our statusline was already configured; the caller's remembered original still applies.
    AlreadyOurs,
    /// Newly pointed at our script. Carries the command that was there before, if any.
    Installed { original_command: Option<String> },
}

/// Install the script and point `statusLine.command` at it. `remembered_original` is the command
/// saved by an earlier enable, used to rebuild the script when ours is already configured.
pub(crate) fn enable(
    settings: &Path,
    script: &Path,
    remembered_original: Option<&str>,
) -> Result<Enabled> {
    let mut value = read_settings(settings)?;
    let existing = current_command(&value).map(ToString::to_string);
    if existing.as_deref().is_some_and(is_our_command) {
        write_script(script, remembered_original)?;
        return Ok(Enabled::AlreadyOurs);
    }
    write_script(script, existing.as_deref())?;
    let command = command_for(script);
    let object = value.as_object_mut().context("settings is not an object")?;
    match object
        .get_mut("statusLine")
        .and_then(serde_json::Value::as_object_mut)
    {
        // Keep the user's other statusline options (padding, refreshInterval…).
        Some(status) => {
            status.insert("type".to_string(), "command".into());
            status.insert("command".to_string(), command.into());
        }
        None => {
            object.insert(
                "statusLine".to_string(),
                serde_json::json!({ "type": "command", "command": command }),
            );
        }
    }
    write_settings(settings, &value)?;
    Ok(Enabled::Installed {
        original_command: existing,
    })
}

/// Undo `enable`: put the previous command back (or drop `statusLine`) and delete the script. A
/// statusline the user has since pointed elsewhere is left alone.
pub(crate) fn disable(
    settings: &Path,
    script: &Path,
    original_command: Option<&str>,
) -> Result<()> {
    let mut value = read_settings(settings)?;
    if current_command(&value).is_some_and(is_our_command) {
        let object = value.as_object_mut().context("settings is not an object")?;
        match original_command {
            Some(original) => {
                if let Some(status) = object
                    .get_mut("statusLine")
                    .and_then(serde_json::Value::as_object_mut)
                {
                    status.insert("command".to_string(), original.into());
                }
            }
            None => {
                object.remove("statusLine");
            }
        }
        write_settings(settings, &value)?;
    }
    match fs::remove_file(script) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

/// One usage window as a session last saw it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SeenWindow {
    pub percent_used: f64,
    pub resets_at: chrono::DateTime<chrono::Utc>,
}

/// The newest numbers a session on this config dir saved.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SeenLimits {
    /// When the script wrote the file (its mtime).
    pub written_at: chrono::DateTime<chrono::Utc>,
    pub five_hour: SeenWindow,
    pub seven_day: SeenWindow,
}

fn seen_window(value: Option<&serde_json::Value>) -> Option<SeenWindow> {
    let value = value?;
    let percent_used = value.get("used_percentage")?.as_f64()?;
    let resets_at = value.get("resets_at")?;
    // Documented as epoch seconds; tolerate an ISO string in case a version differs.
    let resets_at = match resets_at.as_f64() {
        Some(seconds) => chrono::DateTime::from_timestamp(seconds as i64, 0)?,
        None => chrono::DateTime::parse_from_rfc3339(resets_at.as_str()?)
            .ok()?
            .with_timezone(&chrono::Utc),
    };
    Some(SeenWindow {
        percent_used,
        resets_at,
    })
}

/// Parse a saved statusline document. Both windows must be present and still running at `now`:
/// Claude Code drops a window once it resets, and a document missing one cannot stand in for a
/// full read.
pub(crate) fn parse_seen_limits(
    text: &str,
    written_at: chrono::DateTime<chrono::Utc>,
    now: chrono::DateTime<chrono::Utc>,
) -> Option<SeenLimits> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let limits = value.get("rate_limits")?;
    let five_hour = seen_window(limits.get("five_hour"))?;
    let seven_day = seen_window(limits.get("seven_day"))?;
    (five_hour.resets_at > now && seven_day.resets_at > now).then_some(SeenLimits {
        written_at,
        five_hour,
        seven_day,
    })
}

/// The numbers a running session saved for this config dir, if any are still meaningful.
pub(crate) fn read_seen_limits(config_dir: &Path) -> Option<SeenLimits> {
    let path = config_dir.join(SNAPSHOT_FILE);
    let written_at: chrono::DateTime<chrono::Utc> = fs::metadata(&path).ok()?.modified().ok()?.into();
    let now = chrono::Utc::now();
    // A file dated in the future (clock change) would look fresh forever — treat it as written now.
    parse_seen_limits(&fs::read_to_string(&path).ok()?, written_at.min(now), now)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ai-switcher-statusline-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn enable_then_disable_leaves_settings_as_they_were() {
        let dir = temp_dir("fresh");
        let settings = dir.join("settings.json");
        let script = dir.join("bin").join(SCRIPT_NAME);
        fs::write(&settings, "{\n  \"model\": \"opus\",\n  \"env\": {\"A\": \"1\"}\n}\n").unwrap();
        let before: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&settings).unwrap()).unwrap();

        assert!(!is_enabled(&settings));
        let Enabled::Installed { original_command } = enable(&settings, &script, None).unwrap()
        else {
            panic!("expected a fresh install");
        };
        assert_eq!(original_command, None);
        assert!(is_enabled(&settings) && script.exists());
        // Other keys keep their order — the file is the user's, not ours.
        let text = fs::read_to_string(&settings).unwrap();
        assert!(text.find("\"model\"").unwrap() < text.find("\"env\"").unwrap());
        assert!(text.find("\"env\"").unwrap() < text.find("\"statusLine\"").unwrap());
        // Enabling twice changes nothing.
        assert!(matches!(
            enable(&settings, &script, None).unwrap(),
            Enabled::AlreadyOurs
        ));

        disable(&settings, &script, None).unwrap();
        let after: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&settings).unwrap()).unwrap();
        assert_eq!(before, after);
        assert!(!script.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_existing_statusline_is_chained_and_restored() {
        let dir = temp_dir("chained");
        let settings = dir.join("settings.json");
        let script = dir.join(SCRIPT_NAME);
        fs::write(
            &settings,
            r#"{"statusLine":{"type":"command","command":"echo 'it''s mine'","padding":2}}"#,
        )
        .unwrap();
        let Enabled::Installed { original_command } = enable(&settings, &script, None).unwrap()
        else {
            panic!("expected a fresh install");
        };
        let original = original_command.expect("previous command remembered");
        let value = read_settings(&settings).unwrap();
        assert_eq!(value["statusLine"]["padding"], 2);
        assert!(is_our_command(current_command(&value).unwrap()));

        disable(&settings, &script, Some(&original)).unwrap();
        let value = read_settings(&settings).unwrap();
        assert_eq!(current_command(&value), Some("echo 'it''s mine'"));
        assert_eq!(value["statusLine"]["padding"], 2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn disable_leaves_a_statusline_the_user_changed_since() {
        let dir = temp_dir("changed");
        let settings = dir.join("settings.json");
        let script = dir.join(SCRIPT_NAME);
        fs::write(&settings, r#"{"statusLine":{"type":"command","command":"my-own"}}"#).unwrap();
        disable(&settings, &script, None).unwrap();
        assert_eq!(
            current_command(&read_settings(&settings).unwrap()),
            Some("my-own")
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn refuses_to_touch_settings_it_cannot_parse() {
        let dir = temp_dir("broken");
        let settings = dir.join("settings.json");
        fs::write(&settings, "{ not json").unwrap();
        assert!(enable(&settings, &dir.join(SCRIPT_NAME), None).is_err());
        assert_eq!(fs::read_to_string(&settings).unwrap(), "{ not json");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Runs the real script: it must save a document with `rate_limits` into the session's config
    /// dir, ignore one without, and still show the previous statusline's output.
    #[test]
    fn script_saves_rate_limits_and_runs_the_previous_statusline() {
        use std::io::Write;
        use std::process::{Command, Stdio};
        let dir = temp_dir("script");
        let script = dir.join(SCRIPT_NAME);
        write_script(&script, Some("printf 'was: '; tr -d '\\n' | wc -c | tr -d ' '")).unwrap();
        let run = |input: &str| {
            let mut child = Command::new(&script)
                .env("CLAUDE_CONFIG_DIR", &dir)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();
            child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
            let output = child.wait_with_output().unwrap();
            assert!(output.status.success());
            String::from_utf8_lossy(&output.stdout).trim().to_string()
        };

        let early = r#"{"model":{"id":"x"}}"#;
        assert_eq!(run(early), format!("was: {}", early.len()));
        assert!(!dir.join(SNAPSHOT_FILE).exists());

        let later = r#"{"rate_limits":{"five_hour":{"used_percentage":23.5,"resets_at":4102444800},"seven_day":{"used_percentage":41.2,"resets_at":4102444800}}}"#;
        run(later);
        assert_eq!(fs::read_to_string(dir.join(SNAPSHOT_FILE)).unwrap(), later);
        let seen = read_seen_limits(&dir).expect("saved limits parse");
        assert_eq!(seen.five_hour.percent_used, 23.5);
        assert_eq!(seen.seven_day.percent_used, 41.2);
        // A session that has not answered yet must not wipe what another one saved.
        run(early);
        assert_eq!(fs::read_to_string(dir.join(SNAPSHOT_FILE)).unwrap(), later);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn saved_limits_need_both_windows_still_running() {
        let now = chrono::Utc::now();
        let at = |offset_minutes: i64| (now + chrono::Duration::minutes(offset_minutes)).timestamp();
        let doc = |five: i64, seven: i64| {
            format!(
                r#"{{"rate_limits":{{"five_hour":{{"used_percentage":10,"resets_at":{five}}},"seven_day":{{"used_percentage":20,"resets_at":{seven}}}}}}}"#
            )
        };
        assert!(parse_seen_limits(&doc(at(60), at(600)), now, now).is_some());
        assert!(parse_seen_limits(&doc(at(-1), at(600)), now, now).is_none());
        assert!(parse_seen_limits(&doc(at(60), at(-1)), now, now).is_none());
        let only_weekly = r#"{"rate_limits":{"seven_day":{"used_percentage":20,"resets_at":4102444800}}}"#;
        assert!(parse_seen_limits(only_weekly, now, now).is_none());
        assert!(parse_seen_limits(r#"{"model":{}}"#, now, now).is_none());
    }
}

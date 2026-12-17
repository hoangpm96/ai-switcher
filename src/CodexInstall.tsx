import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { Download, Loader2 } from "lucide-react";
import { api } from "./tauri";
import { L } from "./Updates";
import type { AppSnapshot, CodexInstallProgress } from "./types";

/*
 * "Install Codex": shown on the Codex tab while this Mac has no `codex` command. The backend
 * (`codex_install.rs`) runs OpenAI's own installer and reports what it is doing.
 */

const STARTING: CodexInstallProgress = { phase: "preparing", version: null, downloaded: 0 };

/** Lives in `App`, not in the card, so switching tabs doesn't lose a running install. */
export function useCodexInstall(onInstalled: (snapshot: AppSnapshot) => void, onFailed: () => void) {
  /** Set while an install runs. */
  const [progress, setProgress] = useState<CodexInstallProgress | null>(null);
  const [error, setError] = useState<string | null>(null);
  const callbacks = useRef({ onInstalled, onFailed });
  callbacks.current = { onInstalled, onFailed };

  useEffect(() => {
    const unlisten = listen<CodexInstallProgress>("codex-install-progress", (event) =>
      // An event that arrives after the install ended must not bring the progress back.
      setProgress((current) => current && event.payload),
    );
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, []);

  const install = useCallback(async () => {
    setError(null);
    setProgress(STARTING);
    try {
      callbacks.current.onInstalled(await api.installCodex());
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
      callbacks.current.onFailed();
    } finally {
      setProgress(null);
    }
  }, []);

  return { progress, error, install };
}

function progressText({ phase, version, downloaded }: CodexInstallProgress) {
  const name = version ? `Codex ${version}` : "Codex";
  if (phase === "downloading") {
    const size = `${Math.floor(downloaded / 1_000_000)} MB`;
    return L(`Downloading ${name}… ${size}`, `Đang tải ${name}… ${size}`);
  }
  if (phase === "installing") return L(`Installing ${name}…`, `Đang cài ${name}…`);
  return L("Getting ready…", "Đang chuẩn bị…");
}

export function CodexInstallCard({
  state,
  onLocate,
}: {
  state: ReturnType<typeof useCodexInstall>;
  /** Codex is installed somewhere the app didn't look: let the user point at it. */
  onLocate: () => void;
}) {
  const { progress, error, install } = state;
  return (
    <div className="installCard">
      <Download />
      <div className="installText">
        <strong>{L("Codex isn't installed on this Mac", "Máy này chưa cài Codex")}</strong>
        <small>
          {L(
            "Installs the official version from OpenAI (about 170 MB). No Node.js or Mac password needed. Adds ~/.local/bin to your PATH if it isn't there yet.",
            "Cài bản chính thức từ OpenAI (khoảng 170 MB), không cần Node.js hay mật khẩu máy. Tự thêm ~/.local/bin vào PATH nếu chưa có.",
          )}
        </small>
        {error && !progress && (
          <p className="updateError" role="alert">
            {error}
          </p>
        )}
      </div>
      {progress ? (
        <span className="installStatus">
          <Loader2 className="spin" />
          {progressText(progress)}
        </span>
      ) : (
        <div className="installActions">
          <button type="button" onClick={onLocate}>
            {L("Already installed? Set path", "Đã cài rồi? Chọn đường dẫn")}
          </button>
          <button type="button" className="primary" onClick={() => void install()}>
            <Download />
            {error ? L("Try again", "Thử lại") : L("Install Codex", "Cài Codex")}
          </button>
        </div>
      )}
    </div>
  );
}

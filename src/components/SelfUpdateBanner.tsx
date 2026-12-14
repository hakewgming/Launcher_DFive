import { useCallback, useEffect, useRef, useState } from "react";
import {
  DownloadCloud,
  KeyRound,
  Loader2,
  Sparkles,
  X,
} from "lucide-react";
import {
  checkAppSelfUpdate,
  installAppSelfUpdate,
  type SelfUpdateCheckResult,
  type SelfUpdateProgress,
} from "@/services/tauriBridge";

interface SelfUpdateBannerProps {
  repo: string;
  releaseTag: string;
  githubToken?: string;
  autoApply?: boolean;
  checkSignal?: number;
  onOpenSecurity?: () => void;
  onToast?: (msg: string) => void;
}

export function SelfUpdateBanner({
  repo,
  releaseTag,
  githubToken,
  autoApply = false,
  checkSignal = 0,
  onOpenSecurity,
  onToast,
}: SelfUpdateBannerProps) {
  const [updateInfo, setUpdateInfo] = useState<SelfUpdateCheckResult | null>(
    null
  );
  const [buildingSha, setBuildingSha] = useState<string | null>(null);
  const [needsTokenMsg, setNeedsTokenMsg] = useState<string | null>(null);
  const [dismissedSha, setDismissedSha] = useState<string | null>(null);
  const [dismissedTokenHint, setDismissedTokenHint] = useState(false);
  const [progress, setProgress] = useState<SelfUpdateProgress | null>(null);
  const [installing, setInstalling] = useState(false);
  const lastSignalRef = useRef(checkSignal);

  const runInstall = useCallback(
    async (info: SelfUpdateCheckResult) => {
      setInstalling(true);
      try {
        await installAppSelfUpdate(
          info.downloadUrl,
          info.apiAssetUrl,
          setProgress,
          githubToken
        );
      } catch (err) {
        setInstalling(false);
        setProgress(null);
        if (onToast) {
          onToast(err instanceof Error ? err.message : String(err));
        }
      }
    },
    [githubToken, onToast]
  );

  const checkNow = useCallback(
    async (manual = false) => {
      try {
        const res = await checkAppSelfUpdate(repo, releaseTag, githubToken);
        if (!res) return;

        setNeedsTokenMsg(null);

        if (res.updateAvailable) {
          setBuildingSha(null);
          setUpdateInfo(res);
          if (manual) {
            setDismissedSha(null);
          }
          if (autoApply) {
            void runInstall(res);
          }
          return;
        }

        setUpdateInfo(null);
        setBuildingSha(res.buildingSha || null);

        if (manual && onToast) {
          if (res.buildingSha) {
            onToast(
              `GitHub đang build bản mới (#${res.buildingSha}) — app sẽ tự báo cập nhật ngay khi build xong.`
            );
          } else {
            onToast(
              `Bạn đang dùng bản mới nhất từ Git (#${res.currentSha}).`
            );
          }
        }
      } catch (err) {
        const msg = err instanceof Error ? err.message : String(err);
        if (msg.includes("PRIVATE_REPO_NEEDS_TOKEN")) {
          const clean = msg.replace("PRIVATE_REPO_NEEDS_TOKEN:", "").trim();
          setNeedsTokenMsg(clean);
          if (manual) {
            setDismissedTokenHint(false);
            onToast?.(clean);
          }
        } else if (manual && onToast) {
          onToast(`Lỗi kiểm tra cập nhật: ${msg}`);
        }
      }
    },
    [repo, releaseTag, githubToken, autoApply, runInstall, onToast]
  );

  useEffect(() => {
    const initTimer = window.setTimeout(() => void checkNow(false), 600);
    // Poll GitHub every 30s so newly merged releases trigger an in-app prompt immediately
    const interval = window.setInterval(() => void checkNow(false), 30 * 1000);

    return () => {
      window.clearTimeout(initTimer);
      window.clearInterval(interval);
    };
  }, [checkNow]);

  useEffect(() => {
    if (checkSignal !== lastSignalRef.current) {
      lastSignalRef.current = checkSignal;
      void checkNow(true);
    }
  }, [checkSignal, checkNow]);

  // 1. Update ready to install right now
  if (updateInfo && dismissedSha !== updateInfo.latestSha) {
    return (
      <div className="self-update-pill glass-pill">
        <Sparkles size={16} color="#ffb347" style={{ flexShrink: 0 }} />
        <div className="self-update-text">
          {installing && progress ? (
            <span>
              {progress.message} ({Math.round(progress.progress)}%)
            </span>
          ) : (
            <span>
              Có bản cập nhật mới từ Git (
              <strong>#{updateInfo.latestSha}</strong>) — bấm để cài đè ngay
              không cần gỡ app cũ
            </span>
          )}
        </div>

        <button
          type="button"
          className="glass-btn primary"
          style={{
            height: 32,
            padding: "0 13px",
            borderRadius: 999,
            fontSize: 12,
          }}
          disabled={installing}
          onClick={() => void runInstall(updateInfo)}
        >
          {installing ? (
            <Loader2 size={13} className="spin" />
          ) : (
            <DownloadCloud size={13} />
          )}
          <span>{installing ? "Đang cập nhật..." : "Cập nhật ngay"}</span>
        </button>

        {!installing && (
          <button
            type="button"
            className="icon-circle-btn"
            style={{ width: 26, height: 26 }}
            onClick={() => setDismissedSha(updateInfo.latestSha)}
            aria-label="Dismiss"
          >
            <X size={13} />
          </button>
        )}
      </div>
    );
  }

  // 2. Newer commit merged on main and GitHub Actions is currently building .exe
  if (buildingSha) {
    return (
      <div className="self-update-pill glass-pill">
        <Loader2
          size={15}
          className="spin"
          color="#ffb347"
          style={{ flexShrink: 0 }}
        />
        <div className="self-update-text">
          <span>
            Phát hiện bản mới trên Git (<strong>#{buildingSha}</strong>) đang
            build — sẽ tự báo cập nhật ngay khi xong...
          </span>
        </div>
      </div>
    );
  }

  // 3. Private repo requires GitHub Token (only shown when onOpenSecurity is provided, i.e. Admin App)
  if (needsTokenMsg && onOpenSecurity && !dismissedTokenHint) {
    return (
      <div className="self-update-pill glass-pill">
        <KeyRound size={15} color="#ffb347" style={{ flexShrink: 0 }} />
        <div className="self-update-text">
          <span>
            Repo đang <strong>Private</strong> — nhập GitHub Token để tự nhận
            cập nhật tức thì trong app
          </span>
        </div>
        <button
          type="button"
          className="glass-btn primary"
          style={{
            height: 30,
            padding: "0 12px",
            borderRadius: 999,
            fontSize: 12,
          }}
          onClick={onOpenSecurity}
        >
          <span>Nhập Token</span>
        </button>
        <button
          type="button"
          className="icon-circle-btn"
          style={{ width: 26, height: 26 }}
          onClick={() => setDismissedTokenHint(true)}
          aria-label="Dismiss"
        >
          <X size={13} />
        </button>
      </div>
    );
  }

  return null;
}

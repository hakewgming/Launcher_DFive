import { useCallback, useEffect, useRef, useState } from "react";
import { DownloadCloud, Loader2, Sparkles, X } from "lucide-react";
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
  onToast,
}: SelfUpdateBannerProps) {
  const [updateInfo, setUpdateInfo] = useState<SelfUpdateCheckResult | null>(
    null
  );
  const [dismissed, setDismissed] = useState(false);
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
        if (res.updateAvailable) {
          setUpdateInfo(res);
          setDismissed(false);
          if (autoApply) {
            void runInstall(res);
          }
        } else if (manual && onToast) {
          onToast(`Bạn đang dùng bản mới nhất từ Git (#${res.currentSha}).`);
        }
      } catch (err) {
        if (manual && onToast) {
          onToast(
            `Không thể kiểm tra cập nhật: ${err instanceof Error ? err.message : String(err)}`
          );
        }
      }
    },
    [repo, releaseTag, githubToken, autoApply, runInstall, onToast]
  );

  useEffect(() => {
    const initTimer = window.setTimeout(() => void checkNow(false), 2500);
    const interval = window.setInterval(() => void checkNow(false), 10 * 60 * 1000);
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

  if (!updateInfo || dismissed) return null;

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
            Có bản cập nhật mới từ Git (<strong>#{updateInfo.latestSha}</strong>) — không cần gỡ cài đặt cũ
          </span>
        )}
      </div>

      <button
        type="button"
        className="glass-btn primary"
        style={{ height: 32, padding: "0 13px", borderRadius: 999, fontSize: 12 }}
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
          onClick={() => setDismissed(true)}
          aria-label="Dismiss"
        >
          <X size={13} />
        </button>
      )}
    </div>
  );
}

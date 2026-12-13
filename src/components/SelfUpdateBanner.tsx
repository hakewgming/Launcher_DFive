import { useEffect, useState } from "react";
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
  autoApply?: boolean;
  onToast?: (msg: string) => void;
}

export function SelfUpdateBanner({
  repo,
  releaseTag,
  autoApply = false,
  onToast,
}: SelfUpdateBannerProps) {
  const [updateInfo, setUpdateInfo] = useState<SelfUpdateCheckResult | null>(
    null
  );
  const [dismissed, setDismissed] = useState(false);
  const [progress, setProgress] = useState<SelfUpdateProgress | null>(null);
  const [installing, setInstalling] = useState(false);

  const runInstall = async (info: SelfUpdateCheckResult) => {
    setInstalling(true);
    try {
      await installAppSelfUpdate(
        info.downloadUrl,
        info.apiAssetUrl,
        setProgress
      );
    } catch (err) {
      setInstalling(false);
      setProgress(null);
      if (onToast) {
        onToast(err instanceof Error ? err.message : String(err));
      }
    }
  };

  useEffect(() => {
    let active = true;

    const checkNow = async () => {
      try {
        const res = await checkAppSelfUpdate(repo, releaseTag);
        if (!active || !res || !res.updateAvailable) return;
        setUpdateInfo(res);
        setDismissed(false);
        if (autoApply) {
          void runInstall(res);
        }
      } catch {
        // Silently ignore offline / private-repo check failures on startup
      }
    };

    const initTimer = window.setTimeout(() => void checkNow(), 2500);
    const interval = window.setInterval(() => void checkNow(), 10 * 60 * 1000);

    return () => {
      active = false;
      window.clearTimeout(initTimer);
      window.clearInterval(interval);
    };
  }, [repo, releaseTag, autoApply]);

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

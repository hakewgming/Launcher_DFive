import { useEffect, useState } from "react";
import { Download, Loader2, Play, RefreshCw, Square, Wrench } from "lucide-react";
import type {
  Language,
  MaintenanceBanner,
  ServerStatus,
  UpdateProgress,
} from "@/types/launcher";

interface HeroSectionProps {
  language: Language;
  serverStatus: ServerStatus;
  updateProgress: UpdateProgress;
  isLaunching: boolean;
  isGameRunning?: boolean;
  hasUpdateAvailable: boolean;
  versionLabel?: string;
  maintenanceMode?: boolean;
  maintenanceMessage?: string;
  maintenanceBanner?: MaintenanceBanner | null;
  onPlay: () => void;
  onStopGame?: () => void;
  onUpdateNow: () => void;
  onRetryServer: () => void;
}

export function HeroSection({
  language,
  serverStatus,
  updateProgress,
  isLaunching,
  isGameRunning = false,
  hasUpdateAvailable,
  versionLabel = "v1.2.0",
  maintenanceMode = false,
  maintenanceMessage,
  maintenanceBanner,
  onPlay,
  onStopGame,
  onUpdateNow,
  onRetryServer,
}: HeroSectionProps) {
  const isVi = language === "vi";
  const [completeFlash, setCompleteFlash] = useState(false);

  const isDownloading = updateProgress.stage === "downloading";
  const isVerifying =
    updateProgress.stage === "checking" || updateProgress.stage === "verifying";
  const isUpdating = isDownloading || isVerifying;
  const clampedPct = Math.max(
    0,
    Math.min(100, Math.round(updateProgress.progress))
  );

  useEffect(() => {
    if (
      (updateProgress.stage === "verifying" && clampedPct >= 100) ||
      updateProgress.stage === "done"
    ) {
      setCompleteFlash(true);
      const timer = window.setTimeout(() => setCompleteFlash(false), 850);
      return () => window.clearTimeout(timer);
    }
  }, [updateProgress.stage, clampedPct]);

  const isOffline = !serverStatus.online && !maintenanceMode;
  const buttonDisabled =
    isUpdating ||
    isLaunching ||
    isGameRunning ||
    (maintenanceMode && !hasUpdateAvailable);

  const handlePrimaryClick = () => {
    if (isGameRunning) return;
    if (hasUpdateAvailable) {
      onUpdateNow();
      return;
    }
    if (maintenanceMode) return;
    if (isOffline) {
      onRetryServer();
      return;
    }
    onPlay();
  };

  let ctaStateClass = "state-play";
  if (isUpdating) {
    ctaStateClass = "state-updating";
  } else if (isGameRunning) {
    ctaStateClass = "state-in-game";
  } else if (hasUpdateAvailable) {
    ctaStateClass = "state-update-ready";
  } else if (maintenanceMode || isOffline) {
    ctaStateClass = "state-muted";
  }

  const barPct = isUpdating ? Math.max(6, clampedPct) : hasUpdateAvailable ? 42 : 100;
  const barStatusText = isUpdating
    ? updateProgress.message ||
      (isVerifying
        ? isVi
          ? "Đang xác thực dữ liệu..."
          : "Verifying files..."
        : `${clampedPct}%`)
    : hasUpdateAvailable
      ? isVi
        ? "Có bản cập nhật mới"
        : "Update available"
      : isVi
        ? "Sẵn sàng kết nối"
        : "Ready to launch";

  return (
    <section className="aaa-action-dock" aria-label="Launch Controls">
      {maintenanceBanner?.active && (
        <div
          className={`dfive-dynamic-banner level-${maintenanceBanner.level || "info"}`}
          role="status"
        >
          <span className="dfive-dynamic-banner-dot" aria-hidden="true" />
          <div className="dfive-dynamic-banner-body">
            <strong>
              {isVi ? maintenanceBanner.titleVi : maintenanceBanner.titleEn}
            </strong>
            <span>
              {isVi ? maintenanceBanner.messageVi : maintenanceBanner.messageEn}
            </span>
          </div>
        </div>
      )}

      {/* Row 1: Chamfered AAA Play Button + Live Server Status Pill */}
      <div className="aaa-play-row">
        <div className={`aaa-play-glow-wrap ${ctaStateClass}`}>
          <button
            type="button"
            className={`aaa-play-btn ${ctaStateClass} ${completeFlash ? "flash-complete" : ""}`}
            onClick={handlePrimaryClick}
            disabled={buttonDisabled}
          >
            {isUpdating ? (
              <>
                <Loader2 size={18} className="spin" />
                <span>
                  {isVerifying
                    ? isVi
                      ? "XÁC THỰC..."
                      : "VERIFYING..."
                    : `${isVi ? "CẬP NHẬT" : "UPDATING"} ${clampedPct}%`}
                </span>
              </>
            ) : isGameRunning ? (
              <>
                <span className="aaa-ingame-dot" aria-hidden="true" />
                <span>{isVi ? "ĐANG TRONG GAME" : "IN GAME"}</span>
              </>
            ) : hasUpdateAvailable ? (
              <>
                <Download size={18} strokeWidth={2.5} />
                <span>{isVi ? "CẬP NHẬT NGAY" : "UPDATE NOW"}</span>
              </>
            ) : maintenanceMode ? (
              <>
                <Wrench size={17} />
                <span>{isVi ? "BẢO TRÌ" : "MAINTENANCE"}</span>
              </>
            ) : isLaunching ? (
              <>
                <Loader2 size={18} className="spin" />
                <span>{isVi ? "ĐANG MỞ GAME..." : "LAUNCHING..."}</span>
              </>
            ) : isOffline ? (
              <>
                <RefreshCw size={17} />
                <span>{isVi ? "THỬ LẠI" : "RETRY"}</span>
              </>
            ) : (
              <>
                <Play size={17} fill="currentColor" strokeWidth={0} />
                <span>{isVi ? "VÀO SERVER" : "PLAY NOW"}</span>
              </>
            )}
          </button>
        </div>

        {isGameRunning && onStopGame && (
          <button
            type="button"
            className="aaa-stop-btn"
            onClick={onStopGame}
            title={isVi ? "Đóng tiến trình game" : "Stop game process"}
          >
            <Square size={13} fill="currentColor" />
            <span>{isVi ? "TẮT GAME" : "STOP"}</span>
          </button>
        )}

        {/* Live Status Pill: 186/300 • 18 ms */}
        <div
          className={`aaa-status-pill ${
            maintenanceMode
              ? "maintenance"
              : serverStatus.online
                ? "online"
                : "offline"
          }`}
          onClick={isOffline ? onRetryServer : undefined}
          role={isOffline ? "button" : "status"}
          title={isOffline ? (isVi ? "Bấm để kiểm tra lại" : "Click to retry") : undefined}
        >
          <span className="aaa-status-dot" aria-hidden="true" />
          <span className="aaa-status-text">
            {maintenanceMode
              ? maintenanceMessage || (isVi ? "Đang bảo trì" : "Maintenance")
              : serverStatus.online
                ? `${serverStatus.players}/${serverStatus.maxPlayers} • ${serverStatus.ping} ms`
                : isVi
                  ? "Ngoại tuyến • Thử lại"
                  : "Offline • Retry"}
          </span>
        </div>
      </div>

      {/* Row 2: Slim Version Progress Bar (v1.2.0) */}
      <div className="aaa-version-bar">
        <div className="aaa-version-meta">
          <span className="aaa-version-tag">{versionLabel}</span>
          <span className="aaa-version-state">{barStatusText}</span>
        </div>
        <div className="aaa-version-track">
          <div
            className={`aaa-version-fill ${isVerifying ? "indeterminate" : ""}`}
            style={isVerifying ? undefined : { width: `${barPct}%` }}
          />
        </div>
      </div>
    </section>
  );
}

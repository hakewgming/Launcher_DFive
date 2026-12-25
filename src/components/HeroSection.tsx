import { useEffect, useState } from "react";
import { Download, Loader2, Play, RefreshCw, Square, Wrench } from "lucide-react";
import type {
  Language,
  MaintenanceBanner,
  ServerStatus,
  UpdateProgress,
} from "@/types/launcher";
import { getTranslations } from "@/i18n/translations";

interface HeroSectionProps {
  language: Language;
  serverStatus: ServerStatus;
  updateProgress: UpdateProgress;
  isLaunching: boolean;
  isGameRunning?: boolean;
  hasUpdateAvailable: boolean;
  wordmarkLogoUrl?: string;
  playButtonText?: string;
  maintenanceMode?: boolean;
  maintenanceMessage?: string;
  maintenanceBanner?: MaintenanceBanner | null;
  onPlay: () => void;
  onStopGame?: () => void;
  onUpdateNow: () => void;
  onRetryServer: () => void;
}

function extractSpeedLabel(message: string): string | null {
  const m = message.match(/(\d+(?:\.\d+)?\s*(?:MB|KB|GB)\/s)/i);
  return m ? m[1].toUpperCase() : null;
}

export function HeroSection({
  language,
  serverStatus,
  updateProgress,
  isLaunching,
  isGameRunning = false,
  hasUpdateAvailable,
  wordmarkLogoUrl,
  playButtonText,
  maintenanceMode = false,
  maintenanceMessage,
  maintenanceBanner,
  onPlay,
  onStopGame,
  onUpdateNow,
  onRetryServer,
}: HeroSectionProps) {
  const t = getTranslations(language);
  const [completeFlash, setCompleteFlash] = useState(false);

  const isDownloading = updateProgress.stage === "downloading";
  const isVerifying =
    updateProgress.stage === "checking" || updateProgress.stage === "verifying";
  const isUpdating = isDownloading || isVerifying;
  const clampedPct = Math.max(
    0,
    Math.min(100, Math.round(updateProgress.progress))
  );
  const speedLabel = extractSpeedLabel(updateProgress.message || "");

  // Brief 100% completion flash before morphing back to orange Play button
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

  // SVG circular progress inside the Updating capsule (36x36, r=15)
  const radius = 15;
  const circumference = 2 * Math.PI * radius;
  const dashOffset = isVerifying
    ? circumference * 0.68
    : circumference * (1 - clampedPct / 100);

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

  return (
    <section className="riot-hero-cluster">
      {maintenanceBanner?.active && (
        <div
          className={`dfive-dynamic-banner level-${maintenanceBanner.level || "info"}`}
          role="status"
        >
          <span className="dfive-dynamic-banner-dot" aria-hidden="true" />
          <div className="dfive-dynamic-banner-body">
            <strong>
              {language === "vi"
                ? maintenanceBanner.titleVi
                : maintenanceBanner.titleEn}
            </strong>
            <span>
              {language === "vi"
                ? maintenanceBanner.messageVi
                : maintenanceBanner.messageEn}
            </span>
          </div>
        </div>
      )}

      <img
        src={wordmarkLogoUrl || "/brand/dfive-wordmark.png"}
        alt="Dual Fate Roleplay"
        className="riot-hero-wordmark"
        draggable={false}
      />

      <div className="riot-cta-wrap">
        <div className="riot-cta-row">
          <button
            type="button"
            className={`riot-play-btn ${ctaStateClass} ${completeFlash ? "flash-complete" : ""}`}
            onClick={handlePrimaryClick}
            disabled={buttonDisabled}
          >
            {isUpdating ? (
              <span className="riot-updating-inner">
                <span className="riot-ring-wrap">
                  <svg
                    className={`riot-ring-svg ${isVerifying ? "spin-indeterminate" : ""}`}
                    viewBox="0 0 36 36"
                    aria-hidden="true"
                  >
                    <circle
                      cx="18"
                      cy="18"
                      r={radius}
                      fill="none"
                      stroke="rgba(255, 255, 255, 0.14)"
                      strokeWidth="2.8"
                    />
                    <circle
                      cx="18"
                      cy="18"
                      r={radius}
                      fill="none"
                      stroke="#FF7A00"
                      strokeWidth="2.8"
                      strokeLinecap="round"
                      strokeDasharray={circumference}
                      strokeDashoffset={dashOffset}
                    />
                  </svg>
                  {!isVerifying && (
                    <span className="riot-ring-pct">{clampedPct}</span>
                  )}
                </span>

                <span className="riot-updating-text">
                  <span className="riot-updating-title">
                    {isVerifying
                      ? language === "vi"
                        ? "Đang xác thực dữ liệu..."
                        : "Verifying data..."
                      : language === "vi"
                        ? "Đang cập nhật..."
                        : "Updating..."}
                  </span>
                  <span className="riot-updating-sub">
                    {speedLabel ||
                      (isVerifying
                        ? `${clampedPct}%`
                        : updateProgress.message || `${clampedPct}%`)}
                  </span>
                </span>
              </span>
            ) : isGameRunning ? (
              <span className="riot-play-inner">
                <span className="riot-icon-disc in-game">
                  <span className="riot-ingame-pulse" aria-hidden="true" />
                </span>
                <span className="riot-play-label">
                  {language === "vi" ? "Đang trong thành phố" : "In Game"}
                </span>
              </span>
            ) : hasUpdateAvailable ? (
              <span className="riot-play-inner">
                <span className="riot-icon-disc">
                  <Download size={16} strokeWidth={2.5} color="#FFFFFF" />
                </span>
                <span className="riot-play-label">
                  {language === "vi" ? "Cập nhật" : "Update"}
                </span>
              </span>
            ) : maintenanceMode ? (
              <span className="riot-play-inner">
                <span className="riot-icon-disc muted">
                  <Wrench size={15} color="#FFFFFF" />
                </span>
                <span className="riot-play-label">
                  {language === "vi" ? "Bảo trì" : "Maintenance"}
                </span>
              </span>
            ) : isLaunching ? (
              <span className="riot-play-inner">
                <span className="riot-icon-disc">
                  <Loader2 size={16} className="spin" color="#FFFFFF" />
                </span>
                <span className="riot-play-label">{t.hero.launching}</span>
              </span>
            ) : isOffline ? (
              <span className="riot-play-inner">
                <span className="riot-icon-disc muted">
                  <RefreshCw size={15} color="#FFFFFF" />
                </span>
                <span className="riot-play-label">
                  {language === "vi" ? "Thử lại" : "Retry"}
                </span>
              </span>
            ) : (
              <span className="riot-play-inner">
                <span className="riot-icon-disc">
                  <Play
                    size={17}
                    fill="#FFFFFF"
                    color="#FFFFFF"
                    style={{ marginLeft: 2 }}
                  />
                </span>
                <span className="riot-play-label">
                  {language === "vi"
                    ? !playButtonText || playButtonText.trim().toUpperCase() === "CHƠI NGAY"
                      ? "Chơi ngay"
                      : playButtonText
                    : !playButtonText || playButtonText.trim().toUpperCase() === "PLAY NOW"
                      ? "Play"
                      : playButtonText}
                </span>
              </span>
            )}
          </button>

          {isGameRunning && onStopGame && (
            <button
              type="button"
              className="riot-stop-game-btn"
              onClick={onStopGame}
              title={language === "vi" ? "Đóng tiến trình game" : "Stop game process"}
            >
              <Square size={14} fill="currentColor" />
              <span>{language === "vi" ? "Tắt game" : "Stop"}</span>
            </button>
          )}
        </div>

        {/* Thin 3px orange progress bar directly beneath button during Updating */}
        {isUpdating && (
          <div className="riot-under-bar-track">
            <div
              className={`riot-under-bar-fill ${isVerifying ? "indeterminate" : ""}`}
              style={isVerifying ? undefined : { width: `${Math.max(4, clampedPct)}%` }}
            />
          </div>
        )}

        {/* Single canonical server status line right next to the Play button */}
        <div className="riot-server-status-line">
          <span
            className={`riot-status-dot ${
              maintenanceMode
                ? "maintenance"
                : serverStatus.online
                  ? "online"
                  : "offline"
            }`}
          />
          <span className="riot-status-text">
            {maintenanceMode
              ? maintenanceMessage ||
                (language === "vi"
                  ? "Bảo trì • Server chính"
                  : "Maintenance • Main Server")
              : serverStatus.online
                ? language === "vi"
                  ? `Trực tuyến • ${serverStatus.players}/${serverStatus.maxPlayers} người chơi • ${serverStatus.ping}ms`
                  : `Online • ${serverStatus.players}/${serverStatus.maxPlayers} players • ${serverStatus.ping}ms`
                : language === "vi"
                  ? "Ngoại tuyến • Server chính"
                  : "Offline • Main Server"}
          </span>
        </div>
      </div>
    </section>
  );
}

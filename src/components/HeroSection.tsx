import { Loader2, Play, Settings2, Trash2, Users, Zap } from "lucide-react";
import type {
  HeroFeedItem,
  Language,
  ServerStatus,
  UpdateProgress,
} from "@/types/launcher";
import { getTranslations } from "@/i18n/translations";

interface HeroSectionProps {
  language: Language;
  activeItem: HeroFeedItem;
  serverStatus: ServerStatus;
  updateProgress: UpdateProgress;
  isLaunching: boolean;
  isClearingCache: boolean;
  wordmarkLogoUrl?: string;
  playButtonText?: string;
  maintenanceMode?: boolean;
  maintenanceMessage?: string;
  onPlay: () => void;
  onClearCache: () => void;
  onOpenSettings: () => void;
}

export function HeroSection({
  language,
  activeItem,
  serverStatus,
  updateProgress,
  isLaunching,
  isClearingCache,
  wordmarkLogoUrl,
  playButtonText,
  maintenanceMode = false,
  maintenanceMessage,
  onPlay,
  onClearCache,
  onOpenSettings,
}: HeroSectionProps) {
  const t = getTranslations(language);
  const isUpdating =
    updateProgress.stage === "checking" ||
    updateProgress.stage === "downloading" ||
    updateProgress.stage === "verifying";

  const badgeText = language === "vi" ? activeItem.badgeVi : activeItem.badgeEn;
  const titleText = language === "vi" ? activeItem.titleVi : activeItem.titleEn;
  const subtitleText =
    language === "vi" ? activeItem.subtitleVi : activeItem.subtitleEn;
  const descriptionText =
    language === "vi" ? activeItem.descriptionVi : activeItem.descriptionEn;

  return (
    <section className="hero-content">
      <div className="hero-badges-row">
        <div className="live-server-pill glass-pill">
          <span
            className="pulse-dot"
            style={
              serverStatus.online
                ? undefined
                : { background: "#ef4444", boxShadow: "none", animation: "none" }
            }
          />
          <Users size={14} />
          <span>
            {serverStatus.online
              ? `${serverStatus.players}/${serverStatus.maxPlayers} ${t.hero.playersOnline}`
              : t.hero.serverOffline}
          </span>
          {serverStatus.online && (
            <>
              <span className="live-divider" />
              <Zap size={13} color="#ffb347" />
              <span>{serverStatus.ping}ms</span>
            </>
          )}
        </div>

        <span className="hero-category-badge">{badgeText}</span>
      </div>

      <div>
        {activeItem.category === "server" ? (
          <img
            src={wordmarkLogoUrl || "/brand/dfive-wordmark.png"}
            alt={titleText}
            className="hero-wordmark-logo"
          />
        ) : (
          <h1 className="hero-brand-heading">
            <span>{titleText}</span>
          </h1>
        )}
        <p className="hero-subtitle-line">{subtitleText}</p>
      </div>

      <p className="hero-description">
        {maintenanceMode && maintenanceMessage
          ? maintenanceMessage
          : descriptionText}
      </p>

      <div className="hero-actions">
        <button
          type="button"
          className={`play-cta-btn ${isUpdating ? "is-updating" : ""}`}
          onClick={onPlay}
          disabled={isUpdating || isLaunching || maintenanceMode}
        >
          {isUpdating && (
            <div
              className="play-progress-fill"
              style={{ width: `${Math.round(updateProgress.progress)}%` }}
            />
          )}
          <span className="play-cta-content">
            {maintenanceMode ? (
              <span>{language === "vi" ? "ĐANG BẢO TRÌ" : "MAINTENANCE"}</span>
            ) : isUpdating ? (
              <>
                <Loader2 size={18} className="spin" />
                <span>
                  {t.hero.updating} {Math.round(updateProgress.progress)}%
                </span>
              </>
            ) : isLaunching ? (
              <>
                <Loader2 size={18} className="spin" />
                <span>{t.hero.launching}</span>
              </>
            ) : (
              <>
                <Play size={18} fill="currentColor" />
                <span>{playButtonText || t.hero.playNow}</span>
              </>
            )}
          </span>
        </button>

        <button
          type="button"
          className="secondary-pill-btn glass-pill"
          onClick={onClearCache}
          disabled={isClearingCache}
          title={t.hero.clearCache}
        >
          <Trash2 size={16} />
          <span>{t.hero.clearCache}</span>
        </button>

        <button
          type="button"
          className="secondary-pill-btn glass-pill"
          onClick={onOpenSettings}
          title={t.hero.quickSettings}
        >
          <Settings2 size={16} />
          <span>{t.hero.quickSettings}</span>
        </button>
      </div>

      <div className="update-status-caption">
        {isUpdating ? updateProgress.message : ""}
      </div>
    </section>
  );
}

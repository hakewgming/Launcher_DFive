import { Loader2, Minus, X } from "lucide-react";
import {
  windowClose,
  windowMinimize,
  windowStartDragging,
} from "@/services/tauriBridge";

interface StartupSplashProps {
  statusText: string;
  progress: number;
  subText?: string;
  iconLogoUrl?: string;
  wordmarkLogoUrl?: string;
  splashBackgroundUrl?: string;
}

export function StartupSplash({
  statusText,
  progress,
  subText,
  iconLogoUrl,
  wordmarkLogoUrl,
  splashBackgroundUrl,
}: StartupSplashProps) {
  return (
    <main className="launcher-shell startup-splash">
      <div className="hero-backdrop" aria-hidden="true">
        <img
          src={splashBackgroundUrl || "/artworks/hero-main.jpg"}
          alt=""
          className="hero-backdrop-img active"
        />
      </div>
      <div className="splash-vignette" aria-hidden="true" />

      <div
        className="window-drag-region"
        onMouseDown={() => void windowStartDragging()}
      />

      <div className="top-bar">
        <div className="top-pill-group glass-pill">
          <button
            type="button"
            className="icon-circle-btn"
            onClick={() => void windowMinimize()}
            aria-label="Minimize"
          >
            <Minus size={16} />
          </button>
          <button
            type="button"
            className="icon-circle-btn danger"
            onClick={() => void windowClose()}
            aria-label="Close"
          >
            <X size={16} />
          </button>
        </div>
      </div>

      <div className="splash-center-card glass-pill">
        <div className="splash-logo-ring">
          <img
            src={iconLogoUrl || "/brand/dfive-icon.png"}
            alt="DFive"
            className="splash-emblem"
          />
        </div>

        <img
          src={wordmarkLogoUrl || "/brand/dfive-wordmark.png"}
          alt="Dual Fate Roleplay"
          className="splash-wordmark"
        />

        <div className="splash-progress-section">
          <div className="splash-status-row">
            <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
              <Loader2 size={15} className="spin" color="#ffb347" />
              <span>{statusText}</span>
            </span>
            <span style={{ fontWeight: 700, color: "#ffb347" }}>
              {Math.round(progress)}%
            </span>
          </div>

          <div className="splash-track">
            <div
              className="splash-fill"
              style={{ width: `${Math.min(100, Math.max(0, progress))}%` }}
            />
          </div>

          {subText && <div className="splash-subtext">{subText}</div>}
        </div>
      </div>
    </main>
  );
}

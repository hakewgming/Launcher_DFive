import { useEffect, useRef, useState } from "react";
import {
  Download,
  Home,
  LogOut,
  Newspaper,
  RefreshCw,
  Settings,
} from "lucide-react";
import type { Language, NavTab, UpdateProgress } from "@/types/launcher";
import { getTranslations } from "@/i18n/translations";

interface LeftRailProps {
  activeTab: NavTab;
  language: Language;
  brandName?: string;
  updateProgress: UpdateProgress;
  hasUpdateAvailable: boolean;
  pendingVersionLabel?: string;
  onSelectTab: (tab: NavTab) => void;
  onScrollToNews: () => void;
  onScrollToTop: () => void;
  onCheckUpdate: () => void;
  onApplyUpdate: () => void;
  onLogout?: () => void;
}

function parseSpeedAndSize(message: string): {
  speedText: string | null;
  sizeText: string | null;
} {
  const speedMatch = message.match(/(\d+(?:\.\d+)?\s*(?:MB|KB|GB)\/s)/i);
  const sizeMatch = message.match(
    /(\d+(?:\.\d+)?\s*\/\s*\d+(?:\.\d+)?\s*(?:MB|GB))/i
  );
  return {
    speedText: speedMatch ? speedMatch[1].toUpperCase() : null,
    sizeText: sizeMatch ? sizeMatch[1] : null,
  };
}

export function LeftRail({
  activeTab,
  language,
  brandName,
  updateProgress,
  hasUpdateAvailable,
  pendingVersionLabel,
  onSelectTab,
  onScrollToNews,
  onScrollToTop,
  onCheckUpdate,
  onApplyUpdate,
  onLogout,
}: LeftRailProps) {
  const t = getTranslations(language);
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [hoverDownload, setHoverDownload] = useState(false);
  const containerRef = useRef<HTMLDivElement>(null);

  const isUpdating =
    updateProgress.stage === "checking" ||
    updateProgress.stage === "downloading" ||
    updateProgress.stage === "verifying";
  const isIndeterminate =
    updateProgress.stage === "checking" || updateProgress.stage === "verifying";

  const clampedPct = Math.max(0, Math.min(100, Math.round(updateProgress.progress)));
  const { speedText, sizeText } = parseSpeedAndSize(updateProgress.message || "");

  // Close drawer when clicking outside
  useEffect(() => {
    const onDocClick = (e: MouseEvent) => {
      if (
        containerRef.current &&
        !containerRef.current.contains(e.target as Node)
      ) {
        setDrawerOpen(false);
      }
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") setDrawerOpen(false);
    };
    document.addEventListener("mousedown", onDocClick);
    window.addEventListener("keydown", onKeyDown);
    return () => {
      document.removeEventListener("mousedown", onDocClick);
      window.removeEventListener("keydown", onKeyDown);
    };
  }, []);

  // SVG rounded-square progress ring perimeter (58x58 box, rx=14, 54x54 path)
  const ringPerimeter = 196;
  const ringOffset = isIndeterminate
    ? ringPerimeter * 0.68
    : ringPerimeter * (1 - clampedPct / 100);

  return (
    <div
      ref={containerRef}
      className="riot-corner-left"
      onMouseEnter={() => {
        if (isUpdating) setHoverDownload(true);
      }}
      onMouseLeave={() => setHoverDownload(false)}
    >
      <button
        type="button"
        className={`riot-dfive-btn riot-has-tooltip-right ${drawerOpen ? "open" : ""} ${isUpdating ? "is-updating" : ""}`}
        onClick={() => setDrawerOpen((prev) => !prev)}
        aria-label={language === "vi" ? "Menu & Tiến trình tải" : "Menu & Downloads"}
        data-tooltip={language === "vi" ? "Menu & Tiến trình tải" : "Menu & Downloads"}
      >
        {isUpdating && (
          <svg
            className={`riot-dfive-ring ${isIndeterminate ? "indeterminate" : ""}`}
            viewBox="0 0 58 58"
            aria-hidden="true"
          >
            <rect
              x="2"
              y="2"
              width="54"
              height="54"
              rx="14"
              fill="none"
              stroke="rgba(255, 255, 255, 0.16)"
              strokeWidth="2.5"
            />
            <rect
              x="2"
              y="2"
              width="54"
              height="54"
              rx="14"
              fill="none"
              stroke="#FF7A00"
              strokeWidth="2.8"
              strokeLinecap="round"
              strokeDasharray={ringPerimeter}
              strokeDashoffset={ringOffset}
            />
          </svg>
        )}
        <img
          src="/brand/dfive-brush-logo.png"
          alt={brandName || "DFive"}
          className="riot-dfive-logo-img"
          draggable={false}
        />
        {!isUpdating && hasUpdateAvailable && (
          <span className="riot-dfive-update-dot" />
        )}
      </button>

      {/* Hover quick download popover (like Riot Client top-left hover) */}
      {!drawerOpen && hoverDownload && isUpdating && (
        <div className="riot-download-hover-card">
          <div className="riot-dl-head">
            <span className="riot-dl-title">
              {pendingVersionLabel || "DFive Client"}
            </span>
            <span className="riot-dl-pct">{clampedPct}%</span>
          </div>
          <div className="riot-dl-track">
            <div
              className={`riot-dl-fill ${isIndeterminate ? "indeterminate" : ""}`}
              style={isIndeterminate ? undefined : { width: `${clampedPct}%` }}
            />
          </div>
          <div className="riot-dl-meta">
            <span>
              {sizeText ||
                updateProgress.message ||
                (language === "vi" ? "Đang đồng bộ..." : "Syncing...")}
            </span>
            {speedText && <span className="riot-dl-speed">{speedText}</span>}
          </div>
        </div>
      )}

      {/* Slide-out Riot-style Drawer / Popover */}
      {drawerOpen && (
        <div className="riot-left-drawer" role="menu">
          <div className="riot-drawer-brand-row">
            <img
              src="/brand/dfive-brush-logo.png"
              alt="DFive"
              className="riot-drawer-mini-logo"
              draggable={false}
            />
            <div>
              <div className="riot-drawer-brand-name">DUAL FATE</div>
              <div className="riot-drawer-brand-sub">DFive Launcher</div>
            </div>
          </div>

          <div className="riot-drawer-divider" />

          <button
            type="button"
            className={`riot-drawer-item ${activeTab === "home" ? "active" : ""}`}
            onClick={() => {
              onSelectTab("home");
              onScrollToTop();
              setDrawerOpen(false);
            }}
          >
            <Home size={16} />
            <span>{t.nav.home}</span>
          </button>

          <button
            type="button"
            className={`riot-drawer-item ${activeTab === "updates" ? "active" : ""}`}
            onClick={() => {
              onSelectTab("home");
              onScrollToNews();
              setDrawerOpen(false);
            }}
          >
            <Newspaper size={16} />
            <span>{language === "vi" ? "Tin tức & Patch Notes" : "News & Patch Notes"}</span>
          </button>

          <button
            type="button"
            className={`riot-drawer-item ${activeTab === "settings" ? "active" : ""}`}
            onClick={() => {
              onSelectTab("settings");
              setDrawerOpen(false);
            }}
          >
            <Settings size={16} />
            <span>{language === "vi" ? "Cài đặt" : "Settings"}</span>
          </button>

          <button
            type="button"
            className="riot-drawer-item"
            onClick={() => {
              onCheckUpdate();
              setDrawerOpen(false);
            }}
          >
            <RefreshCw size={15} />
            <span>
              {language === "vi" ? "Kiểm tra bản cập nhật" : "Check for updates"}
            </span>
          </button>

          {(isUpdating || hasUpdateAvailable) && (
            <>
              <div className="riot-drawer-divider" />
              <div className="riot-drawer-dl-box">
                <div className="riot-dl-head">
                  <span className="riot-dl-title">
                    {isUpdating
                      ? pendingVersionLabel ||
                        (language === "vi" ? "Đang cập nhật DFive" : "Updating DFive")
                      : language === "vi"
                        ? `Có bản mới ${pendingVersionLabel || ""}`
                        : `Update ready ${pendingVersionLabel || ""}`}
                  </span>
                  {isUpdating && <span className="riot-dl-pct">{clampedPct}%</span>}
                </div>

                {isUpdating ? (
                  <>
                    <div className="riot-dl-track">
                      <div
                        className={`riot-dl-fill ${isIndeterminate ? "indeterminate" : ""}`}
                        style={
                          isIndeterminate ? undefined : { width: `${clampedPct}%` }
                        }
                      />
                    </div>
                    <div className="riot-dl-meta">
                      <span>
                        {sizeText ||
                          updateProgress.message ||
                          (language === "vi"
                            ? "Đang xác thực dữ liệu..."
                            : "Verifying files...")}
                      </span>
                      {speedText && (
                        <span className="riot-dl-speed">{speedText}</span>
                      )}
                    </div>
                  </>
                ) : (
                  <button
                    type="button"
                    className="riot-drawer-update-btn"
                    onClick={() => {
                      onApplyUpdate();
                      setDrawerOpen(false);
                    }}
                  >
                    <Download size={14} />
                    <span>
                      {language === "vi" ? "Cập nhật ngay" : "Update now"}
                    </span>
                  </button>
                )}
              </div>
            </>
          )}

          {onLogout && (
            <>
              <div className="riot-drawer-divider" />
              <button
                type="button"
                className="riot-drawer-item danger"
                onClick={() => {
                  setDrawerOpen(false);
                  onLogout();
                }}
              >
                <LogOut size={16} />
                <span>{language === "vi" ? "Đăng xuất" : "Sign out"}</span>
              </button>
            </>
          )}
        </div>
      )}
    </div>
  );
}

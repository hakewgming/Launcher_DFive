import { useEffect, useRef, useState } from "react";
import {
  Bell,
  BookOpen,
  Calendar,
  Globe,
  Home,
  LogOut,
  MessageSquare,
  Newspaper,
  RefreshCw,
  Settings,
  ShoppingBag,
  User,
} from "lucide-react";
import type {
  Language,
  NavTab,
  NotificationItem,
  UpdateProgress,
} from "@/types/launcher";
import { getTranslations } from "@/i18n/translations";
import { openExternalUrl } from "@/services/tauriBridge";

interface LeftRailProps {
  activeTab: NavTab;
  language: Language;
  username?: string;
  displayName?: string;
  role?: string;
  isGameRunning?: boolean;
  notifications: NotificationItem[];
  updateProgress: UpdateProgress;
  hasUpdateAvailable?: boolean;
  discordUrl: string;
  websiteUrl: string;
  rulesUrl: string;
  onSelectTab: (tab: NavTab) => void;
  onOpenEvents: () => void;
  onCheckUpdate: () => void;
  onToggleLanguage: () => void;
  onMarkNotificationsRead: () => void;
  onLogout?: () => void;
}

export function LeftRail({
  activeTab,
  language,
  username,
  displayName,
  role,
  isGameRunning = false,
  notifications,
  updateProgress,
  hasUpdateAvailable = false,
  discordUrl,
  websiteUrl,
  rulesUrl,
  onSelectTab,
  onOpenEvents,
  onCheckUpdate,
  onToggleLanguage,
  onMarkNotificationsRead,
  onLogout,
}: LeftRailProps) {
  const t = getTranslations(language);
  const [accountOpen, setAccountOpen] = useState(false);
  const [notifExpanded, setNotifExpanded] = useState(false);
  const popoverRef = useRef<HTMLDivElement>(null);

  const isVi = language === "vi";
  const unreadCount = notifications.filter((n) => n.unread).length;
  const shownName = (displayName || username || "Player").trim();
  const initial = shownName.charAt(0).toUpperCase();

  const isDownloading = updateProgress.stage === "downloading";
  const isVerifying =
    updateProgress.stage === "checking" || updateProgress.stage === "verifying";
  const isUpdating = isDownloading || isVerifying;
  const pct = Math.max(0, Math.min(100, Math.round(updateProgress.progress)));

  const ringRadius = 21;
  const ringCircumference = 2 * Math.PI * ringRadius;
  const ringDashOffset = isVerifying
    ? ringCircumference * 0.68
    : ringCircumference * (1 - pct / 100);

  useEffect(() => {
    if (!accountOpen) return;
    const onPointerDown = (e: MouseEvent) => {
      if (popoverRef.current && !popoverRef.current.contains(e.target as Node)) {
        setAccountOpen(false);
        setNotifExpanded(false);
      }
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setAccountOpen(false);
        setNotifExpanded(false);
      }
    };
    document.addEventListener("mousedown", onPointerDown);
    window.addEventListener("keydown", onKeyDown);
    return () => {
      document.removeEventListener("mousedown", onPointerDown);
      window.removeEventListener("keydown", onKeyDown);
    };
  }, [accountOpen]);

  return (
    <aside className="aaa-sidebar" aria-label="DFive Navigation">
      {/* Top: Exact DF Logo preserving aspect ratio + optional update ring */}
      <button
        type="button"
        className="aaa-sidebar-logo-btn"
        onClick={() => onSelectTab("home")}
        title="Dual Fate Roleplay"
        aria-label="Dual Fate Roleplay Home"
      >
        {isUpdating && (
          <svg
            className={`aaa-logo-ring ${isVerifying ? "spin" : ""}`}
            viewBox="0 0 48 48"
            aria-hidden="true"
          >
            <circle
              cx="24"
              cy="24"
              r={ringRadius}
              fill="none"
              stroke="rgba(255, 255, 255, 0.14)"
              strokeWidth="2.5"
            />
            <circle
              cx="24"
              cy="24"
              r={ringRadius}
              fill="none"
              stroke="#FF7A18"
              strokeWidth="2.5"
              strokeLinecap="round"
              strokeDasharray={ringCircumference}
              strokeDashoffset={ringDashOffset}
            />
          </svg>
        )}
        <img
          src="/brand/df-sidebar-logo.png"
          alt="DF"
          className="aaa-sidebar-logo-img"
          draggable={false}
        />
        {hasUpdateAvailable && !isUpdating && (
          <span className="aaa-logo-update-dot" aria-hidden="true" />
        )}
      </button>

      {/* Middle: Minimalist AAA Navigation Icons */}
      <nav className="aaa-sidebar-nav">
        <button
          type="button"
          className={`aaa-nav-btn ${activeTab === "home" ? "active" : ""}`}
          onClick={() => onSelectTab("home")}
          data-tooltip={isVi ? "Trang chủ" : "Home"}
          aria-label={isVi ? "Trang chủ" : "Home"}
        >
          <Home size={20} strokeWidth={2} />
        </button>

        <button
          type="button"
          className={`aaa-nav-btn ${activeTab === "updates" ? "active" : ""}`}
          onClick={() => onSelectTab("updates")}
          data-tooltip={isVi ? "Tin tức" : "News"}
          aria-label={isVi ? "Tin tức" : "News"}
        >
          <Newspaper size={20} strokeWidth={2} />
        </button>

        <button
          type="button"
          className="aaa-nav-btn"
          onClick={onOpenEvents}
          data-tooltip={isVi ? "Sự kiện" : "Events"}
          aria-label={isVi ? "Sự kiện" : "Events"}
        >
          <Calendar size={20} strokeWidth={2} />
        </button>

        <button
          type="button"
          className="aaa-nav-btn"
          onClick={() => void openExternalUrl(websiteUrl)}
          data-tooltip={isVi ? "Cửa hàng" : "Store"}
          aria-label={isVi ? "Cửa hàng" : "Store"}
        >
          <ShoppingBag size={20} strokeWidth={2} />
        </button>

        <button
          type="button"
          className="aaa-nav-btn"
          onClick={() => void openExternalUrl(rulesUrl)}
          data-tooltip={isVi ? "Luật server" : "Server Rules"}
          aria-label={isVi ? "Luật server" : "Server Rules"}
        >
          <BookOpen size={20} strokeWidth={2} />
        </button>

        <button
          type="button"
          className="aaa-nav-btn discord"
          onClick={() => void openExternalUrl(discordUrl)}
          data-tooltip="Discord"
          aria-label="Discord"
        >
          <MessageSquare size={20} strokeWidth={2} />
        </button>
      </nav>

      {/* Bottom: Settings + User Avatar */}
      <div className="aaa-sidebar-footer" ref={popoverRef}>
        <button
          type="button"
          className={`aaa-nav-btn ${activeTab === "settings" ? "active" : ""}`}
          onClick={() => onSelectTab("settings")}
          data-tooltip={isVi ? "Cài đặt" : "Settings"}
          aria-label={isVi ? "Cài đặt" : "Settings"}
        >
          <Settings size={20} strokeWidth={2} />
        </button>

        <button
          type="button"
          className={`aaa-avatar-btn ${accountOpen ? "open" : ""}`}
          onClick={() => setAccountOpen((prev) => !prev)}
          data-tooltip={username || "Player"}
          aria-label={isVi ? "Tài khoản" : "Account"}
        >
          {username ? (
            <span className="aaa-avatar-initial">{initial}</span>
          ) : (
            <User size={18} />
          )}
          <span
            className={`aaa-avatar-status ${isGameRunning ? "in-game" : ""}`}
          />
          {unreadCount > 0 && <span className="aaa-avatar-unread" />}
        </button>

        {accountOpen && (
          <div className="aaa-account-popover" role="menu">
            <div className="riot-account-head">
              <div className="riot-account-avatar-sm">{initial}</div>
              <div className="riot-account-meta">
                <div className="riot-account-name">{shownName}</div>
                <div className="riot-account-tag">
                  @{username || "player"} · {(role || "Member").toUpperCase()}
                </div>
                <div
                  className={`riot-account-live-pill ${isGameRunning ? "in-game" : ""}`}
                >
                  <span className="riot-account-live-dot" />
                  <span>
                    {isGameRunning
                      ? isVi
                        ? "Đang trong thành phố"
                        : "In Dual Fate City"
                      : isVi
                        ? "Tài khoản đã xác thực"
                        : "Verified DFive Account"}
                  </span>
                </div>
              </div>
            </div>

            <div className="riot-drawer-divider" />

            <button
              type="button"
              className="riot-drawer-item"
              onClick={() => {
                setAccountOpen(false);
                onSelectTab("settings");
              }}
            >
              <Settings size={15} />
              <span>{t.nav.settings}</span>
            </button>

            <button
              type="button"
              className="riot-drawer-item"
              onClick={() => {
                setAccountOpen(false);
                onCheckUpdate();
              }}
            >
              <RefreshCw size={15} />
              <span>{isVi ? "Kiểm tra cập nhật" : "Check for updates"}</span>
            </button>

            <button
              type="button"
              className="riot-drawer-item"
              onClick={onToggleLanguage}
            >
              <Globe size={15} />
              <span>{isVi ? "Ngôn ngữ" : "Language"}</span>
              <span className="riot-menu-badge">{language.toUpperCase()}</span>
            </button>

            <button
              type="button"
              className="riot-drawer-item"
              onClick={() => setNotifExpanded((prev) => !prev)}
            >
              <Bell size={15} />
              <span>{t.topbar.notifications}</span>
              {unreadCount > 0 && (
                <span className="riot-menu-badge accent">{unreadCount}</span>
              )}
            </button>

            {notifExpanded && (
              <div className="riot-inline-notifs">
                {unreadCount > 0 && (
                  <button
                    type="button"
                    className="riot-mark-read-btn"
                    onClick={onMarkNotificationsRead}
                  >
                    {t.topbar.markRead}
                  </button>
                )}
                {notifications.length === 0 ? (
                  <div className="riot-notif-empty">
                    {isVi ? "Không có thông báo mới" : "No new notifications"}
                  </div>
                ) : (
                  notifications.map((item) => (
                    <div
                      key={item.id}
                      className={`riot-notif-row ${item.unread ? "unread" : ""}`}
                    >
                      <span className="riot-notif-msg">
                        {isVi ? item.titleVi : item.titleEn}
                      </span>
                      <span className="riot-notif-time">{item.time}</span>
                    </div>
                  ))
                )}
              </div>
            )}

            {onLogout && (
              <>
                <div className="riot-drawer-divider" />
                <button
                  type="button"
                  className="riot-drawer-item danger"
                  onClick={() => {
                    setAccountOpen(false);
                    onLogout();
                  }}
                >
                  <LogOut size={15} />
                  <span>{isVi ? "Đăng xuất" : "Sign Out"}</span>
                </button>
              </>
            )}
          </div>
        )}
      </div>
    </aside>
  );
}

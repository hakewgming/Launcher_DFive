import { useEffect, useRef, useState } from "react";
import {
  Bell,
  Globe,
  LogOut,
  Minus,
  Settings,
  User,
  X,
} from "lucide-react";
import type { Language, NotificationItem } from "@/types/launcher";
import { getTranslations } from "@/i18n/translations";
import { windowClose, windowMinimize } from "@/services/tauriBridge";

interface TopBarProps {
  language: Language;
  notifications: NotificationItem[];
  username?: string;
  displayName?: string;
  role?: string;
  isGameRunning?: boolean;
  onOpenSettings: () => void;
  onLogout?: () => void;
  onToggleLanguage: () => void;
  onMarkNotificationsRead: () => void;
}

export function TopBar({
  language,
  notifications,
  username,
  displayName,
  role,
  isGameRunning = false,
  onOpenSettings,
  onLogout,
  onToggleLanguage,
  onMarkNotificationsRead,
}: TopBarProps) {
  const t = getTranslations(language);
  const [menuOpen, setMenuOpen] = useState(false);
  const [notifExpanded, setNotifExpanded] = useState(false);
  const menuRef = useRef<HTMLDivElement>(null);

  const unreadCount = notifications.filter((n) => n.unread).length;
  const shownName = (displayName || username || "Player").trim();
  const initial = shownName.charAt(0).toUpperCase();

  useEffect(() => {
    const onDocClick = (e: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(e.target as Node)) {
        setMenuOpen(false);
        setNotifExpanded(false);
      }
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setMenuOpen(false);
        setNotifExpanded(false);
      }
    };
    document.addEventListener("mousedown", onDocClick);
    window.addEventListener("keydown", onKeyDown);
    return () => {
      document.removeEventListener("mousedown", onDocClick);
      window.removeEventListener("keydown", onKeyDown);
    };
  }, []);

  return (
    <header className="riot-top-right" ref={menuRef}>
      {/* Slim frameless window controls flush at top-right edge */}
      <div className="riot-win-controls">
        <button
          type="button"
          className="riot-win-btn"
          onClick={() => void windowMinimize()}
          aria-label="Minimize"
          title={language === "vi" ? "Thu nhỏ" : "Minimize"}
        >
          <Minus size={14} strokeWidth={2.2} />
        </button>
        <button
          type="button"
          className="riot-win-btn close"
          onClick={() => void windowClose()}
          aria-label="Close"
          title={language === "vi" ? "Đóng" : "Close"}
        >
          <X size={14} strokeWidth={2.2} />
        </button>
      </div>

      {/* Single 42x42 circular account avatar button right below window controls */}
      <button
        type="button"
        className={`riot-avatar-btn riot-has-tooltip-left ${menuOpen ? "open" : ""}`}
        onClick={() => setMenuOpen((prev) => !prev)}
        aria-label={language === "vi" ? "Tài khoản & Cài đặt" : "Account & Settings"}
        data-tooltip={language === "vi" ? "Tài khoản & Cài đặt" : "Account & Settings"}
      >
        {username ? (
          <span className="riot-avatar-initial">{initial}</span>
        ) : (
          <User size={18} />
        )}
        {unreadCount > 0 && <span className="riot-avatar-unread" />}
      </button>

      {/* Account dropdown menu */}
      {menuOpen && (
        <div className="riot-account-menu" role="menu">
          <div className="riot-account-head">
            <div className="riot-account-avatar-sm">{initial}</div>
            <div className="riot-account-meta">
              <div className="riot-account-name">{shownName}</div>
              <div className="riot-account-tag">
                @{username || "player"} · {(role || "Member").toUpperCase()}
              </div>
              <div className={`riot-account-live-pill ${isGameRunning ? "in-game" : ""}`}>
                <span className="riot-account-live-dot" />
                <span>
                  {isGameRunning
                    ? language === "vi"
                      ? "Đang trong thành phố"
                      : "In Dual Fate City"
                    : language === "vi"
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
              setMenuOpen(false);
              onOpenSettings();
            }}
          >
            <Settings size={15} />
            <span>{t.nav.settings}</span>
          </button>

          <button
            type="button"
            className="riot-drawer-item"
            onClick={onToggleLanguage}
          >
            <Globe size={15} />
            <span>{language === "vi" ? "Ngôn ngữ" : "Language"}</span>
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
                  {language === "vi" ? "Không có thông báo mới" : "No new notifications"}
                </div>
              ) : (
                notifications.map((item) => (
                  <div
                    key={item.id}
                    className={`riot-notif-row ${item.unread ? "unread" : ""}`}
                  >
                    <span className="riot-notif-msg">
                      {language === "vi" ? item.titleVi : item.titleEn}
                    </span>
                    <span className="riot-notif-time">{item.time}</span>
                  </div>
                ))
              )}
            </div>
          )}

          {username && onLogout && (
            <>
              <div className="riot-drawer-divider" />
              <button
                type="button"
                className="riot-drawer-item danger"
                onClick={() => {
                  setMenuOpen(false);
                  onLogout();
                }}
              >
                <LogOut size={15} />
                <span>{language === "vi" ? "Đăng xuất" : "Sign out"}</span>
              </button>
            </>
          )}
        </div>
      )}
    </header>
  );
}

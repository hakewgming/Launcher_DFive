import { useState } from "react";
import { Bell, LogOut, Minus, User, Wifi, WifiOff, X } from "lucide-react";
import type {
  Language,
  NotificationItem,
  ServerStatus,
} from "@/types/launcher";
import { getTranslations } from "@/i18n/translations";
import { windowClose, windowMinimize } from "@/services/tauriBridge";

interface TopBarProps {
  language: Language;
  serverStatus: ServerStatus;
  notifications: NotificationItem[];
  username?: string;
  onLogout?: () => void;
  onToggleLanguage: () => void;
  onMarkNotificationsRead: () => void;
}

export function TopBar({
  language,
  serverStatus,
  notifications,
  username,
  onLogout,
  onToggleLanguage,
  onMarkNotificationsRead,
}: TopBarProps) {
  const t = getTranslations(language);
  const [notifOpen, setNotifOpen] = useState(false);

  const unreadCount = notifications.filter((n) => n.unread).length;

  return (
    <header className="top-bar">
      <div className="top-pill-group glass-pill">
        <div className={`status-chip ${serverStatus.online ? "" : "offline"}`}>
          <span className="pulse-dot" />
          {serverStatus.online ? <Wifi size={13} /> : <WifiOff size={13} />}
          <span>
            {serverStatus.online
              ? `${t.topbar.online} • ${serverStatus.ping}ms`
              : t.topbar.offline}
          </span>
        </div>

        {username && (
          <div
            className="status-chip"
            style={{
              background: "rgba(255, 122, 24, 0.14)",
              borderColor: "rgba(255, 122, 24, 0.35)",
              color: "#ffd29d",
            }}
          >
            <User size={13} />
            <span>{username}</span>
          </div>
        )}

        <button
          type="button"
          className="lang-btn"
          onClick={onToggleLanguage}
          title="Switch VI / EN"
        >
          {language.toUpperCase()}
        </button>

        <button
          type="button"
          className="icon-circle-btn"
          onClick={() => setNotifOpen((prev) => !prev)}
          aria-label={t.topbar.notifications}
        >
          <Bell size={16} />
          {unreadCount > 0 && <span className="unread-dot" />}
        </button>

        {username && onLogout && (
          <button
            type="button"
            className="icon-circle-btn danger"
            onClick={onLogout}
            title={language === "vi" ? "Đăng xuất tài khoản" : "Sign out"}
            aria-label="Logout"
          >
            <LogOut size={15} />
          </button>
        )}
      </div>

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

      {notifOpen && (
        <div className="notif-popover">
          <div className="notif-header">
            <span>{t.topbar.notifications}</span>
            {unreadCount > 0 && (
              <button
                type="button"
                className="notif-mark-btn"
                onClick={onMarkNotificationsRead}
              >
                {t.topbar.markRead}
              </button>
            )}
          </div>
          <div className="notif-list">
            {notifications.map((item) => (
              <div
                key={item.id}
                className={`notif-item ${item.unread ? "unread" : ""}`}
              >
                <span>{language === "vi" ? item.titleVi : item.titleEn}</span>
                <span className="notif-time">{item.time}</span>
              </div>
            ))}
          </div>
        </div>
      )}
    </header>
  );
}

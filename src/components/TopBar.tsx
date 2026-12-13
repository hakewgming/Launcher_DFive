import { useState } from "react";
import { Bell, LogIn, LogOut, Minus, Wifi, WifiOff, X } from "lucide-react";
import type {
  Language,
  NotificationItem,
  ServerStatus,
  UserProfile,
} from "@/types/launcher";
import { getTranslations } from "@/i18n/translations";
import { windowClose, windowMinimize } from "@/services/tauriBridge";

interface TopBarProps {
  language: Language;
  serverStatus: ServerStatus;
  user: UserProfile | null;
  notifications: NotificationItem[];
  onToggleLanguage: () => void;
  onOpenLogin: () => void;
  onLogout: () => void;
  onMarkNotificationsRead: () => void;
}

export function TopBar({
  language,
  serverStatus,
  user,
  notifications,
  onToggleLanguage,
  onOpenLogin,
  onLogout,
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

        {user ? (
          <button
            type="button"
            className="profile-pill"
            onClick={onLogout}
            title={t.topbar.signOut}
          >
            <div className="profile-avatar">
              {user.displayName.slice(0, 1).toUpperCase()}
            </div>
            <div className="profile-meta">
              <span className="profile-name">{user.displayName}</span>
              <span className="profile-sub">
                {user.isDemo ? t.topbar.demoMode : user.role}
              </span>
            </div>
            <LogOut size={14} style={{ opacity: 0.7 }} />
          </button>
        ) : (
          <button
            type="button"
            className="profile-pill"
            onClick={onOpenLogin}
          >
            <div className="profile-avatar">
              <LogIn size={14} />
            </div>
            <div className="profile-meta">
              <span className="profile-name">{t.topbar.signIn}</span>
              <span className="profile-sub">{t.topbar.account}</span>
            </div>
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

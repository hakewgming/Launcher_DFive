import { useCallback, useEffect, useMemo, useState } from "react";
import {
  HERO_FEED_ITEMS,
  INITIAL_NOTIFICATIONS,
  LAUNCHER_CONFIG,
} from "@/config/launcher.config";
import { getTranslations } from "@/i18n/translations";
import { clearSession, loadSavedSession } from "@/services/authApi";
import {
  bootstrapWorkspace,
  clearClientCache,
  DEFAULT_SETTINGS,
  detectGtaPath,
  fetchServerStatus,
  launchGame,
  loadSettings,
  runAutoUpdate,
  saveSettings,
  updateDiscordPresence,
  windowStartDragging,
} from "@/services/tauriBridge";
import type {
  LauncherSettings,
  NavTab,
  NotificationItem,
  ServerStatus,
  UpdateProgress,
  UserProfile,
} from "@/types/launcher";
import { FeedStack } from "@/components/FeedStack";
import { HeroSection } from "@/components/HeroSection";
import { LeftRail } from "@/components/LeftRail";
import { LoginModal } from "@/components/LoginModal";
import { ServerOverlay } from "@/components/ServerOverlay";
import { SettingsOverlay } from "@/components/SettingsOverlay";
import { TopBar } from "@/components/TopBar";
import { UpdatesOverlay } from "@/components/UpdatesOverlay";

export default function App() {
  const [activeTab, setActiveTab] = useState<NavTab>("home");
  const [activeFeedId, setActiveFeedId] = useState<string>(
    HERO_FEED_ITEMS[0].id
  );
  const [settings, setSettings] = useState<LauncherSettings>(DEFAULT_SETTINGS);
  const [serverStatus, setServerStatus] = useState<ServerStatus>({
    online: false,
    players: 0,
    maxPlayers: LAUNCHER_CONFIG.mainServer.maxPlayers,
    ping: 0,
    hostname: LAUNCHER_CONFIG.mainServer.name,
    mapname: "Los Santos",
  });
  const [user, setUser] = useState<UserProfile | null>(() =>
    loadSavedSession()
  );
  const [loginOpen, setLoginOpen] = useState(false);
  const [notifications, setNotifications] = useState<NotificationItem[]>(
    INITIAL_NOTIFICATIONS
  );
  const [updateProgress, setUpdateProgress] = useState<UpdateProgress>({
    stage: "idle",
    progress: 0,
    message: "",
  });
  const [isLaunching, setIsLaunching] = useState(false);
  const [isClearingCache, setIsClearingCache] = useState(false);
  const [toast, setToast] = useState<string | null>(null);

  const t = getTranslations(settings.language);

  const showToast = useCallback((message: string) => {
    setToast(message);
    window.setTimeout(() => {
      setToast((prev) => (prev === message ? null : prev));
    }, 4200);
  }, []);

  // Bootstrap local DFive workspace folders & load saved settings on startup
  useEffect(() => {
    void (async () => {
      await bootstrapWorkspace();
      const loaded = await loadSettings();
      if (!loaded.gtaPath) {
        const detected = await detectGtaPath();
        if (detected.found && detected.path) {
          loaded.gtaPath = detected.path;
          await saveSettings(loaded);
        }
      }
      setSettings(loaded);
    })();
  }, []);

  // Poll real live main server status every 10 seconds
  useEffect(() => {
    const refresh = () => {
      void fetchServerStatus(settings.serverHost, settings.serverPort).then(
        setServerStatus
      );
    };
    refresh();
    const timer = window.setInterval(refresh, 10000);
    return () => window.clearInterval(timer);
  }, [settings.serverHost, settings.serverPort]);

  // Sync Discord Rich Presence
  useEffect(() => {
    void updateDiscordPresence(
      settings.discordRpcEnabled,
      LAUNCHER_CONFIG.mainServer.name,
      serverStatus.online
        ? `${serverStatus.players}/${serverStatus.maxPlayers} online • Launcher`
        : "DFive Launcher • Ready"
    );
  }, [
    settings.discordRpcEnabled,
    serverStatus.online,
    serverStatus.players,
    serverStatus.maxPlayers,
  ]);

  // ESC closes overlays/modals
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        if (loginOpen) setLoginOpen(false);
        else if (activeTab !== "home") setActiveTab("home");
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [loginOpen, activeTab]);

  const activeFeedItem = useMemo(
    () =>
      HERO_FEED_ITEMS.find((item) => item.id === activeFeedId) ??
      HERO_FEED_ITEMS[0],
    [activeFeedId]
  );

  const handleToggleLanguage = async () => {
    const nextLang = settings.language === "vi" ? "en" : "vi";
    const next = { ...settings, language: nextLang as "vi" | "en" };
    setSettings(next);
    await saveSettings(next);
  };

  const handleSaveSettings = async (next: LauncherSettings) => {
    setSettings(next);
    await saveSettings(next);
    setActiveTab("home");
    showToast(getTranslations(next.language).settings.savedToast);
  };

  const handlePartialSettingsUpdate = (partial: Partial<LauncherSettings>) => {
    setSettings((prev) => {
      const next = { ...prev, ...partial };
      void saveSettings(next);
      return next;
    });
  };

  const handleClearCache = async () => {
    setIsClearingCache(true);
    try {
      const res = await clearClientCache(settings.clientPath);
      if (res.clearedBytes > 0) {
        const mb = (res.clearedBytes / (1024 * 1024)).toFixed(1);
        showToast(t.hero.cacheCleared(mb));
      } else {
        showToast(t.hero.cacheEmpty);
      }
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    } finally {
      setIsClearingCache(false);
    }
  };

  const handleCheckUpdateOnly = async () => {
    setActiveTab("home");
    try {
      const msg = await runAutoUpdate(
        settings.updaterMode,
        settings.updaterUrl,
        settings.clientPath,
        setUpdateProgress
      );
      showToast(msg);
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    } finally {
      window.setTimeout(() => {
        setUpdateProgress({ stage: "idle", progress: 0, message: "" });
      }, 900);
    }
  };

  const handlePlay = async () => {
    if (!user) {
      showToast(t.hero.loginRequiredToast);
      setLoginOpen(true);
      return;
    }

    if (!settings.gtaPath.trim()) {
      showToast(t.hero.gtaMissingToast);
      setActiveTab("settings");
      return;
    }

    try {
      if (settings.autoUpdateOnPlay) {
        await runAutoUpdate(
          settings.updaterMode,
          settings.updaterUrl,
          settings.clientPath,
          setUpdateProgress
        );
      }

      setIsLaunching(true);
      void updateDiscordPresence(
        settings.discordRpcEnabled,
        `Đang chơi ${LAUNCHER_CONFIG.mainServer.name}`,
        `${user.displayName} • Direct Connect`
      );
      const result = await launchGame({
        gtaPath: settings.gtaPath,
        clientPath: settings.clientPath,
        serverHost: settings.serverHost,
        serverPort: settings.serverPort,
        launchArgs: settings.launchArgs,
        username: user.username,
        authToken: user.token,
      });
      showToast(result);
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    } finally {
      setIsLaunching(false);
      window.setTimeout(() => {
        setUpdateProgress({ stage: "idle", progress: 0, message: "" });
      }, 900);
    }
  };

  return (
    <main className="launcher-shell">
      {/* Full-bleed crossfading GTA V / Server artworks */}
      <div className="hero-backdrop" aria-hidden="true">
        {HERO_FEED_ITEMS.map((item) => (
          <img
            key={item.id}
            src={item.artwork}
            alt=""
            className={`hero-backdrop-img ${item.id === activeFeedItem.id ? "active" : ""}`}
          />
        ))}
      </div>
      <div className="hero-vignette" aria-hidden="true" />

      {/* Top frameless window drag region */}
      <div
        className="window-drag-region"
        onMouseDown={() => void windowStartDragging()}
      />

      {/* Left vertical floating pill */}
      <LeftRail
        activeTab={activeTab}
        language={settings.language}
        onSelectTab={setActiveTab}
      />

      {/* Top-right floating pill */}
      <TopBar
        language={settings.language}
        serverStatus={serverStatus}
        user={user}
        notifications={notifications}
        onToggleLanguage={() => void handleToggleLanguage()}
        onOpenLogin={() => setLoginOpen(true)}
        onLogout={() => {
          clearSession();
          setUser(null);
        }}
        onMarkNotificationsRead={() =>
          setNotifications((prev) => prev.map((n) => ({ ...n, unread: false })))
        }
      />

      {/* Bottom-left Hero CTA */}
      <HeroSection
        language={settings.language}
        activeItem={activeFeedItem}
        serverStatus={serverStatus}
        updateProgress={updateProgress}
        isLaunching={isLaunching}
        isClearingCache={isClearingCache}
        onPlay={() => void handlePlay()}
        onClearCache={() => void handleClearCache()}
        onOpenSettings={() => setActiveTab("settings")}
      />

      {/* Right-edge glassmorphic feed cards */}
      <FeedStack
        language={settings.language}
        items={HERO_FEED_ITEMS}
        activeId={activeFeedItem.id}
        serverStatus={serverStatus}
        onSelect={setActiveFeedId}
        onViewMore={() => setActiveTab("updates")}
      />

      {/* Glassmorphic Overlays */}
      {activeTab === "server" && (
        <ServerOverlay
          language={settings.language}
          settings={settings}
          onUpdateSettings={handlePartialSettingsUpdate}
          onClose={() => setActiveTab("home")}
          onToast={showToast}
        />
      )}

      {activeTab === "updates" && (
        <UpdatesOverlay
          language={settings.language}
          items={HERO_FEED_ITEMS}
          onClose={() => setActiveTab("home")}
          onSelectPreview={(id) => {
            setActiveFeedId(id);
            setActiveTab("home");
          }}
          onTriggerUpdateCheck={() => void handleCheckUpdateOnly()}
        />
      )}

      {activeTab === "settings" && (
        <SettingsOverlay
          language={settings.language}
          settings={settings}
          onSave={(next) => void handleSaveSettings(next)}
          onClearCache={() => void handleClearCache()}
          onClose={() => setActiveTab("home")}
          onToast={showToast}
        />
      )}

      {loginOpen && (
        <LoginModal
          language={settings.language}
          authApiUrl={settings.authApiUrl}
          onSuccess={(loggedIn) => {
            setUser(loggedIn);
            setLoginOpen(false);
            showToast(t.auth.welcomeToast(loggedIn.displayName));
          }}
          onClose={() => setLoginOpen(false)}
        />
      )}

      {toast && <div className="toast-banner">{toast}</div>}
    </main>
  );
}

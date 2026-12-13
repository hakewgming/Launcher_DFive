import { useCallback, useEffect, useMemo, useState } from "react";
import {
  HERO_FEED_ITEMS,
  INITIAL_NOTIFICATIONS,
  LAUNCHER_CONFIG,
} from "@/config/launcher.config";
import { getTranslations } from "@/i18n/translations";
import {
  bootstrapWorkspace,
  checkAppSelfUpdate,
  clearClientCache,
  DEFAULT_SETTINGS,
  detectGtaPath,
  fetchServerStatus,
  installAppSelfUpdate,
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
} from "@/types/launcher";
import { FeedStack } from "@/components/FeedStack";
import { HeroSection } from "@/components/HeroSection";
import { LeftRail } from "@/components/LeftRail";
import { SelfUpdateBanner } from "@/components/SelfUpdateBanner";
import { SettingsOverlay } from "@/components/SettingsOverlay";
import { StartupSplash } from "@/components/StartupSplash";
import { TopBar } from "@/components/TopBar";
import { UpdatesOverlay } from "@/components/UpdatesOverlay";

export default function App() {
  const [bootReady, setBootReady] = useState(false);
  const [bootProgress, setBootProgress] = useState(12);
  const [bootStatus, setBootStatus] = useState("Đang khởi tạo DFive Launcher...");
  const [bootSub, setBootSub] = useState("Dual Fate Roleplay • v1.0.0");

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

  // Startup Splash Sequence: init workspace -> load settings/GTA5 -> check Git launcher update -> enter launcher
  useEffect(() => {
    let cancelled = false;

    void (async () => {
      try {
        setBootProgress(18);
        setBootStatus("Đang khởi tạo hệ thống DFive...");
        await bootstrapWorkspace();

        setBootProgress(38);
        setBootStatus("Đang kiểm tra cấu hình & GTA V...");
        const loaded = await loadSettings();
        if (!loaded.gtaPath) {
          const detected = await detectGtaPath();
          if (detected.found && detected.path) {
            loaded.gtaPath = detected.path;
            await saveSettings(loaded);
          }
        }
        if (!cancelled) setSettings(loaded);

        setBootProgress(62);
        setBootStatus(
          loaded.language === "en"
            ? "Checking for Launcher updates from Git..."
            : "Đang kiểm tra cập nhật DFive Launcher..."
        );

        try {
          const upd = await checkAppSelfUpdate(
            "hakewgming/Launcher_DFive",
            "v1.0.0-latest"
          );

          if (!cancelled && upd?.updateAvailable) {
            setBootStatus(
              `Tìm thấy bản cập nhật mới (#${upd.latestSha}) — Đang tải...`
            );
            setBootSub("Tự động cập nhật trực tiếp, không cần gỡ bản cũ");
            await installAppSelfUpdate(
              upd.downloadUrl,
              upd.apiAssetUrl,
              (p) => {
                if (!cancelled) {
                  setBootProgress(p.progress);
                  setBootStatus(p.message);
                }
              }
            );
            return;
          }
        } catch {
          // Offline or no update access — proceed smoothly into launcher
        }

        if (!cancelled) {
          setBootProgress(100);
          setBootStatus(
            loaded.language === "en"
              ? "DFive Launcher is up to date!"
              : "DFive Launcher đã ở phiên bản mới nhất!"
          );
          await new Promise((r) => window.setTimeout(r, 420));
          if (!cancelled) setBootReady(true);
        }
      } catch {
        if (!cancelled) setBootReady(true);
      }
    })();

    return () => {
      cancelled = true;
    };
  }, []);

  // Poll real main server status every 10 seconds
  useEffect(() => {
    if (!bootReady) return;
    const refresh = () => {
      void fetchServerStatus(
        LAUNCHER_CONFIG.mainServer.host,
        LAUNCHER_CONFIG.mainServer.port
      ).then(setServerStatus);
    };
    refresh();
    const timer = window.setInterval(refresh, 10000);
    return () => window.clearInterval(timer);
  }, [bootReady]);

  // Sync Discord Rich Presence
  useEffect(() => {
    if (!bootReady) return;
    void updateDiscordPresence(
      settings.discordRpcEnabled,
      LAUNCHER_CONFIG.mainServer.name,
      serverStatus.online
        ? `${serverStatus.players}/${serverStatus.maxPlayers} online • Launcher`
        : "DFive Launcher • Ready"
    );
  }, [
    bootReady,
    settings.discordRpcEnabled,
    serverStatus.online,
    serverStatus.players,
    serverStatus.maxPlayers,
  ]);

  // ESC closes overlays
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape" && activeTab !== "home") {
        setActiveTab("home");
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [activeTab]);

  const activeFeedItem = useMemo(
    () =>
      HERO_FEED_ITEMS.find((item) => item.id === activeFeedId) ??
      HERO_FEED_ITEMS[0],
    [activeFeedId]
  );

  const updaterUrl =
    LAUNCHER_CONFIG.updater.defaultMode === "cdn"
      ? LAUNCHER_CONFIG.updater.cdnManifestUrl
      : LAUNCHER_CONFIG.updater.githubReleasesUrl;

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
        LAUNCHER_CONFIG.updater.defaultMode,
        updaterUrl,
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
    if (!settings.gtaPath.trim()) {
      showToast(t.hero.gtaMissingToast);
      setActiveTab("settings");
      return;
    }

    try {
      if (settings.autoUpdateOnPlay) {
        await runAutoUpdate(
          LAUNCHER_CONFIG.updater.defaultMode,
          updaterUrl,
          settings.clientPath,
          setUpdateProgress
        );
      }

      setIsLaunching(true);
      void updateDiscordPresence(
        settings.discordRpcEnabled,
        `Đang chơi ${LAUNCHER_CONFIG.mainServer.name}`,
        "Dual Fate Roleplay • Direct Connect"
      );
      const result = await launchGame({
        gtaPath: settings.gtaPath,
        clientPath: settings.clientPath,
        serverHost: LAUNCHER_CONFIG.mainServer.host,
        serverPort: LAUNCHER_CONFIG.mainServer.port,
        launchArgs: settings.launchArgs,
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

  if (!bootReady) {
    return (
      <StartupSplash
        statusText={bootStatus}
        progress={bootProgress}
        subText={bootSub}
      />
    );
  }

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

      {/* Periodic background check for new Git updates while launcher stays open */}
      <SelfUpdateBanner
        repo="hakewgming/Launcher_DFive"
        releaseTag="v1.0.0-latest"
        autoApply={true}
        onToast={showToast}
      />

      {/* Left vertical floating pill (Player-only navigation) */}
      <LeftRail
        activeTab={activeTab}
        language={settings.language}
        onSelectTab={setActiveTab}
      />

      {/* Top-right floating pill */}
      <TopBar
        language={settings.language}
        serverStatus={serverStatus}
        notifications={notifications}
        onToggleLanguage={() => void handleToggleLanguage()}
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

      {toast && <div className="toast-banner">{toast}</div>}
    </main>
  );
}

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { LAUNCHER_CONFIG } from "@/config/launcher.config";
import { getTranslations } from "@/i18n/translations";
import {
  fetchBestLauncherCms,
  loadCachedLauncherCms,
  type LauncherCmsConfig,
} from "@/services/launcherCmsClient";
import {
  authChangePassword,
  authLogout,
  authMe,
  authRequestPlayTicket,
  clearAuthToken,
  getSavedAuthToken,
  type AuthUserInfo,
} from "@/services/launcherAuthClient";
import {
  applyWindowDisplayMode,
  bootstrapWorkspace,
  checkAppSelfUpdate,
  clearClientCache,
  DEFAULT_SETTINGS,
  detectGtaPath,
  fetchServerStatus,
  installAppSelfUpdate,
  launchGame,
  listenAntiCheatViolations,
  loadSettings,
  runAntiCheatScan,
  saveSettings,
  startAntiCheatWatchdog,
  updateDiscordPresence,
  windowStartDragging,
} from "@/services/tauriBridge";
import type {
  LauncherSettings,
  NavTab,
  NotificationItem,
  ServerStatus,
  UpdateProgress,
  WindowDisplayMode,
} from "@/types/launcher";
import { AuthScreen } from "@/components/AuthScreen";
import { FeedStack } from "@/components/FeedStack";
import { HeroSection } from "@/components/HeroSection";
import { LeftRail } from "@/components/LeftRail";
import { SettingsOverlay } from "@/components/SettingsOverlay";
import { StartupSplash } from "@/components/StartupSplash";
import { TopBar } from "@/components/TopBar";
import { UpdatesOverlay } from "@/components/UpdatesOverlay";

interface PendingAppUpdate {
  latestSha: string;
  downloadUrl: string;
  apiAssetUrl: string;
}

export default function App() {
  const [cms, setCms] = useState<LauncherCmsConfig>(() =>
    loadCachedLauncherCms()
  );
  const [bootReady, setBootReady] = useState(false);
  const [bootProgress, setBootProgress] = useState(12);
  const [bootStatus, setBootStatus] = useState("Đang khởi tạo DFive Launcher...");
  const [bootSub] = useState("Dual Fate Roleplay • v1.0.0");

  const [activeTab, setActiveTab] = useState<NavTab>("home");
  const [activeFeedId, setActiveFeedId] = useState<string>(
    () => loadCachedLauncherCms().feedItems[0]?.id ?? "main-server"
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
    () => loadCachedLauncherCms().notifications
  );
  const [updateProgress, setUpdateProgress] = useState<UpdateProgress>({
    stage: "idle",
    progress: 0,
    message: "",
  });
  const [pendingAppUpdate, setPendingAppUpdate] =
    useState<PendingAppUpdate | null>(null);
  const [isCheckingUpdate, setIsCheckingUpdate] = useState(false);
  const [isLaunching, setIsLaunching] = useState(false);
  const [isClearingCache, setIsClearingCache] = useState(false);
  const [toast, setToast] = useState<string | null>(null);
  const [authToken, setAuthToken] = useState<string>(() => getSavedAuthToken());
  const [authUser, setAuthUser] = useState<AuthUserInfo | null>(null);
  const [authChecked, setAuthChecked] = useState(false);

  const bgmRef = useRef<HTMLAudioElement | null>(null);
  const sfxRef = useRef<HTMLAudioElement | null>(null);

  const t = getTranslations(settings.language);
  const adminCmsBaseUrl = `http://${cms.serverHost || LAUNCHER_CONFIG.mainServer.host}:40120`;

  // Auto-validate saved 30-day session token against VPS DFive FXServer Manager
  useEffect(() => {
    if (!bootReady) return;
    let active = true;
    const saved = getSavedAuthToken();
    if (!saved) {
      setAuthUser(null);
      setAuthChecked(true);
      return;
    }
    void authMe(adminCmsBaseUrl, saved)
      .then((res) => {
        if (!active) return;
        if (res.ok && res.user) {
          setAuthToken(saved);
          setAuthUser(res.user);
        } else {
          clearAuthToken();
          setAuthToken("");
          setAuthUser(null);
        }
      })
      .catch(() => {
        if (!active) return;
        setAuthUser(null);
      })
      .finally(() => {
        if (active) setAuthChecked(true);
      });
    return () => {
      active = false;
    };
  }, [bootReady, adminCmsBaseUrl]);

  const applyBgmState = useCallback((volumePct: number, muted: boolean) => {
    const audio = bgmRef.current;
    if (!audio) return;
    const clamped = Math.max(0, Math.min(100, volumePct));
    audio.volume = clamped / 100;
    audio.muted = muted || clamped === 0;
    if (!audio.muted && audio.paused) {
      void audio.play().catch(() => {});
    }
  }, []);

  const playClickSfx = useCallback(() => {
    try {
      if (!sfxRef.current) {
        const sfx = new Audio("/audio/play-sfx.wav");
        sfx.volume = 0.85;
        sfxRef.current = sfx;
      }
      sfxRef.current.currentTime = 0;
      void sfxRef.current.play().catch(() => {});
    } catch {
      // Ignore audio errors
    }
  }, []);

  // Initialize official DFive Launcher background music (35% default volume, looping)
  useEffect(() => {
    const audio = new Audio("/audio/bgm.mp3");
    audio.loop = true;
    audio.preload = "auto";
    audio.volume = (DEFAULT_SETTINGS.bgmVolume ?? 35) / 100;
    audio.muted = Boolean(DEFAULT_SETTINGS.bgmMuted);
    bgmRef.current = audio;

    const tryPlay = () => {
      if (!audio.muted && audio.paused) {
        void audio.play().catch(() => {});
      }
    };

    tryPlay();
    window.addEventListener("pointerdown", tryPlay, { once: true });
    window.addEventListener("keydown", tryPlay, { once: true });

    return () => {
      window.removeEventListener("pointerdown", tryPlay);
      window.removeEventListener("keydown", tryPlay);
      audio.pause();
      audio.src = "";
      bgmRef.current = null;
    };
  }, []);

  useEffect(() => {
    applyBgmState(settings.bgmVolume ?? 35, Boolean(settings.bgmMuted));
  }, [settings.bgmVolume, settings.bgmMuted, applyBgmState]);

  const showToast = useCallback((message: string) => {
    setToast(message);
    window.setTimeout(() => {
      setToast((prev) => (prev === message ? null : prev));
    }, 4200);
  }, []);

  // Startup Splash Sequence: init workspace -> load settings/GTA5 -> enter launcher (NO auto update check)
  useEffect(() => {
    let cancelled = false;

    void (async () => {
      try {
        setBootProgress(25);
        setBootStatus("Đang khởi tạo hệ thống DFive...");
        await bootstrapWorkspace();

        setBootProgress(65);
        setBootStatus("Đang kiểm tra cấu hình & GTA V...");
        const loaded = { ...DEFAULT_SETTINGS, ...(await loadSettings()) };
        if (!loaded.gtaPath) {
          const detected = await detectGtaPath();
          if (detected.found && detected.path) {
            loaded.gtaPath = detected.path;
            await saveSettings(loaded);
          }
        }
        if (!cancelled) {
          setSettings(loaded);
          void applyWindowDisplayMode(loaded.windowMode ?? "fullscreen");
        }

        if (!cancelled) {
          setBootProgress(100);
          setBootStatus(
            loaded.language === "en"
              ? "DFive Launcher is ready!"
              : "DFive Launcher đã sẵn sàng!"
          );
          await new Promise((r) => window.setTimeout(r, 320));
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

  // Single lightweight version comparison against GitHub Release (NO auto-download, NO timer, NO popup).
  // If a newer release exists, switches the main Play button to the white "CẬP NHẬT" button for manual update.
  useEffect(() => {
    if (!bootReady) return;
    let active = true;
    void checkAppSelfUpdate("hakewgming/Launcher_DFive", "v1.0.0-latest")
      .then((upd) => {
        if (!active) return;
        if (upd?.updateAvailable) {
          setPendingAppUpdate({
            latestSha: upd.latestSha,
            downloadUrl: upd.downloadUrl,
            apiAssetUrl: upd.apiAssetUrl,
          });
        } else {
          setPendingAppUpdate(null);
        }
      })
      .catch(() => {
        // Offline or unreachable — keep Play button in default orange state
      });
    return () => {
      active = false;
    };
  }, [bootReady]);

  // Sync live Launcher CMS (VPS IP, Port, logos, images, text, news, notifications)
  // from GitHub Raw HTTPS (for all internet players) + local DFive Admin (for VPS testing)
  useEffect(() => {
    let active = true;
    const syncCms = async () => {
      const live = await fetchBestLauncherCms(adminCmsBaseUrl);
      if (!active || !live) return;
      setCms((prev) => {
        if (prev.updatedAt && live.updatedAt && prev.updatedAt === live.updatedAt) {
          return prev;
        }
        setNotifications(live.notifications);
        return live;
      });
    };
    void syncCms();
    const timer = window.setInterval(() => void syncCms(), 30000);
    return () => {
      active = false;
      window.clearInterval(timer);
    };
  }, [adminCmsBaseUrl]);

  // Poll real main server status every 10 seconds
  useEffect(() => {
    if (!bootReady) return;
    const host = cms.serverHost || LAUNCHER_CONFIG.mainServer.host;
    const port = cms.serverPort || LAUNCHER_CONFIG.mainServer.port;
    const refresh = () => {
      void fetchServerStatus(host, port).then(setServerStatus);
    };
    refresh();
    const timer = window.setInterval(refresh, 10000);
    return () => window.clearInterval(timer);
  }, [bootReady, cms.serverHost, cms.serverPort]);

  // Sync Discord Rich Presence
  useEffect(() => {
    if (!bootReady) return;
    void updateDiscordPresence(
      settings.discordRpcEnabled,
      cms.serverName || LAUNCHER_CONFIG.mainServer.name,
      serverStatus.online
        ? `${serverStatus.players}/${serverStatus.maxPlayers} online • Launcher`
        : `${cms.brandName || "DFive"} Launcher • Ready`
    );
  }, [
    bootReady,
    cms.serverName,
    cms.brandName,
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

  const reportAntiCheatToAdmin = useCallback(
    (level: string, category: string, message: string) => {
      void fetch(`${adminCmsBaseUrl}/api/public/anticheat/report`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          username: authUser?.username || "guest",
          level,
          category,
          message,
        }),
      }).catch(() => {});
    },
    [adminCmsBaseUrl, authUser?.username]
  );

  // Listen for critical runtime anti-cheat violations from watchdog (silent background protection -> reports to DFive Admin)
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    void listenAntiCheatViolations((entry) => {
      showToast(`🛡️ Anti-Cheat: ${entry.message}`);
      reportAntiCheatToAdmin(entry.level, entry.category, entry.message);
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      if (unlisten) unlisten();
    };
  }, [showToast, reportAntiCheatToAdmin]);

  const activeFeedItem = useMemo(
    () =>
      cms.feedItems.find((item) => item.id === activeFeedId) ??
      cms.feedItems[0],
    [activeFeedId, cms.feedItems]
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
    void applyWindowDisplayMode(next.windowMode ?? "fullscreen");
    applyBgmState(next.bgmVolume ?? 35, Boolean(next.bgmMuted));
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

  const handleManualCheckUpdate = async () => {
    setActiveTab("home");
    if (isCheckingUpdate) return;
    setIsCheckingUpdate(true);
    try {
      const upd = await checkAppSelfUpdate(
        "hakewgming/Launcher_DFive",
        "v1.0.0-latest"
      );
      if (upd?.updateAvailable) {
        setPendingAppUpdate({
          latestSha: upd.latestSha,
          downloadUrl: upd.downloadUrl,
          apiAssetUrl: upd.apiAssetUrl,
        });
        showToast(
          settings.language === "vi"
            ? `Đã tìm thấy bản cập nhật mới (#${upd.latestSha})! Bấm nút "CẬP NHẬT" để cài đặt.`
            : `New update found (#${upd.latestSha})! Click "UPDATE" to install.`
        );
      } else {
        setPendingAppUpdate(null);
        showToast(
          settings.language === "vi"
            ? "DFive Launcher đã ở phiên bản mới nhất!"
            : "DFive Launcher is already up to date!"
        );
      }
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    } finally {
      setIsCheckingUpdate(false);
    }
  };

  const handleApplyManualUpdate = async () => {
    playClickSfx();
    if (!pendingAppUpdate) return;
    try {
      setUpdateProgress({
        stage: "downloading",
        progress: 5,
        message:
          settings.language === "vi"
            ? `Đang tải bản cập nhật #${pendingAppUpdate.latestSha}...`
            : `Downloading update #${pendingAppUpdate.latestSha}...`,
      });
      await installAppSelfUpdate(
        pendingAppUpdate.downloadUrl,
        pendingAppUpdate.apiAssetUrl,
        (p) => {
          setUpdateProgress({
            stage: p.progress >= 100 ? "verifying" : "downloading",
            progress: p.progress,
            message: p.message,
          });
        }
      );
      setUpdateProgress({
        stage: "verifying",
        progress: 100,
        message:
          settings.language === "vi"
            ? "Cập nhật hoàn tất!"
            : "Update complete!",
      });
      setPendingAppUpdate(null);
      showToast(
        settings.language === "vi"
          ? "Đã cài đặt cập nhật xong! Bấm CHƠI NGAY để vào game."
          : "Update installed! Click PLAY NOW to enter the game."
      );
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    } finally {
      window.setTimeout(() => {
        setUpdateProgress({ stage: "idle", progress: 0, message: "" });
      }, 900);
    }
  };

  const handleLogout = async () => {
    await authLogout(adminCmsBaseUrl, authToken);
    setAuthToken("");
    setAuthUser(null);
    setActiveTab("home");
    showToast(
      settings.language === "vi"
        ? "Đã đăng xuất tài khoản DFive."
        : "Signed out of your DFive account."
    );
  };

  const handleChangePassword = async (
    oldPassword: string,
    newPassword: string
  ) => {
    return authChangePassword(
      adminCmsBaseUrl,
      authToken,
      oldPassword,
      newPassword
    );
  };

  const handlePlay = async () => {
    playClickSfx();
    if (!authUser || !authToken) {
      showToast(
        settings.language === "vi"
          ? "Vui lòng đăng nhập tài khoản DFive trước khi vào game."
          : "Please sign in with your DFive account before playing."
      );
      return;
    }
    if (cms.maintenanceMode) {
      showToast(
        settings.language === "vi"
          ? cms.maintenanceMessageVi
          : cms.maintenanceMessageEn
      );
      return;
    }
    if (!settings.gtaPath.trim()) {
      showToast(t.hero.gtaMissingToast);
      setActiveTab("settings");
      return;
    }

    try {
      setIsLaunching(true);
      const acScan = await runAntiCheatScan(
        settings.gtaPath,
        settings.clientPath
      );
      if (acScan.blocked) {
        showToast(`🛡️ ${acScan.summary}`);
        reportAntiCheatToAdmin("CRITICAL", "SCAN", acScan.summary);
        return;
      }

      // Request short-lived Play Ticket from DFive FXServer Manager -> whitelists player IP in FXServer dfive_bridge
      const ticketRes = await authRequestPlayTicket(adminCmsBaseUrl, authToken);
      if (!ticketRes.ok) {
        showToast(
          ticketRes.message ||
            "Phiên đăng nhập không hợp lệ hoặc tài khoản đã bị khóa."
        );
        if (
          (ticketRes.message || "").includes("hết hạn") ||
          (ticketRes.message || "").includes("khóa")
        ) {
          clearAuthToken();
          setAuthToken("");
          setAuthUser(null);
        }
        return;
      }

      void startAntiCheatWatchdog();
      void updateDiscordPresence(
        settings.discordRpcEnabled,
        `Đang chơi ${cms.serverName || LAUNCHER_CONFIG.mainServer.name}`,
        `DFive • ${authUser.username}`
      );
      const result = await launchGame({
        gtaPath: settings.gtaPath,
        clientPath: settings.clientPath,
        serverHost: cms.serverHost || LAUNCHER_CONFIG.mainServer.host,
        serverPort: cms.serverPort || LAUNCHER_CONFIG.mainServer.port,
        launchArgs: settings.launchArgs,
        username: authUser.username,
        authToken,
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

  if (!bootReady || !authChecked) {
    return (
      <StartupSplash
        statusText={
          !bootReady
            ? bootStatus
            : settings.language === "vi"
              ? "Đang kiểm tra phiên đăng nhập DFive..."
              : "Verifying DFive session..."
        }
        progress={!bootReady ? bootProgress : 95}
        subText={bootSub}
        iconLogoUrl={cms.iconLogoUrl}
        wordmarkLogoUrl={cms.wordmarkLogoUrl}
        splashBackgroundUrl={cms.splashBackgroundUrl}
      />
    );
  }

  if (!authUser) {
    return (
      <AuthScreen
        language={settings.language}
        adminBaseUrl={adminCmsBaseUrl}
        brandName={cms.brandName || "DFive"}
        iconLogoUrl={cms.iconLogoUrl}
        wordmarkLogoUrl={cms.wordmarkLogoUrl}
        backgroundUrl={cms.splashBackgroundUrl}
        onAuthenticated={(token, user) => {
          setAuthToken(token);
          setAuthUser(user);
          showToast(
            settings.language === "vi"
              ? `Chào mừng ${user.username} đến với ${cms.brandName || "DFive"}!`
              : `Welcome back, ${user.username}!`
          );
        }}
      />
    );
  }

  const isMainVideoActive =
    activeFeedItem?.category === "server" ||
    activeFeedItem?.id === cms.feedItems[0]?.id;

  return (
    <main className="launcher-shell">
      {/* Main card: seamless looping video; other news/event cards: crossfade to their artwork */}
      <div className="hero-backdrop" aria-hidden="true">
        <video
          className={`hero-backdrop-video ${isMainVideoActive ? "active" : ""}`}
          src="/video/launcher-bg.mp4"
          poster={cms.feedItems[0]?.artwork || cms.splashBackgroundUrl}
          autoPlay
          loop
          muted
          playsInline
          preload="auto"
          controls={false}
          disablePictureInPicture
          disableRemotePlayback
          tabIndex={-1}
        />
        {cms.feedItems.map((item) => (
          <img
            key={item.id}
            src={item.artwork}
            alt=""
            className={`hero-backdrop-img ${!isMainVideoActive && item.id === activeFeedItem.id ? "active" : ""}`}
          />
        ))}
      </div>
      <div className="hero-vignette" aria-hidden="true" />

      {/* Top frameless window drag region */}
      <div
        className="window-drag-region"
        onMouseDown={() => void windowStartDragging()}
      />

      {/* Left vertical floating pill (Player-only navigation) */}
      <LeftRail
        activeTab={activeTab}
        language={settings.language}
        iconLogoUrl={cms.iconLogoUrl}
        brandName={cms.brandName}
        onSelectTab={setActiveTab}
      />

      {/* Top-right floating pill */}
      <TopBar
        language={settings.language}
        serverStatus={serverStatus}
        notifications={notifications}
        username={authUser.username}
        onLogout={() => void handleLogout()}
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
        hasUpdateAvailable={Boolean(pendingAppUpdate)}
        wordmarkLogoUrl={cms.wordmarkLogoUrl}
        playButtonText={
          settings.language === "vi"
            ? cms.playButtonTextVi
            : cms.playButtonTextEn
        }
        maintenanceMode={cms.maintenanceMode}
        maintenanceMessage={
          settings.language === "vi"
            ? cms.maintenanceMessageVi
            : cms.maintenanceMessageEn
        }
        onPlay={() => void handlePlay()}
        onUpdateNow={() => void handleApplyManualUpdate()}
        onOpenSettings={() => setActiveTab("settings")}
      />

      {/* Right-edge glassmorphic feed cards */}
      <FeedStack
        language={settings.language}
        items={cms.feedItems}
        activeId={activeFeedItem.id}
        serverStatus={serverStatus}
        onSelect={setActiveFeedId}
        onViewMore={() => setActiveTab("updates")}
      />

      {activeTab === "updates" && (
        <UpdatesOverlay
          language={settings.language}
          items={cms.feedItems}
          onClose={() => setActiveTab("home")}
          onSelectPreview={(id) => {
            setActiveFeedId(id);
            setActiveTab("home");
          }}
          onTriggerUpdateCheck={() => void handleManualCheckUpdate()}
        />
      )}

      {activeTab === "settings" && (
        <SettingsOverlay
          language={settings.language}
          settings={settings}
          authUser={authUser}
          isClearingCache={isClearingCache}
          onChangePassword={handleChangePassword}
          onLogout={() => void handleLogout()}
          onSave={(next) => void handleSaveSettings(next)}
          onLivePreviewAudio={(vol, muted) => applyBgmState(vol, muted)}
          onLivePreviewWindowMode={(mode: WindowDisplayMode) =>
            void applyWindowDisplayMode(mode)
          }
          onClearCache={() => void handleClearCache()}
          onClose={() => {
            applyBgmState(settings.bgmVolume ?? 35, Boolean(settings.bgmMuted));
            void applyWindowDisplayMode(settings.windowMode ?? "fullscreen");
            setActiveTab("home");
          }}
          onToast={showToast}
        />
      )}

      {toast && <div className="toast-banner">{toast}</div>}
    </main>
  );
}

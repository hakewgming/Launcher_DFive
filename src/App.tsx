import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Video, VideoOff } from "lucide-react";
import { LAUNCHER_CONFIG } from "@/config/launcher.config";
import { getTranslations } from "@/i18n/translations";
import { launcherAudio } from "@/services/launcherAudio";
import {
  fetchBestLauncherCms,
  loadCachedLauncherCms,
  resolveAuthApiBaseUrl,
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
  checkClientUpdate,
  clearClientCache,
  DEFAULT_SETTINGS,
  detectGtaPath,
  fetchDynamicNews,
  fetchServerStatus,
  getGameRunningStatus,
  installAppSelfUpdate,
  killStuckClient,
  launchGame,
  listenAntiCheatViolations,
  loadSettings,
  minimizeToTray,
  runAntiCheatScan,
  runAutoUpdate,
  saveSettings,
  startAntiCheatWatchdog,
  updateDiscordPresence,
  validateGtaPath,
  verifyAndRepairClient,
  windowMinimize,
  windowStartDragging,
} from "@/services/tauriBridge";
import type {
  HeroFeedItem,
  LauncherSettings,
  MaintenanceBanner,
  NavTab,
  NotificationItem,
  ServerStatus,
  UpdateProgress,
  WindowDisplayMode,
} from "@/types/launcher";
import { AuthScreen } from "@/components/AuthScreen";
import { BootSequence } from "@/components/BootSequence";
import { FeedStack } from "@/components/FeedStack";
import { HeroSection } from "@/components/HeroSection";
import { LeftRail } from "@/components/LeftRail";
import { SettingsOverlay } from "@/components/SettingsOverlay";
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
  const [bootOverlayVisible, setBootOverlayVisible] = useState(true);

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
  const [pendingClientUpdate, setPendingClientUpdate] = useState<string | null>(
    null
  );
  const [isCheckingUpdate, setIsCheckingUpdate] = useState(false);
  const [isLaunching, setIsLaunching] = useState(false);
  const [isGameRunning, setIsGameRunning] = useState(false);
  const [dynamicFeedItems, setDynamicFeedItems] = useState<HeroFeedItem[] | null>(
    null
  );
  const [maintenanceBanner, setMaintenanceBanner] =
    useState<MaintenanceBanner | null>(null);
  const [isClearingCache, setIsClearingCache] = useState(false);
  const [isVerifyingFiles, setIsVerifyingFiles] = useState(false);
  const [toast, setToast] = useState<string | null>(null);
  const [stuckClientMsg, setStuckClientMsg] = useState<string | null>(null);
  const [authToken, setAuthToken] = useState<string>(() => getSavedAuthToken());
  const [authUser, setAuthUser] = useState<AuthUserInfo | null>(null);
  const [authChecked, setAuthChecked] = useState(false);

  const t = getTranslations(settings.language);
  const adminCmsBaseUrl = useMemo(() => resolveAuthApiBaseUrl(cms), [cms]);
  const effectiveFeedItems = useMemo(
    () =>
      dynamicFeedItems && dynamicFeedItems.length > 0
        ? dynamicFeedItems
        : cms.feedItems,
    [dynamicFeedItems, cms.feedItems]
  );

  // Fetch dynamic news & maintenance banner without rebuilding Launcher
  useEffect(() => {
    if (!bootReady) return;
    let active = true;
    void fetchDynamicNews().then((payload) => {
      if (!active || !payload) return;
      if (payload.items && payload.items.length > 0) {
        setDynamicFeedItems(payload.items);
      }
      if (payload.maintenanceBanner) {
        setMaintenanceBanner(payload.maintenanceBanner);
      }
    });
    return () => {
      active = false;
    };
  }, [bootReady]);

  // Poll game process state every 5s so Launcher reflects "In Game" and restores BGM cleanly after exit
  useEffect(() => {
    if (!bootReady) return;
    let active = true;
    const poll = async () => {
      try {
        const running = await getGameRunningStatus();
        if (!active) return;
        setIsGameRunning((prev) => {
          if (prev && !running) {
            launcherAudio.setBgmAllowed(true);
          }
          return running;
        });
      } catch {
        // ignore in web preview
      }
    };
    void poll();
    const timer = window.setInterval(() => void poll(), 5000);
    return () => {
      active = false;
      window.clearInterval(timer);
    };
  }, [bootReady]);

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
    launcherAudio.applyBgmState(volumePct, muted);
  }, []);

  const playClickSfx = useCallback(() => {
    launcherAudio.playClickSfx();
  }, []);

  // Preload BGM + Play SFX into memory on mount and unlock Web Audio on any user gesture
  useEffect(() => {
    launcherAudio.preloadAll();
    const unlock = () => launcherAudio.unlockOnUserGesture();
    window.addEventListener("pointerdown", unlock);
    window.addEventListener("keydown", unlock);
    return () => {
      window.removeEventListener("pointerdown", unlock);
      window.removeEventListener("keydown", unlock);
      launcherAudio.dispose();
    };
  }, []);

  // Start BGM cleanly right after BootSequence intro videos finish, and sync volume/mute
  useEffect(() => {
    launcherAudio.applyBgmState(
      settings.bgmVolume ?? 35,
      Boolean(settings.bgmMuted)
    );
    launcherAudio.setBgmAllowed(!bootOverlayVisible);
  }, [bootOverlayVisible, settings.bgmVolume, settings.bgmMuted]);

  const showToast = useCallback((message: string) => {
    setToast(message);
    window.setTimeout(() => {
      setToast((prev) => (prev === message ? null : prev));
    }, 4200);
  }, []);

  // Real startup tasks running in parallel while BootSequence plays (workspace -> settings/GTA V -> triggers auth + version check)
  useEffect(() => {
    let cancelled = false;

    void (async () => {
      try {
        setBootProgress(20);
        await bootstrapWorkspace();

        if (!cancelled) setBootProgress(50);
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
          setBootProgress(78);
          setBootReady(true);
        }
      } catch {
        if (!cancelled) {
          setBootProgress(78);
          setBootReady(true);
        }
      }
    })();

    return () => {
      cancelled = true;
    };
  }, []);

  // Single lightweight version comparison against GitHub Releases for both Launcher and DFiveClient (NO auto-download).
  // If a newer release exists, switches the main Play button to the white "Cập nhật" button for manual update.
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
        // Offline or unreachable
      });

    void checkClientUpdate(
      LAUNCHER_CONFIG.updater.githubReleasesUrl,
      settings.clientPath
    )
      .then((clientUpd) => {
        if (!active) return;
        if (clientUpd?.updateAvailable) {
          setPendingClientUpdate(clientUpd.latestVersion);
        } else {
          setPendingClientUpdate(null);
        }
      })
      .catch(() => {
        // Offline or unreachable
      });

    return () => {
      active = false;
    };
  }, [bootReady, settings.clientPath]);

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

  // Poll real main server status every 10 seconds + immediately when restored from System Tray or after exiting game
  useEffect(() => {
    if (!bootReady) return;
    const host = cms.serverHost || LAUNCHER_CONFIG.mainServer.host;
    const port = cms.serverPort || LAUNCHER_CONFIG.mainServer.port;
    let consecutiveFailures = 0;

    const refresh = () => {
      void fetchServerStatus(host, port).then((next) => {
        if (next.online) {
          consecutiveFailures = 0;
          setServerStatus(next);
        } else {
          consecutiveFailures += 1;
          setServerStatus((prev) => {
            // Avoid flashing Offline on a single transient network blip when restoring from tray/exiting GTA V
            if (prev.online && consecutiveFailures < 2) {
              return prev;
            }
            return next;
          });
        }
      });
    };

    const onVisibilityOrFocus = () => {
      if (document.visibilityState === "visible") {
        refresh();
      }
    };

    refresh();
    const timer = window.setInterval(refresh, 10000);
    window.addEventListener("focus", refresh);
    document.addEventListener("visibilitychange", onVisibilityOrFocus);
    return () => {
      window.clearInterval(timer);
      window.removeEventListener("focus", refresh);
      document.removeEventListener("visibilitychange", onVisibilityOrFocus);
    };
  }, [bootReady, cms.serverHost, cms.serverPort, isGameRunning]);

  const buildDiscordPayload = useCallback(
    (overrideDetails?: string, overrideState?: string) => {
      const rpc = cms.discordRpc;
      const serverName = cms.serverName || LAUNCHER_CONFIG.mainServer.name;
      const username = authUser?.username || "Player";
      const players = String(serverStatus.players ?? 0);
      const maxPlayers = String(
        serverStatus.maxPlayers || cms.maxPlayers || LAUNCHER_CONFIG.mainServer.maxPlayers
      );
      const formatTpl = (tpl: string) =>
        tpl
          .replace(/\{serverName\}/g, serverName)
          .replace(/\{players\}/g, players)
          .replace(/\{maxPlayers\}/g, maxPlayers)
          .replace(/\{username\}/g, username);

      const defaultState = serverStatus.online
        ? formatTpl(
            rpc.state || "{players}/{maxPlayers} đang chơi • DFive Launcher"
          )
        : `${cms.brandName || "DFive"} Launcher • Sẵn sàng`;

      return {
        enabled: Boolean(settings.discordRpcEnabled && rpc.enabled),
        appId: (rpc.appId || LAUNCHER_CONFIG.discord.appId || "").trim(),
        details: overrideDetails ?? formatTpl(rpc.details || "{serverName}"),
        presenceState: overrideState ?? defaultState,
        largeImageKey: rpc.largeImageKey || "dfive_logo",
        largeImageText: formatTpl(
          rpc.largeImageText || `${serverName} • DFive`
        ),
        smallImageKey: rpc.smallImageKey || "",
        smallImageText: formatTpl(rpc.smallImageText || "DFive Launcher"),
        button1Label: rpc.button1Label || "",
        button1Url: rpc.button1Url || "",
        button2Label: rpc.button2Label || "",
        button2Url: rpc.button2Url || "",
      };
    },
    [
      cms.discordRpc,
      cms.serverName,
      cms.brandName,
      cms.maxPlayers,
      authUser?.username,
      settings.discordRpcEnabled,
      serverStatus.online,
      serverStatus.players,
      serverStatus.maxPlayers,
    ]
  );

  // Sync Discord Rich Presence on startup, on state change, and every 20s (auto-connects if Discord opens later)
  useEffect(() => {
    if (!bootReady) return;
    const sync = () => {
      void updateDiscordPresence(buildDiscordPayload());
    };
    sync();
    const timer = window.setInterval(sync, 20000);
    return () => window.clearInterval(timer);
  }, [bootReady, buildDiscordPayload]);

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

  const handleVerifyAndRepair = async () => {
    if (isVerifyingFiles) return;
    setIsVerifyingFiles(true);
    setActiveTab("home");
    try {
      const updaterMode = LAUNCHER_CONFIG.updater.defaultMode;
      const updaterUrl =
        updaterMode === "cdn"
          ? LAUNCHER_CONFIG.updater.cdnManifestUrl
          : LAUNCHER_CONFIG.updater.githubReleasesUrl;
      const result = await verifyAndRepairClient(
        updaterMode,
        updaterUrl,
        settings.clientPath,
        (p) => setUpdateProgress(p)
      );
      setPendingClientUpdate(null);
      showToast(result);
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    } finally {
      setIsVerifyingFiles(false);
      window.setTimeout(() => {
        setUpdateProgress({ stage: "idle", progress: 0, message: "" });
      }, 900);
    }
  };

  const handleManualCheckUpdate = async () => {
    setActiveTab("home");
    if (isCheckingUpdate) return;
    setIsCheckingUpdate(true);
    try {
      const [upd, clientUpd] = await Promise.all([
        checkAppSelfUpdate("hakewgming/Launcher_DFive", "v1.0.0-latest"),
        checkClientUpdate(
          LAUNCHER_CONFIG.updater.githubReleasesUrl,
          settings.clientPath
        ),
      ]);

      if (upd?.updateAvailable) {
        setPendingAppUpdate({
          latestSha: upd.latestSha,
          downloadUrl: upd.downloadUrl,
          apiAssetUrl: upd.apiAssetUrl,
        });
      } else {
        setPendingAppUpdate(null);
      }

      if (clientUpd?.updateAvailable) {
        setPendingClientUpdate(clientUpd.latestVersion);
      } else {
        setPendingClientUpdate(null);
      }

      if (upd?.updateAvailable) {
        showToast(
          settings.language === "vi"
            ? `Đã tìm thấy bản cập nhật Launcher mới (#${upd.latestSha})! Bấm nút "Cập nhật" để cài đặt.`
            : `New Launcher update found (#${upd.latestSha})! Click "Update" to install.`
        );
      } else if (clientUpd?.updateAvailable) {
        showToast(
          settings.language === "vi"
            ? `Đã có bản DFive Client mới (${clientUpd.latestVersion})! Bấm nút "Cập nhật" để tải.`
            : `New DFive Client available (${clientUpd.latestVersion})! Click "Update" to download.`
        );
      } else {
        showToast(
          settings.language === "vi"
            ? "Launcher và DFive Client đều đã ở phiên bản mới nhất!"
            : "Both Launcher and DFive Client are up to date!"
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
    if (!pendingAppUpdate && !pendingClientUpdate) return;
    try {
      if (pendingAppUpdate) {
        setUpdateProgress({
          stage: "downloading",
          progress: 5,
          message:
            settings.language === "vi"
              ? `Đang tải bản cập nhật Launcher #${pendingAppUpdate.latestSha}...`
              : `Downloading Launcher update #${pendingAppUpdate.latestSha}...`,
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
            ? "Đã cài đặt cập nhật Launcher xong! Bấm Chơi ngay để vào game."
            : "Launcher update installed! Click Play to enter the game."
        );
      } else if (pendingClientUpdate) {
        const updaterMode = LAUNCHER_CONFIG.updater.defaultMode;
        const updaterUrl =
          updaterMode === "cdn"
            ? LAUNCHER_CONFIG.updater.cdnManifestUrl
            : LAUNCHER_CONFIG.updater.githubReleasesUrl;
        const result = await runAutoUpdate(
          updaterMode,
          updaterUrl,
          settings.clientPath,
          (p) => setUpdateProgress(p)
        );
        setPendingClientUpdate(null);
        showToast(result);
      }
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

    const gtaValid = await validateGtaPath(settings.gtaPath);
    if (!gtaValid) {
      showToast(
        settings.language === "vi"
          ? "Thư mục GTA V không hợp lệ (không tìm thấy GTA5.exe). Vui lòng chọn đúng thư mục cài đặt GTA V trong Cài đặt!"
          : "Invalid GTA V folder (GTA5.exe not found). Please select your GTA V directory in Settings!"
      );
      setActiveTab("settings");
      return;
    }

    try {
      setIsLaunching(true);
      if (settings.autoUpdateOnPlay) {
        const updaterMode = LAUNCHER_CONFIG.updater.defaultMode;
        const updaterUrl =
          updaterMode === "cdn"
            ? LAUNCHER_CONFIG.updater.cdnManifestUrl
            : LAUNCHER_CONFIG.updater.githubReleasesUrl;
        await runAutoUpdate(updaterMode, updaterUrl, settings.clientPath, (p) => {
          setUpdateProgress(p);
        });
      }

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
        buildDiscordPayload(
          `Đang chơi ${cms.serverName || LAUNCHER_CONFIG.mainServer.name}`,
          `DFive • ${authUser.username}`
        )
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
      setStuckClientMsg(null);
      setIsGameRunning(true);
      // HoYoPlay / Riot Client handoff: silence launcher BGM & hide to System Tray (or minimize) as DFive Client takes focus
      launcherAudio.setBgmAllowed(false);
      window.setTimeout(() => {
        if (settings.minimizeToTrayOnPlay !== false) {
          void minimizeToTray();
        } else {
          void windowMinimize();
        }
      }, 1200);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      if (msg.includes("DFive Client đang chạy")) {
        setStuckClientMsg(msg);
      } else {
        showToast(msg);
      }
    } finally {
      setIsLaunching(false);
      window.setTimeout(() => {
        setUpdateProgress({ stage: "idle", progress: 0, message: "" });
      }, 900);
    }
  };

  const handleStopGame = async () => {
    try {
      const msg = await killStuckClient(settings.clientPath);
      setIsGameRunning(false);
      launcherAudio.setBgmAllowed(true);
      showToast(msg || "Đã đóng tiến trình game.");
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    }
  };

  const handleKillAndRelaunch = async () => {
    try {
      setStuckClientMsg(null);
      const res = await killStuckClient(settings.clientPath);
      showToast(res);
      await handlePlay();
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    }
  };

  const [theme, setTheme] = useState<"dark" | "light">(() => {
    try {
      return localStorage.getItem("dfive_theme") === "light" ? "light" : "dark";
    } catch {
      return "dark";
    }
  });

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
    try {
      localStorage.setItem("dfive_theme", theme);
    } catch {
      // ignore storage errors
    }
  }, [theme]);

  const handleToggleTheme = () => {
    setTheme((prev) => (prev === "dark" ? "light" : "dark"));
  };

  const [bgVideoEnabled, setBgVideoEnabled] = useState(true);
  const scrollContainerRef = useRef<HTMLDivElement>(null);
  const bgVideoRef = useRef<HTMLVideoElement>(null);

  const handleToggleBgVideo = () => {
    setBgVideoEnabled((prev) => {
      const next = !prev;
      const vid = bgVideoRef.current;
      if (vid) {
        if (next) {
          void vid.play().catch(() => {});
        } else {
          vid.pause();
        }
      }
      return next;
    });
  };

  const handleRetryServer = async () => {
    playClickSfx();
    const host = cms.serverHost || LAUNCHER_CONFIG.mainServer.host;
    const port = cms.serverPort || LAUNCHER_CONFIG.mainServer.port;
    const nextStatus = await fetchServerStatus(host, port);
    setServerStatus(nextStatus);
    if (nextStatus.online) {
      showToast(
        settings.language === "vi"
          ? `Server đã trực tuyến (${nextStatus.players}/${nextStatus.maxPlayers} • ${nextStatus.ping}ms)!`
          : `Server is online (${nextStatus.players}/${nextStatus.maxPlayers} • ${nextStatus.ping}ms)!`
      );
    } else {
      showToast(
        settings.language === "vi"
          ? "Server chính hiện đang ngoại tuyến. Vui lòng thử lại sau."
          : "Main server is currently offline. Please try again shortly."
      );
    }
  };

  const handleScrollToTop = () => {
    scrollContainerRef.current?.scrollTo({ top: 0, behavior: "smooth" });
  };

  const handleScrollToNews = () => {
    const el = document.getElementById("riot-news-section");
    if (el) {
      el.scrollIntoView({ behavior: "smooth", block: "start" });
    }
  };

  const bootTasksDone = bootReady && authChecked;
  const effectiveBootProgress = bootTasksDone ? 100 : bootProgress;

  const isMainVideoActive =
    bgVideoEnabled &&
    (activeFeedItem?.category === "server" ||
      activeFeedItem?.id === cms.feedItems[0]?.id);

  return (
    <>
      {bootTasksDone && !authUser && (
        <AuthScreen
          language={settings.language}
          adminBaseUrl={adminCmsBaseUrl}
          brandName={cms.brandName || "DFive"}
          iconLogoUrl={cms.iconLogoUrl}
          wordmarkLogoUrl={cms.wordmarkLogoUrl}
          backgroundUrl={cms.splashBackgroundUrl}
          pendingUpdate={pendingAppUpdate}
          updateProgress={updateProgress}
          onApplyUpdate={handleApplyManualUpdate}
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
      )}

      {bootTasksDone && authUser && (
        <main className="launcher-shell riot-shell">
          {/* Full-bleed night Los Santos Lamborghini video/image backdrop */}
          <div className="hero-backdrop" aria-hidden="true">
            <video
              ref={bgVideoRef}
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
          <div className="riot-backdrop-gradient" aria-hidden="true" />

          {/* Top frameless window drag strip */}
          <div
            className="window-drag-region"
            onMouseDown={() => void windowStartDragging()}
          />

          {/* Top-left single 52x52 DFive silver brush logo button + synced progress ring + drawer */}
          <LeftRail
            activeTab={activeTab}
            language={settings.language}
            brandName={cms.brandName}
            updateProgress={updateProgress}
            hasUpdateAvailable={Boolean(pendingAppUpdate || pendingClientUpdate)}
            pendingVersionLabel={
              pendingAppUpdate
                ? `Launcher #${pendingAppUpdate.latestSha}`
                : pendingClientUpdate
                  ? `Client ${pendingClientUpdate}`
                  : undefined
            }
            onSelectTab={setActiveTab}
            onScrollToNews={handleScrollToNews}
            onScrollToTop={handleScrollToTop}
            onCheckUpdate={() => void handleManualCheckUpdate()}
            onApplyUpdate={() => void handleApplyManualUpdate()}
            onLogout={() => void handleLogout()}
          />

          {/* Top-right slim window controls + single 42x42 circular avatar button */}
          <TopBar
            language={settings.language}
            notifications={notifications}
            username={authUser.username}
            displayName={authUser.displayName}
            role={authUser.role}
            isGameRunning={isGameRunning}
            onOpenSettings={() => setActiveTab("settings")}
            onLogout={() => void handleLogout()}
            onToggleLanguage={() => void handleToggleLanguage()}
            onMarkNotificationsRead={() =>
              setNotifications((prev) =>
                prev.map((n) => ({ ...n, unread: false }))
              )
            }
          />

          {/* Bottom-right utility button (Video/Motion toggle) */}
          <div className="riot-media-controls">
            <button
              type="button"
              className={`riot-media-btn riot-has-tooltip-left ${!bgVideoEnabled ? "muted" : ""}`}
              onClick={handleToggleBgVideo}
              data-tooltip={
                settings.language === "vi"
                  ? "Bật/tắt video nền"
                  : "Toggle background video"
              }
              aria-label="Toggle background video"
            >
              {bgVideoEnabled ? <Video size={18} /> : <VideoOff size={18} />}
            </button>
          </div>

          {/* Vertically scrollable Riot Client viewport (Hero negative space -> 3 peeking cards -> #0F1115 patch notes) */}
          <div className="riot-scroll-viewport" ref={scrollContainerRef}>
            <div className="riot-hero-stage">
              <HeroSection
                language={settings.language}
                serverStatus={serverStatus}
                updateProgress={updateProgress}
                isLaunching={isLaunching}
                isGameRunning={isGameRunning}
                hasUpdateAvailable={Boolean(
                  pendingAppUpdate || pendingClientUpdate
                )}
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
                maintenanceBanner={maintenanceBanner}
                onPlay={() => void handlePlay()}
                onStopGame={() => void handleStopGame()}
                onUpdateNow={() => void handleApplyManualUpdate()}
                onRetryServer={() => void handleRetryServer()}
              />
            </div>

            <FeedStack
              language={settings.language}
              items={effectiveFeedItems}
              activeId={activeFeedItem.id}
              onSelect={(id) => {
                setActiveFeedId(id);
              }}
              onViewMore={() => setActiveTab("updates")}
            />
          </div>

      {activeTab === "updates" && (
        <UpdatesOverlay
          language={settings.language}
          items={effectiveFeedItems}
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
          theme={theme}
          onToggleTheme={handleToggleTheme}
          authUser={authUser}
          isClearingCache={isClearingCache}
          isVerifyingFiles={isVerifyingFiles}
          onChangePassword={handleChangePassword}
          onLogout={() => void handleLogout()}
          onSave={(next) => void handleSaveSettings(next)}
          onLivePreviewAudio={(vol, muted) => applyBgmState(vol, muted)}
          onLivePreviewWindowMode={(mode: WindowDisplayMode) =>
            void applyWindowDisplayMode(mode)
          }
          onClearCache={() => void handleClearCache()}
          onVerifyAndRepair={() => void handleVerifyAndRepair()}
          onClose={() => {
            applyBgmState(settings.bgmVolume ?? 35, Boolean(settings.bgmMuted));
            void applyWindowDisplayMode(settings.windowMode ?? "fullscreen");
            setActiveTab("home");
          }}
          onToast={showToast}
        />
      )}

          {stuckClientMsg && (
            <div
              className="toast-banner"
              style={{
                display: "flex",
                alignItems: "center",
                gap: "12px",
                flexWrap: "wrap",
                maxWidth: "760px",
              }}
            >
              <span>{stuckClientMsg}</span>
              <button
                type="button"
                onClick={() => void handleKillAndRelaunch()}
                style={{
                  background: "linear-gradient(135deg, #ff7a18, #ffb347)",
                  color: "#0b0e16",
                  border: "none",
                  borderRadius: "9999px",
                  padding: "6px 14px",
                  fontWeight: 700,
                  cursor: "pointer",
                }}
              >
                Đóng tiến trình treo &amp; Chạy lại
              </button>
              <button
                type="button"
                onClick={() => setStuckClientMsg(null)}
                style={{
                  background: "rgba(255,255,255,0.1)",
                  color: "#f8fafc",
                  border: "1px solid rgba(255,255,255,0.2)",
                  borderRadius: "9999px",
                  padding: "6px 12px",
                  cursor: "pointer",
                }}
              >
                Đóng
              </button>
            </div>
          )}
          {toast && <div className="toast-banner">{toast}</div>}
        </main>
      )}

      {bootOverlayVisible && (
        <BootSequence
          realProgress={effectiveBootProgress}
          bootTasksDone={bootTasksDone}
          skipIntro={Boolean(settings.skipIntro)}
          onFinished={() => setBootOverlayVisible(false)}
        />
      )}
    </>
  );
}

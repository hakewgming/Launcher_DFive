import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import {
  ArrowLeft,
  CheckCircle2,
  Download,
  ExternalLink,
  Eye,
  EyeOff,
  FileArchive,
  FileCode2,
  Folder,
  FolderInput,
  FolderOpen,
  Globe,
  Loader2,
  Minus,
  Play,
  RefreshCw,
  Rocket,
  Save,
  Send,
  Server,
  ShieldCheck,
  Square,
  Terminal,
  X,
} from "lucide-react";
import { LAUNCHER_CONFIG } from "@/config/launcher.config";
import { SelfUpdateBanner } from "@/components/SelfUpdateBanner";
import { RecipeDeployerWizard } from "@/admin/RecipeDeployerWizard";
import { getTranslations } from "@/i18n/translations";
import {
  clearFxServerLogs,
  executeResourceAction,
  getFxServerStatus,
  getLivePlayers,
  getSystemMetrics,
  importFxServerZip,
  importLocalResources,
  installFxServerRuntime,
  isTauriRuntime,
  listServerFiles,
  listenFxServerLogs,
  openExternalUrl,
  pickFolderDialog,
  pickZipFileDialog,
  readServerCfg,
  sendFxServerCommand,
  setHitchFilter,
  startFxServer,
  stopFxServer,
  windowClose,
  windowMinimize,
  windowStartDragging,
  writeServerCfg,
  type ServerFileEntry,
} from "@/services/tauriBridge";
import type {
  AdminConfig,
  FxInstallProgress,
  FxServerStatusInfo,
  RecipeDeployResult,
} from "@/types/launcher";

const CARET_COLORS: Record<string, string> = {
  "0": "#cbd5e1",
  "1": "#f87171",
  "2": "#4ade80",
  "3": "#fbbf24",
  "4": "#60a5fa",
  "5": "#38bdf8",
  "6": "#c084fc",
  "7": "#f8fafc",
  "8": "#ef4444",
  "9": "#f472b6",
};

function renderColoredLogLine(line: string, key: number) {
  if (/\^[0-9]/.test(line)) {
    const parts = line.split(/(\^[0-9])/);
    let currentColor: string | undefined;
    const nodes: ReactNode[] = [];
    parts.forEach((p, idx) => {
      if (/^\^[0-9]$/.test(p)) {
        currentColor = CARET_COLORS[p[1]];
      } else if (p) {
        nodes.push(
          <span key={idx} style={currentColor ? { color: currentColor } : undefined}>
            {p}
          </span>
        );
      }
    });
    return (
      <div key={key} style={{ whiteSpace: "pre-wrap", wordBreak: "break-word" }}>
        {nodes}
      </div>
    );
  }

  const low = line.toLowerCase();
  let color = "#cbd5e1";
  let fontWeight: number | undefined;
  if (line.startsWith("> ")) {
    color = "#38bdf8";
    fontWeight = 700;
  } else if (
    low.includes("started resource") ||
    line.includes("▶") ||
    low.includes("đã start") ||
    low.includes("successfully") ||
    low.includes("database connected")
  ) {
    color = "#4ade80";
  } else if (
    low.includes("stopped resource") ||
    line.includes("⏹") ||
    low.includes("đã stop") ||
    low.includes("script error") ||
    low.includes("[err]") ||
    low.includes("error") ||
    low.includes("failed") ||
    low.includes("couldn't start")
  ) {
    color = "#f87171";
  } else if (
    low.includes("warn") ||
    line.includes("🔄") ||
    line.includes("♻") ||
    low.includes("restarting") ||
    low.includes("refresh")
  ) {
    color = "#fbbf24";
  } else if (
    line.startsWith("[DFive Admin]") ||
    line.includes("[citizen-server-impl]")
  ) {
    color = "#38bdf8";
  } else if (line.includes("[script:") || line.includes("[c-scripting-core]")) {
    color = "#c084fc";
  }

  return (
    <div
      key={key}
      style={{ color, fontWeight, whiteSpace: "pre-wrap", wordBreak: "break-word" }}
    >
      {line}
    </div>
  );
}

const DEFAULT_ARTIFACT_7Z =
  "https://cfx-downloads.akamaized.net/prod/01a23105-9ad4-74c6-a1bf-97e6515e5948/server.7z";

const DEFAULT_ADMIN_CONFIG: AdminConfig = {
  fxServerPath: "C:\\Users\\Administrator\\AppData\\Local\\DFive\\DFive.server",
  activeBasePath: "",
  onesync: "on",
  serverName: LAUNCHER_CONFIG.mainServer.name,
  serverHost: LAUNCHER_CONFIG.mainServer.host,
  serverPort: LAUNCHER_CONFIG.mainServer.port,
  webPort: 40120,
  fxserverArtifactUrl: DEFAULT_ARTIFACT_7Z,
  authApiUrl: "",
  updaterMode: "github",
  updaterUrl: "",
  gitSourceRepo: "",
  githubToken: "",
  serverLicenseKey: "",
  mysqlConnectionString: "mysql://root@localhost/dfive?charset=utf8mb4",
  language: "vi",
  setupCompleted: false,
  adminUsername: "admin",
  adminPasswordHash: "",
};

async function loadAdminConfig(): Promise<AdminConfig> {
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<AdminConfig>("load_admin_config");
  }
  return DEFAULT_ADMIN_CONFIG;
}

async function saveAdminConfig(config: AdminConfig): Promise<void> {
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("save_admin_config", { config });
  }
}

export default function AdminApp() {
  const [tab, setTab] = useState<"fxserver" | "deployer" | "files" | "security">(
    "fxserver"
  );
  const [config, setConfig] = useState<AdminConfig>(DEFAULT_ADMIN_CONFIG);
  const [status, setStatus] = useState<FxServerStatusInfo>({
    serverDir: DEFAULT_ADMIN_CONFIG.fxServerPath,
    runtimeInstalled: false,
    configExists: false,
    running: false,
    installedResources: [],
    detectedFramework: null,
  });
  const [metrics, setMetrics] = useState({
    cpuPercent: 0,
    ramUsedMb: 0,
    ramTotalMb: 0,
    uptimeSecs: 0,
  });
  const [playersCount, setPlayersCount] = useState(0);
  const [busy, setBusy] = useState(false);
  const [progress, setProgress] = useState<FxInstallProgress | null>(null);
  const [logs, setLogs] = useState<string[]>([]);
  const [consoleInput, setConsoleInput] = useState("");
  const [fxSubTab, setFxSubTab] = useState<"console" | "scripts">("console");
  const [scriptSearch, setScriptSearch] = useState("");
  const [scriptBusy, setScriptBusy] = useState<string | null>(null);
  const [updateCheckSignal, setUpdateCheckSignal] = useState(0);
  const [hideHitch, setHideHitch] = useState(true);
  const [showSecrets, setShowSecrets] = useState(false);
  const [toast, setToast] = useState<string | null>(null);

  // File & server.cfg Dashboard state
  const [currentRelPath, setCurrentRelPath] = useState("");
  const [fileEntries, setFileEntries] = useState<ServerFileEntry[]>([]);
  const [cfgContent, setCfgContent] = useState("");
  const consoleEndRef = useRef<HTMLDivElement | null>(null);

  const t = getTranslations(config.language);
  const webDashboardUrl = `http://localhost:${config.webPort || 40120}`;
  const effectiveDataDir = config.activeBasePath.trim() || config.fxServerPath;

  const showToast = useCallback((message: string) => {
    setToast(message);
    window.setTimeout(() => {
      setToast((prev) => (prev === message ? null : prev));
    }, 4500);
  }, []);

  const refreshStatus = useCallback(
    async (runtimeDir: string, baseDir: string, port = 30120) => {
      const [info, sys, players] = await Promise.all([
        getFxServerStatus(runtimeDir, baseDir),
        getSystemMetrics(),
        getLivePlayers(port),
      ]);
      setStatus(info);
      setMetrics(sys);
      setPlayersCount(players.length);
    },
    []
  );

  const refreshFilesAndCfg = useCallback(async (dir: string, rel: string) => {
    const [entries, cfg] = await Promise.all([
      listServerFiles(dir, rel),
      readServerCfg(dir),
    ]);
    setFileEntries(entries);
    setCfgContent(cfg);
  }, []);

  useEffect(() => {
    void (async () => {
      const loaded = await loadAdminConfig();
      setConfig(loaded);
      const dataDir = loaded.activeBasePath.trim() || loaded.fxServerPath;
      await refreshStatus(loaded.fxServerPath, dataDir, loaded.serverPort);
      await refreshFilesAndCfg(dataDir, "");
    })();
  }, [refreshStatus, refreshFilesAndCfg]);

  useEffect(() => {
    const timer = window.setInterval(() => {
      void refreshStatus(
        config.fxServerPath,
        effectiveDataDir,
        config.serverPort
      );
    }, 4000);
    return () => window.clearInterval(timer);
  }, [config.fxServerPath, effectiveDataDir, config.serverPort, refreshStatus]);

  useEffect(() => {
    let unlistenLogs: (() => void) | undefined;

    void listenFxServerLogs((line) => {
      setLogs((prev) => [...prev.slice(-200), line]);
    }).then((fn) => {
      unlistenLogs = fn;
    });

    return () => {
      if (unlistenLogs) unlistenLogs();
    };
  }, []);

  useEffect(() => {
    consoleEndRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [logs]);

  const handleSaveConfig = async (next: AdminConfig) => {
    setConfig(next);
    await saveAdminConfig(next);
    showToast(
      next.language === "vi"
        ? "Đã lưu cấu hình DFive FXServer."
        : "Saved DFive FXServer configuration."
    );
  };

  const handleInstallRuntime = async () => {
    setBusy(true);
    try {
      const msg = await installFxServerRuntime(
        config.fxServerPath,
        setProgress,
        config.fxserverArtifactUrl
      );
      showToast(msg);
      await refreshStatus(
        config.fxServerPath,
        effectiveDataDir,
        config.serverPort
      );
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
      setProgress(null);
    }
  };

  const handleImportServerZip = async () => {
    const archivePath = await pickZipFileDialog(
      "Chọn file server.7z hoặc server.zip chứa FXServer.exe"
    );
    if (!archivePath) return;
    setBusy(true);
    try {
      const msg = await importFxServerZip(
        archivePath,
        config.fxServerPath,
        setProgress
      );
      showToast(msg);
      await refreshStatus(
        config.fxServerPath,
        effectiveDataDir,
        config.serverPort
      );
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
      setProgress(null);
    }
  };

  const handleRecipeDeployed = async (res: RecipeDeployResult) => {
    const reloaded = await loadAdminConfig();
    setConfig(reloaded);
    setCurrentRelPath("");
    await refreshStatus(reloaded.fxServerPath, res.basePath, reloaded.serverPort);
    await refreshFilesAndCfg(res.basePath, "");
    setTab("fxserver");
  };

  const handleImportLocal = async () => {
    const picked = await pickFolderDialog(t.serverManager.importLocalBtn);
    if (!picked) return;
    setBusy(true);
    try {
      const msg = await importLocalResources(picked, effectiveDataDir);
      showToast(msg);
      await refreshStatus(
        config.fxServerPath,
        effectiveDataDir,
        config.serverPort
      );
      await refreshFilesAndCfg(effectiveDataDir, currentRelPath);
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleBrowseFxPath = async () => {
    const picked = await pickFolderDialog(t.settings.fxServerPathLabel);
    if (picked) {
      const next = { ...config, fxServerPath: picked };
      setConfig(next);
      await saveAdminConfig(next);
      await refreshStatus(picked, next.activeBasePath || picked, next.serverPort);
    }
  };

  const handleBrowseBasePath = async () => {
    const picked = await pickFolderDialog("Chọn thư mục Server Data (*.base)");
    if (picked) {
      const next = { ...config, activeBasePath: picked };
      setConfig(next);
      await saveAdminConfig(next);
      setCurrentRelPath("");
      await refreshStatus(next.fxServerPath, picked, next.serverPort);
      await refreshFilesAndCfg(picked, "");
    }
  };

  const handleToggleServer = async () => {
    try {
      if (status.running) {
        showToast(await stopFxServer());
      } else {
        showToast(
          await startFxServer(
            config.fxServerPath,
            effectiveDataDir,
            config.onesync,
            config.serverPort
          )
        );
      }
      await refreshStatus(
        config.fxServerPath,
        effectiveDataDir,
        config.serverPort
      );
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    }
  };

  const handleSendCmd = async () => {
    if (!consoleInput.trim()) return;
    const cmd = consoleInput.trim();
    try {
      await sendFxServerCommand(cmd);
      setConsoleInput("");
      await refreshStatus(
        config.fxServerPath,
        effectiveDataDir,
        config.serverPort
      );
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    }
  };

  const handleResourceAction = async (
    action: "start" | "stop" | "restart" | "refresh",
    resourceName: string
  ) => {
    const busyKey = `${action}:${resourceName}`;
    setScriptBusy(busyKey);
    try {
      const msg = await executeResourceAction(action, resourceName);
      showToast(msg || `Đã thực thi ${action} ${resourceName}`);
      await refreshStatus(
        config.fxServerPath,
        effectiveDataDir,
        config.serverPort
      );
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    } finally {
      setScriptBusy(null);
    }
  };

  const handleSaveCfg = async () => {
    try {
      const msg = await writeServerCfg(effectiveDataDir, cfgContent);
      showToast(msg);
      await refreshStatus(
        config.fxServerPath,
        effectiveDataDir,
        config.serverPort
      );
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    }
  };

  const handleOpenFolderEntry = async (rel: string) => {
    setCurrentRelPath(rel);
    const entries = await listServerFiles(effectiveDataDir, rel);
    setFileEntries(entries);
  };

  const handleNavigateUp = async () => {
    const parts = currentRelPath.split("/").filter(Boolean);
    parts.pop();
    await handleOpenFolderEntry(parts.join("/"));
  };

  return (
    <main className="launcher-shell admin-shell">
      <div className="hero-backdrop" aria-hidden="true">
        <img
          src="/artworks/hero-update.jpg"
          alt=""
          className="hero-backdrop-img active"
        />
      </div>
      <div className="hero-vignette" aria-hidden="true" />

      <SelfUpdateBanner
        repo="hakewgming/Launcher_DFive"
        releaseTag="v1.0.0-fxserver-admin"
        githubToken={config.githubToken}
        autoApply={false}
        checkSignal={updateCheckSignal}
        onOpenSecurity={() => setTab("security")}
        onToast={showToast}
      />

      {/* Top Frameless Header & Drag Region */}
      <header
        className="admin-header"
        onMouseDown={() => void windowStartDragging()}
      >
        <div className="admin-brand-wrap">
          <img
            src="/brand/dfive-icon.png"
            alt="DFive"
            className="login-brand-icon"
          />
          <div>
            <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
              <strong style={{ fontSize: 16 }}>DFive Admin & FXServer</strong>
              <span className="feed-badge update">RECIPE DEPLOYER</span>
            </div>
            <div style={{ fontSize: 12, color: "var(--text-muted)" }}>
              Dual Fate Roleplay • DFive Admin Web ({webDashboardUrl})
            </div>
          </div>
        </div>

        <div
          className="top-pill-group glass-pill"
          onMouseDown={(e) => e.stopPropagation()}
        >
          <div className="segmented-control">
            <button
              type="button"
              className={`segmented-btn ${tab === "fxserver" ? "active" : ""}`}
              onClick={() => setTab("fxserver")}
            >
              <span style={{ display: "inline-flex", alignItems: "center", gap: 5 }}>
                <Server size={14} /> FXServer
              </span>
            </button>
            <button
              type="button"
              className={`segmented-btn ${tab === "deployer" ? "active" : ""}`}
              onClick={() => setTab("deployer")}
            >
              <span style={{ display: "inline-flex", alignItems: "center", gap: 5 }}>
                <Rocket size={14} /> Cài Recipe (5 bước)
              </span>
            </button>
            <button
              type="button"
              className={`segmented-btn ${tab === "files" ? "active" : ""}`}
              onClick={() => {
                setTab("files");
                void refreshFilesAndCfg(effectiveDataDir, currentRelPath);
              }}
            >
              <span style={{ display: "inline-flex", alignItems: "center", gap: 5 }}>
                <FileCode2 size={14} /> File & .cfg
              </span>
            </button>
            <button
              type="button"
              className={`segmented-btn ${tab === "security" ? "active" : ""}`}
              onClick={() => setTab("security")}
            >
              <span style={{ display: "inline-flex", alignItems: "center", gap: 5 }}>
                <ShieldCheck size={14} /> Bảo mật
              </span>
            </button>
          </div>

          <button
            type="button"
            className="icon-circle-btn"
            title="Kiểm tra bản cập nhật mới nhất từ Git"
            onClick={() => setUpdateCheckSignal((n) => n + 1)}
            aria-label="Check update"
          >
            <RefreshCw size={14} />
          </button>

          <button
            type="button"
            className="lang-btn"
            onClick={() =>
              void handleSaveConfig({
                ...config,
                language: config.language === "vi" ? "en" : "vi",
              })
            }
          >
            {config.language.toUpperCase()}
          </button>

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
      </header>

      {/* Main Glass Container */}
      <section className="admin-body">
        <div className="glass-panel" style={{ maxWidth: "100%", maxHeight: "100%" }}>
          {tab === "fxserver" && (
            <>
              <div className="panel-header">
                <div>
                  <h2 className="panel-title">Bảng điều khiển FXServer độc lập</h2>
                  <p className="panel-subtitle">
                    Thư mục đang chạy: <code>{effectiveDataDir}</code> • OneSync:{" "}
                    <strong>{(config.onesync || "on").toUpperCase()}</strong>
                  </p>
                </div>
                <div style={{ display: "flex", gap: 8, alignItems: "center", flexWrap: "wrap" }}>
                  <button
                    type="button"
                    className="glass-btn"
                    onClick={() => void handleImportServerZip()}
                    disabled={busy}
                  >
                    <FileArchive size={14} />
                    <span>Nhập .7z / .zip</span>
                  </button>
                  <button
                    type="button"
                    className="glass-btn"
                    onClick={() => void handleInstallRuntime()}
                    disabled={busy}
                  >
                    {busy ? (
                      <Loader2 size={14} className="spin" />
                    ) : (
                      <Download size={14} />
                    )}
                    <span>Tải FXServer (server.7z)</span>
                  </button>
                  <button
                    type="button"
                    className="glass-btn"
                    onClick={() => setTab("deployer")}
                  >
                    <Rocket size={14} />
                    <span>Cài Recipe mới</span>
                  </button>
                  <button
                    type="button"
                    className={`glass-btn ${status.running ? "" : "primary"}`}
                    onClick={() => void handleToggleServer()}
                    disabled={busy || !status.runtimeInstalled}
                  >
                    {status.running ? <Square size={14} /> : <Play size={14} />}
                    <span>
                      {status.running
                        ? t.serverManager.stopServer
                        : t.serverManager.startServer}
                    </span>
                  </button>
                </div>
              </div>

              <div className="panel-body">
                <div className="txadmin-banner">
                  <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                    <Globe size={18} color="#86efac" />
                    <div>
                      <div style={{ fontWeight: 700, fontSize: 13 }}>
                        DFive Admin Web Dashboard đang hoạt động tại {webDashboardUrl}
                      </div>
                      <div style={{ fontSize: 12, color: "var(--text-secondary)" }}>
                        CPU: {metrics.cpuPercent.toFixed(1)}% • RAM: {metrics.ramUsedMb}/{metrics.ramTotalMb} MB • Online: {playersCount} người chơi
                      </div>
                    </div>
                  </div>
                  <button
                    type="button"
                    className="glass-btn primary"
                    onClick={() => void openExternalUrl(webDashboardUrl)}
                  >
                    <ExternalLink size={14} />
                    <span>Mở Web Dashboard ({config.webPort || 40120})</span>
                  </button>
                </div>

                <div className="fx-status-strip">
                  <div className="fx-status-item">
                    <Server size={15} />
                    <span>
                      {status.runtimeInstalled
                        ? t.serverManager.runtimeReady
                        : t.serverManager.runtimeMissing}
                    </span>
                    {status.runtimeInstalled && (
                      <CheckCircle2 size={14} color="#86efac" />
                    )}
                  </div>
                  <div className="fx-status-item">
                    <span>{t.serverManager.detectedFramework}:</span>
                    <strong style={{ color: "#ffb347" }}>
                      {status.detectedFramework ?? t.serverManager.none}
                    </strong>
                  </div>
                  <div className="fx-status-item">
                    <span
                      className="pulse-dot"
                      style={{
                        background: status.running ? "#22c55e" : "#ef4444",
                        boxShadow: "none",
                        animation: "none",
                      }}
                    />
                    <span>
                      {status.running
                        ? t.serverManager.running
                        : t.serverManager.stopped}
                    </span>
                    <span style={{ color: "var(--text-muted)" }}>
                      • {t.serverManager.resourcesCount(status.installedResources.length)}
                    </span>
                  </div>
                  <button
                    type="button"
                    className="glass-btn"
                    style={{ height: 32, padding: "0 12px", fontSize: 12 }}
                    disabled={busy}
                    onClick={() => void handleImportLocal()}
                  >
                    <FolderInput size={13} />
                    <span>Thêm script từ máy</span>
                  </button>
                </div>

                {progress && (
                  <div className="fx-progress-bar-wrap">
                    <div className="fx-progress-meta">
                      <span>{progress.message}</span>
                      <span>{Math.round(progress.progress)}%</span>
                    </div>
                    <div className="fx-progress-track">
                      <div
                        className="fx-progress-fill"
                        style={{ width: `${Math.round(progress.progress)}%` }}
                      />
                    </div>
                  </div>
                )}

                <div className="field-group" style={{ flex: 1 }}>
                  <div
                    className="field-label-row"
                    style={{ justifyContent: "space-between", flexWrap: "wrap", gap: 8 }}
                  >
                    <div style={{ display: "inline-flex", gap: 6 }}>
                      <button
                        type="button"
                        className={`glass-btn ${fxSubTab === "console" ? "primary" : ""}`}
                        style={{ height: 30, padding: "0 12px", fontSize: 12 }}
                        onClick={() => setFxSubTab("console")}
                      >
                        <Terminal size={13} />
                        <span>{t.serverManager.consoleTitle}</span>
                      </button>
                      <button
                        type="button"
                        className={`glass-btn ${fxSubTab === "scripts" ? "primary" : ""}`}
                        style={{ height: 30, padding: "0 12px", fontSize: 12 }}
                        onClick={() => {
                          setFxSubTab("scripts");
                          void refreshStatus(
                            config.fxServerPath,
                            effectiveDataDir,
                            config.serverPort
                          );
                        }}
                      >
                        <Server size={13} />
                        <span>
                          Scripts ({(status.resources ?? status.installedResources).length})
                        </span>
                      </button>
                    </div>

                    {fxSubTab === "console" && (
                      <div style={{ display: "inline-flex", gap: 8, alignItems: "center" }}>
                        <label
                          style={{
                            display: "inline-flex",
                            alignItems: "center",
                            gap: 5,
                            fontSize: 12,
                            color: "var(--text-secondary)",
                            cursor: "pointer",
                          }}
                        >
                          <input
                            type="checkbox"
                            checked={hideHitch}
                            onChange={(e) => {
                              const next = e.target.checked;
                              setHideHitch(next);
                              void setHitchFilter(next);
                            }}
                          />
                          <span>Ẩn spam Hitch</span>
                        </label>
                        <button
                          type="button"
                          className="glass-btn"
                          style={{ height: 28, padding: "0 10px", fontSize: 12 }}
                          onClick={() => {
                            setLogs([]);
                            void clearFxServerLogs();
                          }}
                        >
                          <span>Xóa log</span>
                        </button>
                      </div>
                    )}

                    {fxSubTab === "scripts" && (
                      <div style={{ display: "inline-flex", gap: 6, alignItems: "center" }}>
                        <input
                          type="text"
                          className="glass-input"
                          style={{ height: 30, width: 190, fontSize: 12, padding: "0 10px" }}
                          value={scriptSearch}
                          onChange={(e) => setScriptSearch(e.target.value)}
                          placeholder="Tìm tên script..."
                        />
                        <button
                          type="button"
                          className="glass-btn"
                          style={{ height: 30, padding: "0 10px", fontSize: 12 }}
                          disabled={!status.running || scriptBusy !== null}
                          onClick={() => void handleResourceAction("refresh", "")}
                        >
                          <RefreshCw size={12} />
                          <span>Refresh</span>
                        </button>
                      </div>
                    )}
                  </div>

                  {fxSubTab === "console" ? (
                    <>
                      <div className="fx-console-box" style={{ height: 260 }}>
                        {logs.length === 0 ? (
                          <span style={{ color: "var(--text-muted)" }}>
                            [DFive Admin] Chưa có log — hãy vào tab &quot;Cài Recipe (5 bước)&quot; để cài đặt QBCore / Qbox / ESX đầy đủ script rồi bấm &quot;Chạy FXServer&quot;.
                          </span>
                        ) : (
                          logs.map((line, i) => renderColoredLogLine(line, i))
                        )}
                        <div ref={consoleEndRef} />
                      </div>
                      <div className="field-row">
                        <input
                          type="text"
                          className="glass-input"
                          value={consoleInput}
                          onChange={(e) => setConsoleInput(e.target.value)}
                          onKeyDown={(e) => {
                            if (e.key === "Enter") void handleSendCmd();
                          }}
                          placeholder={t.serverManager.consolePlaceholder}
                          disabled={!status.running}
                        />
                        <button
                          type="button"
                          className="glass-btn"
                          onClick={() => void handleSendCmd()}
                          disabled={!status.running || !consoleInput.trim()}
                        >
                          <Send size={14} />
                          <span>{t.serverManager.sendCmd}</span>
                        </button>
                      </div>
                    </>
                  ) : (
                    <div
                      className="fx-console-box"
                      style={{ height: 304, padding: 8, overflowY: "auto" }}
                    >
                      {(() => {
                        const list =
                          status.resources && status.resources.length > 0
                            ? status.resources
                            : status.installedResources.map((name) => ({
                                name,
                                state: "stopped",
                              }));
                        const q = scriptSearch.trim().toLowerCase();
                        const filtered = q
                          ? list.filter((r) => r.name.toLowerCase().includes(q))
                          : list;
                        if (filtered.length === 0) {
                          return (
                            <div style={{ padding: 12, color: "var(--text-muted)" }}>
                              Chưa tìm thấy script nào trong thư mục resources/.
                            </div>
                          );
                        }
                        return filtered.map((item) => {
                          const isStarted =
                            item.state === "started" || item.state === "starting";
                          return (
                            <div
                              key={item.name}
                              style={{
                                display: "flex",
                                justifyContent: "space-between",
                                alignItems: "center",
                                padding: "7px 10px",
                                borderBottom: "1px solid rgba(255,255,255,0.06)",
                                gap: 10,
                              }}
                            >
                              <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                                <span
                                  style={{
                                    padding: "2px 8px",
                                    borderRadius: 999,
                                    fontSize: 10,
                                    fontWeight: 700,
                                    textTransform: "uppercase",
                                    background: isStarted
                                      ? "rgba(34,197,94,0.18)"
                                      : "rgba(239,68,68,0.18)",
                                    color: isStarted ? "#86efac" : "#fca5a5",
                                  }}
                                >
                                  {item.state}
                                </span>
                                <span style={{ fontSize: 13, fontWeight: 600 }}>
                                  {item.name}
                                </span>
                              </div>
                              <div style={{ display: "flex", gap: 6 }}>
                                {isStarted ? (
                                  <>
                                    <button
                                      type="button"
                                      className="glass-btn"
                                      style={{
                                        height: 26,
                                        padding: "0 10px",
                                        fontSize: 11,
                                        color: "#fde68a",
                                      }}
                                      disabled={!status.running || scriptBusy !== null}
                                      onClick={() =>
                                        void handleResourceAction("restart", item.name)
                                      }
                                    >
                                      Restart
                                    </button>
                                    <button
                                      type="button"
                                      className="glass-btn"
                                      style={{
                                        height: 26,
                                        padding: "0 10px",
                                        fontSize: 11,
                                        color: "#fca5a5",
                                        borderColor: "rgba(239,68,68,0.4)",
                                      }}
                                      disabled={!status.running || scriptBusy !== null}
                                      onClick={() =>
                                        void handleResourceAction("stop", item.name)
                                      }
                                    >
                                      Stop
                                    </button>
                                  </>
                                ) : (
                                  <button
                                    type="button"
                                    className="glass-btn"
                                    style={{
                                      height: 26,
                                      padding: "0 10px",
                                      fontSize: 11,
                                      color: "#86efac",
                                      borderColor: "rgba(34,197,94,0.4)",
                                    }}
                                    disabled={!status.running || scriptBusy !== null}
                                    onClick={() =>
                                      void handleResourceAction("start", item.name)
                                    }
                                  >
                                    Start
                                  </button>
                                )}
                              </div>
                            </div>
                          );
                        });
                      })()}
                    </div>
                  )}
                </div>
              </div>
            </>
          )}

          {tab === "deployer" && (
            <>
              <div className="panel-header">
                <div>
                  <h2 className="panel-title">
                    FiveM Recipe Deployer (5 bước chuẩn txAdmin — độc lập hoàn toàn)
                  </h2>
                  <p className="panel-subtitle">
                    Cài đặt đầy đủ toàn bộ script, resource và SQL Database của QBCore (~90 tasks), Qbox (~120 tasks), ESX Legacy, CFX Default hoặc YAML tùy chỉnh.
                  </p>
                </div>
              </div>
              <div className="panel-body">
                <RecipeDeployerWizard
                  config={config}
                  onDeployed={(res) => void handleRecipeDeployed(res)}
                  onToast={showToast}
                />
              </div>
            </>
          )}

          {tab === "files" && (
            <>
              <div className="panel-header">
                <div>
                  <h2 className="panel-title">Dashboard Quản lý File & server.cfg</h2>
                  <p className="panel-subtitle">
                    Đang mở thư mục: <code>{effectiveDataDir}</code>
                  </p>
                </div>
                <div style={{ display: "flex", gap: 8 }}>
                  <button
                    type="button"
                    className="glass-btn"
                    onClick={() =>
                      void refreshFilesAndCfg(effectiveDataDir, currentRelPath)
                    }
                  >
                    <RefreshCw size={14} />
                    <span>Làm mới</span>
                  </button>
                  <button
                    type="button"
                    className="glass-btn primary"
                    onClick={() => void handleSaveCfg()}
                  >
                    <Save size={14} />
                    <span>Lưu server.cfg</span>
                  </button>
                </div>
              </div>

              <div className="panel-body">
                <div className="dashboard-split">
                  <div className="field-group">
                    <div className="field-label-row">
                      <span>Thư mục: /{currentRelPath || ""}</span>
                      {currentRelPath && (
                        <button
                          type="button"
                          className="notif-mark-btn"
                          onClick={() => void handleNavigateUp()}
                        >
                          <span style={{ display: "inline-flex", alignItems: "center", gap: 4 }}>
                            <ArrowLeft size={12} /> Quay lại
                          </span>
                        </button>
                      )}
                    </div>
                    <div className="file-browser-list">
                      {fileEntries.length === 0 ? (
                        <div style={{ padding: 14, color: "var(--text-muted)", fontSize: 12.5 }}>
                          Thư mục trống. Hãy chạy Cài Recipe (5 bước) trước.
                        </div>
                      ) : (
                        fileEntries.map((entry) => (
                          <button
                            key={entry.relPath}
                            type="button"
                            className="file-row-item"
                            onClick={() => {
                              if (entry.isDir) {
                                void handleOpenFolderEntry(entry.relPath);
                              }
                            }}
                          >
                            <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
                              {entry.isDir ? (
                                <Folder size={15} color="#ffb347" />
                              ) : (
                                <FileCode2 size={15} color="#94a3b8" />
                              )}
                              <span>{entry.name}</span>
                            </span>
                            <span style={{ fontSize: 11, color: "var(--text-muted)" }}>
                              {entry.isDir
                                ? "Thư mục"
                                : `${(entry.size / 1024).toFixed(1)} KB`}
                            </span>
                          </button>
                        ))
                      )}
                    </div>
                  </div>

                  <div className="field-group">
                    <div className="field-label-row">
                      <span>Trình sửa server.cfg trực tiếp</span>
                    </div>
                    <textarea
                      className="cfg-editor"
                      value={cfgContent}
                      onChange={(e) => setCfgContent(e.target.value)}
                      placeholder="# File server.cfg sẽ hiển thị tại đây..."
                    />
                  </div>
                </div>
              </div>
            </>
          )}

          {tab === "security" && (
            <>
              <div className="panel-header">
                <div>
                  <h2 className="panel-title">
                    Cấu hình Bảo mật, Thư mục *.base & Git Source (Nội bộ Admin)
                  </h2>
                  <p className="panel-subtitle">
                    Toàn bộ thông tin nhạy cảm chỉ lưu riêng tại app Admin — hoàn toàn ẩn khỏi DFive Launcher công khai.
                  </p>
                </div>
                <button
                  type="button"
                  className="glass-btn"
                  onClick={() => setShowSecrets((v) => !v)}
                >
                  {showSecrets ? <EyeOff size={15} /> : <Eye size={15} />}
                  <span>{showSecrets ? "Ẩn khóa bí mật" : "Hiện khóa bí mật"}</span>
                </button>
              </div>

              <div className="panel-body">
                <div className="settings-grid">
                  <div className="field-group">
                    <div className="field-label-row">
                      <span>{t.settings.serverHostLabel}</span>
                    </div>
                    <input
                      type="text"
                      className="glass-input"
                      value={config.serverHost}
                      onChange={(e) =>
                        setConfig((p) => ({ ...p, serverHost: e.target.value }))
                      }
                    />
                  </div>
                  <div className="field-group">
                    <div className="field-label-row">
                      <span>{t.settings.serverPortLabel}</span>
                    </div>
                    <input
                      type="number"
                      className="glass-input"
                      value={config.serverPort}
                      onChange={(e) =>
                        setConfig((p) => ({
                          ...p,
                          serverPort: Number(e.target.value) || 30120,
                        }))
                      }
                    />
                  </div>
                </div>

                <div className="settings-grid">
                  <div className="field-group">
                    <div className="field-label-row">
                      <span>Thư mục FXServer Runtime (chứa bin/FXServer.exe)</span>
                    </div>
                    <div className="field-row">
                      <input
                        type="text"
                        className="glass-input"
                        value={config.fxServerPath}
                        onChange={(e) =>
                          setConfig((p) => ({ ...p, fxServerPath: e.target.value }))
                        }
                      />
                      <button
                        type="button"
                        className="glass-btn"
                        onClick={() => void handleBrowseFxPath()}
                      >
                        <FolderOpen size={14} />
                      </button>
                    </div>
                  </div>
                  <div className="field-group">
                    <div className="field-label-row">
                      <span>Thư mục Server Data đang chạy (*.base)</span>
                    </div>
                    <div className="field-row">
                      <input
                        type="text"
                        className="glass-input"
                        value={config.activeBasePath}
                        placeholder="Tự động điền sau khi chạy Recipe Deployer"
                        onChange={(e) =>
                          setConfig((p) => ({ ...p, activeBasePath: e.target.value }))
                        }
                      />
                      <button
                        type="button"
                        className="glass-btn"
                        onClick={() => void handleBrowseBasePath()}
                      >
                        <FolderOpen size={14} />
                      </button>
                    </div>
                  </div>
                </div>

                <div className="settings-grid">
                  <div className="field-group">
                    <div className="field-label-row">
                      <span>Cfx License Key (tùy chọn — để trống khi dùng DFive-Cfx độc lập)</span>
                    </div>
                    <input
                      type={showSecrets ? "text" : "password"}
                      className="glass-input"
                      value={config.serverLicenseKey}
                      placeholder={t.serverManager.licensePlaceholder}
                      onChange={(e) =>
                        setConfig((p) => ({
                          ...p,
                          serverLicenseKey: e.target.value,
                        }))
                      }
                    />
                  </div>
                  <div className="field-group">
                    <div className="field-label-row">
                      <span>GitHub Token (tự cập nhật app từ Private Repo & tránh 403 Recipe)</span>
                    </div>
                    <input
                      type={showSecrets ? "text" : "password"}
                      className="glass-input"
                      value={config.githubToken}
                      placeholder="ghp_..."
                      onChange={(e) =>
                        setConfig((p) => ({
                          ...p,
                          githubToken: e.target.value,
                        }))
                      }
                    />
                  </div>
                </div>

                <div className="settings-grid">
                  <div className="field-group">
                    <div className="field-label-row">
                      <span>MySQL Connection String (oxmysql)</span>
                    </div>
                    <input
                      type={showSecrets ? "text" : "password"}
                      className="glass-input"
                      value={config.mysqlConnectionString}
                      onChange={(e) =>
                        setConfig((p) => ({
                          ...p,
                          mysqlConnectionString: e.target.value,
                        }))
                      }
                    />
                  </div>
                  <div className="field-group">
                    <div className="field-label-row">
                      <span>Chế độ OneSync (+set onesync)</span>
                    </div>
                    <div className="segmented-control">
                      {["on", "legacy", "off"].map((m) => (
                        <button
                          key={m}
                          type="button"
                          className={`segmented-btn ${config.onesync === m ? "active" : ""}`}
                          onClick={() => setConfig((p) => ({ ...p, onesync: m }))}
                        >
                          {m.toUpperCase()}
                        </button>
                      ))}
                    </div>
                  </div>
                </div>

                <div className="field-group">
                  <div className="field-label-row">
                    <span>FXServer Artifact URL (server.7z / server.zip)</span>
                  </div>
                  <input
                    type="text"
                    className="glass-input"
                    value={config.fxserverArtifactUrl}
                    onChange={(e) =>
                      setConfig((p) => ({
                        ...p,
                        fxserverArtifactUrl: e.target.value,
                      }))
                    }
                  />
                </div>

                <div className="field-group">
                  <div className="field-label-row">
                    <span>Git Source Repository (riêng tư của bạn)</span>
                  </div>
                  <input
                    type={showSecrets ? "text" : "password"}
                    className="glass-input"
                    value={config.gitSourceRepo}
                    placeholder="https://github.com/your-org/private-server-source"
                    onChange={(e) =>
                      setConfig((p) => ({ ...p, gitSourceRepo: e.target.value }))
                    }
                  />
                </div>
              </div>

              <div className="panel-footer">
                <span style={{ fontSize: 12, color: "var(--text-muted)" }}>
                  Lưu riêng tại %APPDATA%\DFiveFXServerAdmin\admin-config.json
                </span>
                <button
                  type="button"
                  className="glass-btn primary"
                  onClick={() => void handleSaveConfig(config)}
                >
                  <Save size={15} />
                  <span>{t.settings.saveBtn}</span>
                </button>
              </div>
            </>
          )}
        </div>
      </section>

      {toast && <div className="toast-banner">{toast}</div>}
    </main>
  );
}

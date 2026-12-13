import { useCallback, useEffect, useRef, useState } from "react";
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
  GitBranch,
  Globe,
  Loader2,
  Minus,
  Play,
  RefreshCw,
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
import { getTranslations } from "@/i18n/translations";
import {
  getFxServerStatus,
  getLivePlayers,
  getSystemMetrics,
  importFxServerZip,
  importLocalResources,
  installFramework,
  installFxServerRuntime,
  isTauriRuntime,
  listServerFiles,
  listenFxServerLogs,
  openExternalUrl,
  pickFolderDialog,
  pickZipFileDialog,
  readServerCfg,
  sendFxServerCommand,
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
} from "@/types/launcher";

const DEFAULT_ARTIFACT_7Z =
  "https://cfx-downloads.akamaized.net/prod/01a23105-9ad4-74c6-a1bf-97e6515e5948/server.7z";

const DEFAULT_ADMIN_CONFIG: AdminConfig = {
  fxServerPath: "C:\\Users\\Administrator\\AppData\\Local\\DFive\\DFive.server",
  serverName: LAUNCHER_CONFIG.mainServer.name,
  serverHost: LAUNCHER_CONFIG.mainServer.host,
  serverPort: LAUNCHER_CONFIG.mainServer.port,
  webPort: 40120,
  fxserverArtifactUrl: DEFAULT_ARTIFACT_7Z,
  authApiUrl: "",
  updaterMode: "github",
  updaterUrl: "",
  gitSourceRepo: "",
  serverLicenseKey: "",
  mysqlConnectionString: "mysql://root@localhost/dfive?charset=utf8mb4",
  language: "vi",
  setupCompleted: false,
  adminUsername: "admin",
  adminPasswordHash: "",
};

const FRAMEWORKS: Array<{
  id: "qbcore" | "qbx" | "esx";
  name: string;
  tag: string;
  descVi: string;
  descEn: string;
}> = [
  {
    id: "qbcore",
    name: "QBCore Framework",
    tag: "Phổ biến nhất",
    descVi: "Cài đặt qb-core + oxmysql + cfx-server-data và tạo sẵn server.cfg.",
    descEn: "Installs qb-core + oxmysql + cfx-server-data with auto server.cfg.",
  },
  {
    id: "qbx",
    name: "QBX (Qbox)",
    tag: "Hiệu năng cao",
    descVi: "Cài đặt qbx_core + ox_lib + oxmysql thế hệ mới siêu tối ưu.",
    descEn: "Installs next-gen qbx_core + ox_lib + oxmysql optimized stack.",
  },
  {
    id: "esx",
    name: "ESX Legacy",
    tag: "Ổn định",
    descVi: "Cài đặt esx_core + oxmysql và cấu hình sẵn cho Roleplay cổ điển.",
    descEn: "Installs esx_core + oxmysql preconfigured for classic Roleplay.",
  },
];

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
  const [tab, setTab] = useState<"fxserver" | "files" | "security">("fxserver");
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
  const [customRepo, setCustomRepo] = useState("");
  const [logs, setLogs] = useState<string[]>([]);
  const [consoleInput, setConsoleInput] = useState("");
  const [showSecrets, setShowSecrets] = useState(false);
  const [toast, setToast] = useState<string | null>(null);

  // File & server.cfg Dashboard state
  const [currentRelPath, setCurrentRelPath] = useState("");
  const [fileEntries, setFileEntries] = useState<ServerFileEntry[]>([]);
  const [cfgContent, setCfgContent] = useState("");
  const consoleEndRef = useRef<HTMLDivElement | null>(null);

  const t = getTranslations(config.language);
  const webDashboardUrl = `http://localhost:${config.webPort || 40120}`;

  const showToast = useCallback((message: string) => {
    setToast(message);
    window.setTimeout(() => {
      setToast((prev) => (prev === message ? null : prev));
    }, 4200);
  }, []);

  const refreshStatus = useCallback(async (dir: string, port = 30120) => {
    const [info, sys, players] = await Promise.all([
      getFxServerStatus(dir),
      getSystemMetrics(),
      getLivePlayers(port),
    ]);
    setStatus(info);
    setMetrics(sys);
    setPlayersCount(players.length);
  }, []);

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
      await refreshStatus(loaded.fxServerPath, loaded.serverPort);
      await refreshFilesAndCfg(loaded.fxServerPath, "");
    })();
  }, [refreshStatus, refreshFilesAndCfg]);

  useEffect(() => {
    const timer = window.setInterval(() => {
      void refreshStatus(config.fxServerPath, config.serverPort);
    }, 4000);
    return () => window.clearInterval(timer);
  }, [config.fxServerPath, config.serverPort, refreshStatus]);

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
        ? "Đã lưu cấu hình bảo mật DFive FXServer."
        : "Saved private DFive FXServer security config."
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
      await refreshStatus(config.fxServerPath, config.serverPort);
      await refreshFilesAndCfg(config.fxServerPath, currentRelPath);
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
      await refreshStatus(config.fxServerPath, config.serverPort);
      await refreshFilesAndCfg(config.fxServerPath, currentRelPath);
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
      setProgress(null);
    }
  };

  const handleOpenDFiveAdminWeb = async () => {
    await openExternalUrl(webDashboardUrl);
  };

  const handleInstallFramework = async (
    framework: "qbcore" | "qbx" | "esx" | "custom"
  ) => {
    setBusy(true);
    try {
      await saveAdminConfig(config);
      const msg = await installFramework({
        serverDir: config.fxServerPath,
        framework,
        customRepoUrl: framework === "custom" ? customRepo : undefined,
        serverName: LAUNCHER_CONFIG.mainServer.name,
        maxPlayers: LAUNCHER_CONFIG.mainServer.maxPlayers,
        licenseKey: config.serverLicenseKey,
        mysqlConnectionString: config.mysqlConnectionString,
        onProgress: setProgress,
      });
      showToast(msg);
      if (framework === "custom") setCustomRepo("");
      await refreshStatus(config.fxServerPath);
      await refreshFilesAndCfg(config.fxServerPath, currentRelPath);
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
      setProgress(null);
    }
  };

  const handleImportLocal = async () => {
    const picked = await pickFolderDialog(t.serverManager.importLocalBtn);
    if (!picked) return;
    setBusy(true);
    try {
      const msg = await importLocalResources(picked, config.fxServerPath);
      showToast(msg);
      await refreshStatus(config.fxServerPath);
      await refreshFilesAndCfg(config.fxServerPath, currentRelPath);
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
      await refreshStatus(picked);
      setCurrentRelPath("");
      await refreshFilesAndCfg(picked, "");
    }
  };

  const handleToggleServer = async () => {
    try {
      if (status.running) {
        showToast(await stopFxServer());
      } else {
        showToast(await startFxServer(config.fxServerPath));
      }
      await refreshStatus(config.fxServerPath, config.serverPort);
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    }
  };

  const handleSendCmd = async () => {
    if (!consoleInput.trim()) return;
    try {
      await sendFxServerCommand(consoleInput);
      setLogs((prev) => [...prev.slice(-200), `> ${consoleInput}`]);
      setConsoleInput("");
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    }
  };

  const handleSaveCfg = async () => {
    try {
      const msg = await writeServerCfg(config.fxServerPath, cfgContent);
      showToast(msg);
      await refreshStatus(config.fxServerPath, config.serverPort);
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    }
  };

  const handleOpenFolderEntry = async (rel: string) => {
    setCurrentRelPath(rel);
    const entries = await listServerFiles(config.fxServerPath, rel);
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
        autoApply={false}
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
              <span className="feed-badge update">PRIVATE ADMIN</span>
            </div>
            <div style={{ fontSize: 12, color: "var(--text-muted)" }}>
              Dual Fate Roleplay • DFive Admin Web ({webDashboardUrl}) & FXServer Runtime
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
              <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                <Server size={14} /> FXServer & Web
              </span>
            </button>
            <button
              type="button"
              className={`segmented-btn ${tab === "files" ? "active" : ""}`}
              onClick={() => {
                setTab("files");
                void refreshFilesAndCfg(config.fxServerPath, currentRelPath);
              }}
            >
              <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                <FileCode2 size={14} /> File & server.cfg
              </span>
            </button>
            <button
              type="button"
              className={`segmented-btn ${tab === "security" ? "active" : ""}`}
              onClick={() => setTab("security")}
            >
              <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                <ShieldCheck size={14} /> Bảo mật & Git
              </span>
            </button>
          </div>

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
                  <h2 className="panel-title">{t.serverManager.title}</h2>
                  <p className="panel-subtitle">
                    Tải trực tiếp FXServer từ server.7z (hoặc nhập file .7z / .zip có sẵn), cài QBCore / QBX / ESX và quản trị trên Web Dashboard riêng {webDashboardUrl} (không cần tài khoản Cfx.re).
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
                {/* Always-live built-in DFive Admin Web Dashboard Banner (txAdmin-style) */}
                <div className="txadmin-banner">
                  <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                    <Globe size={18} color="#86efac" />
                    <div>
                      <div style={{ fontWeight: 700, fontSize: 13 }}>
                        DFive Admin Web Dashboard đang hoạt động tại {webDashboardUrl}
                      </div>
                      <div style={{ fontSize: 12, color: "var(--text-secondary)" }}>
                        CPU: {metrics.cpuPercent.toFixed(1)}% • RAM: {metrics.ramUsedMb}/{metrics.ramTotalMb} MB • Online: {playersCount} người chơi • Không cần đăng nhập Cfx.re
                      </div>
                    </div>
                  </div>
                  <button
                    type="button"
                    className="glass-btn primary"
                    onClick={() => void handleOpenDFiveAdminWeb()}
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

                <div className="field-group">
                  <div className="field-label-row">
                    <span>{t.serverManager.frameworksTitle}</span>
                  </div>
                  <div className="framework-grid">
                    {FRAMEWORKS.map((fw) => (
                      <div key={fw.id} className="framework-card">
                        <div className="framework-card-top">
                          <strong>{fw.name}</strong>
                          <span className="feed-badge update">{fw.tag}</span>
                        </div>
                        <p className="framework-card-desc">
                          {config.language === "vi" ? fw.descVi : fw.descEn}
                        </p>
                        <button
                          type="button"
                          className="glass-btn primary"
                          style={{ marginTop: "auto", justifyContent: "center" }}
                          disabled={busy}
                          onClick={() => void handleInstallFramework(fw.id)}
                        >
                          <Download size={14} />
                          <span>{t.serverManager.installBtn}</span>
                        </button>
                      </div>
                    ))}
                  </div>
                </div>

                <div className="field-group">
                  <div className="field-label-row">
                    <span>{t.serverManager.customRepoTitle}</span>
                  </div>
                  <div className="field-row">
                    <input
                      type="text"
                      className="glass-input"
                      value={customRepo}
                      onChange={(e) => setCustomRepo(e.target.value)}
                      placeholder={t.serverManager.customRepoPlaceholder}
                    />
                    <button
                      type="button"
                      className="glass-btn"
                      disabled={busy || !customRepo.trim()}
                      onClick={() => void handleInstallFramework("custom")}
                    >
                      <GitBranch size={14} />
                      <span>{t.serverManager.installGitBtn}</span>
                    </button>
                    <button
                      type="button"
                      className="glass-btn"
                      disabled={busy}
                      onClick={() => void handleImportLocal()}
                    >
                      <FolderInput size={14} />
                      <span>{t.serverManager.importLocalBtn}</span>
                    </button>
                  </div>
                </div>

                <div className="field-group">
                  <div className="field-label-row">
                    <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                      <Terminal size={14} /> {t.serverManager.consoleTitle}
                    </span>
                  </div>
                  <div className="fx-console-box">
                    {logs.length === 0 ? (
                      <span style={{ color: "var(--text-muted)" }}>
                        [DFive Admin] Nhập server.zip chứa FXServer.exe rồi bấm &quot;Mở Web FX (40120)&quot; để thiết lập & quản lý trên Web Dashboard giống FXServer gốc!
                      </span>
                    ) : (
                      logs.map((line, i) => <div key={i}>{line}</div>)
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
                </div>
              </div>
            </>
          )}

          {tab === "files" && (
            <>
              <div className="panel-header">
                <div>
                  <h2 className="panel-title">Dashboard Quản lý File & server.cfg</h2>
                  <p className="panel-subtitle">
                    Duyệt nhanh thư mục FXServer ({config.fxServerPath}) và chỉnh sửa trực tiếp file cấu hình server.cfg.
                  </p>
                </div>
                <div style={{ display: "flex", gap: 8 }}>
                  <button
                    type="button"
                    className="glass-btn"
                    onClick={() =>
                      void refreshFilesAndCfg(config.fxServerPath, currentRelPath)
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
                          Thư mục trống. Hãy nhập server.zip hoặc cài một Framework trước.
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
                    Cấu hình Bảo mật, Server & Git Source (Nội bộ Admin)
                  </h2>
                  <p className="panel-subtitle">
                    Toàn bộ thông tin nhạy cảm (IP/Port, API Auth, License Key, MySQL, Git Source, CDN) chỉ lưu riêng tại app này — hoàn toàn ẩn khỏi DFive Launcher công khai.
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
                      <span>Cfx License Key (server.cfg)</span>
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
                      <span>MySQL Connection String (oxmysql)</span>
                    </div>
                    <input
                      type={showSecrets ? "text" : "password"}
                      className="glass-input"
                      value={config.mysqlConnectionString}
                      placeholder={t.serverManager.mysqlPlaceholder}
                      onChange={(e) =>
                        setConfig((p) => ({
                          ...p,
                          mysqlConnectionString: e.target.value,
                        }))
                      }
                    />
                  </div>
                </div>

                <div className="field-group">
                  <div className="field-label-row">
                    <span>{t.settings.fxServerPathLabel}</span>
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
                      <span>{t.settings.browse}</span>
                    </button>
                  </div>
                </div>

                <div className="field-group">
                  <div className="field-label-row">
                    <span>{t.settings.authApiLabel}</span>
                  </div>
                  <input
                    type={showSecrets ? "text" : "password"}
                    className="glass-input"
                    value={config.authApiUrl}
                    placeholder={t.settings.authApiPlaceholder}
                    onChange={(e) =>
                      setConfig((p) => ({ ...p, authApiUrl: e.target.value }))
                    }
                  />
                </div>

                <div className="field-group">
                  <div className="field-label-row">
                    <span>FXServer Artifact URL (server.7z / server.zip)</span>
                  </div>
                  <input
                    type="text"
                    className="glass-input"
                    value={config.fxserverArtifactUrl}
                    placeholder={DEFAULT_ARTIFACT_7Z}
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

                <div className="field-group">
                  <div className="field-label-row">
                    <span>{t.settings.updaterSection}</span>
                    <div className="segmented-control">
                      <button
                        type="button"
                        className={`segmented-btn ${config.updaterMode === "github" ? "active" : ""}`}
                        onClick={() =>
                          setConfig((p) => ({ ...p, updaterMode: "github" }))
                        }
                      >
                        {t.settings.updaterGithub}
                      </button>
                      <button
                        type="button"
                        className={`segmented-btn ${config.updaterMode === "cdn" ? "active" : ""}`}
                        onClick={() =>
                          setConfig((p) => ({ ...p, updaterMode: "cdn" }))
                        }
                      >
                        {t.settings.updaterCdn}
                      </button>
                    </div>
                  </div>
                  <input
                    type={showSecrets ? "text" : "password"}
                    className="glass-input"
                    value={config.updaterUrl}
                    placeholder="https://cdn.dfive.vn/updates/manifest.json"
                    onChange={(e) =>
                      setConfig((p) => ({ ...p, updaterUrl: e.target.value }))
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

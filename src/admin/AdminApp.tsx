import { useCallback, useEffect, useRef, useState } from "react";
import {
  CheckCircle2,
  Download,
  Eye,
  EyeOff,
  FolderInput,
  FolderOpen,
  GitBranch,
  Loader2,
  Minus,
  Play,
  Save,
  Send,
  Server,
  ShieldCheck,
  Square,
  Terminal,
  X,
} from "lucide-react";
import { LAUNCHER_CONFIG } from "@/config/launcher.config";
import { getTranslations } from "@/i18n/translations";
import {
  getFxServerStatus,
  importLocalResources,
  installFramework,
  installFxServerRuntime,
  isTauriRuntime,
  listenFxServerLogs,
  pickFolderDialog,
  sendFxServerCommand,
  startFxServer,
  stopFxServer,
  windowClose,
  windowMinimize,
  windowStartDragging,
} from "@/services/tauriBridge";
import type {
  AdminConfig,
  FxInstallProgress,
  FxServerStatusInfo,
} from "@/types/launcher";

const DEFAULT_ADMIN_CONFIG: AdminConfig = {
  fxServerPath: "C:\\Users\\Administrator\\AppData\\Local\\DFive\\DFive.server",
  serverHost: LAUNCHER_CONFIG.mainServer.host,
  serverPort: LAUNCHER_CONFIG.mainServer.port,
  authApiUrl: "",
  updaterMode: "github",
  updaterUrl: "",
  gitSourceRepo: "",
  serverLicenseKey: "",
  mysqlConnectionString: "mysql://root@localhost/dfive?charset=utf8mb4",
  language: "vi",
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
  const [tab, setTab] = useState<"fxserver" | "security">("fxserver");
  const [config, setConfig] = useState<AdminConfig>(DEFAULT_ADMIN_CONFIG);
  const [status, setStatus] = useState<FxServerStatusInfo>({
    serverDir: DEFAULT_ADMIN_CONFIG.fxServerPath,
    runtimeInstalled: false,
    configExists: false,
    running: false,
    installedResources: [],
    detectedFramework: null,
  });
  const [busy, setBusy] = useState(false);
  const [progress, setProgress] = useState<FxInstallProgress | null>(null);
  const [customRepo, setCustomRepo] = useState("");
  const [logs, setLogs] = useState<string[]>([]);
  const [consoleInput, setConsoleInput] = useState("");
  const [showSecrets, setShowSecrets] = useState(false);
  const [toast, setToast] = useState<string | null>(null);
  const consoleEndRef = useRef<HTMLDivElement | null>(null);

  const t = getTranslations(config.language);

  const showToast = useCallback((message: string) => {
    setToast(message);
    window.setTimeout(() => {
      setToast((prev) => (prev === message ? null : prev));
    }, 4000);
  }, []);

  const refreshStatus = useCallback(async (dir: string) => {
    const info = await getFxServerStatus(dir);
    setStatus(info);
  }, []);

  useEffect(() => {
    void (async () => {
      const loaded = await loadAdminConfig();
      setConfig(loaded);
      await refreshStatus(loaded.fxServerPath);
    })();
  }, [refreshStatus]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    void listenFxServerLogs((line) => {
      setLogs((prev) => [...prev.slice(-200), line]);
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      if (unlisten) unlisten();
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
      const msg = await installFxServerRuntime(config.fxServerPath, setProgress);
      showToast(msg);
      await refreshStatus(config.fxServerPath);
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
      setProgress(null);
    }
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
    }
  };

  const handleToggleServer = async () => {
    try {
      if (status.running) {
        showToast(await stopFxServer());
      } else {
        showToast(await startFxServer(config.fxServerPath));
      }
      await refreshStatus(config.fxServerPath);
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
              <strong style={{ fontSize: 16 }}>DFive FXServer Manager</strong>
              <span className="feed-badge update">PRIVATE ADMIN</span>
            </div>
            <div style={{ fontSize: 12, color: "var(--text-muted)" }}>
              Dual Fate Roleplay • Quản trị FXServer, Framework & Cấu hình Bảo mật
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
                <Server size={14} /> FXServer & Framework
              </span>
            </button>
            <button
              type="button"
              className={`segmented-btn ${tab === "security" ? "active" : ""}`}
              onClick={() => setTab("security")}
            >
              <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                <ShieldCheck size={14} /> Bảo mật & Git Source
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
          {tab === "fxserver" ? (
            <>
              <div className="panel-header">
                <div>
                  <h2 className="panel-title">{t.serverManager.title}</h2>
                  <p className="panel-subtitle">{t.serverManager.subtitle}</p>
                </div>
                <div style={{ display: "flex", gap: 10, alignItems: "center" }}>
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
                    <span>{t.serverManager.installRuntime}</span>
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
                        [DFive Admin] Sẵn sàng — bấm &quot;{t.serverManager.startServer}&quot; để khởi chạy FXServer Local.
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
          ) : (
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

import { useEffect, useRef, useState } from "react";
import {
  CheckCircle2,
  Download,
  FolderInput,
  GitBranch,
  Loader2,
  Play,
  Send,
  Server,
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
  listenFxServerLogs,
  pickFolderDialog,
  sendFxServerCommand,
  startFxServer,
  stopFxServer,
} from "@/services/tauriBridge";
import type {
  FxInstallProgress,
  FxServerStatusInfo,
  Language,
  LauncherSettings,
} from "@/types/launcher";

interface ServerOverlayProps {
  language: Language;
  settings: LauncherSettings;
  onUpdateSettings: (partial: Partial<LauncherSettings>) => void;
  onClose: () => void;
  onToast: (message: string) => void;
}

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

export function ServerOverlay({
  language,
  settings,
  onUpdateSettings,
  onClose,
  onToast,
}: ServerOverlayProps) {
  const t = getTranslations(language);
  const [status, setStatus] = useState<FxServerStatusInfo>({
    serverDir: settings.fxServerPath,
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
  const consoleEndRef = useRef<HTMLDivElement | null>(null);

  const refreshStatus = async () => {
    const info = await getFxServerStatus(settings.fxServerPath);
    setStatus(info);
  };

  useEffect(() => {
    void refreshStatus();
    let unlisten: (() => void) | undefined;
    void listenFxServerLogs((line) => {
      setLogs((prev) => [...prev.slice(-150), line]);
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      if (unlisten) unlisten();
    };
  }, [settings.fxServerPath]);

  useEffect(() => {
    consoleEndRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [logs]);

  const handleInstallRuntime = async () => {
    setBusy(true);
    try {
      const msg = await installFxServerRuntime(
        settings.fxServerPath,
        setProgress
      );
      onToast(msg);
      await refreshStatus();
    } catch (err) {
      onToast(err instanceof Error ? err.message : String(err));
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
      const msg = await installFramework({
        serverDir: settings.fxServerPath,
        framework,
        customRepoUrl: framework === "custom" ? customRepo : undefined,
        serverName: LAUNCHER_CONFIG.mainServer.name,
        maxPlayers: LAUNCHER_CONFIG.mainServer.maxPlayers,
        licenseKey: settings.serverLicenseKey,
        mysqlConnectionString: settings.mysqlConnectionString,
        onProgress: setProgress,
      });
      onToast(msg);
      if (framework === "custom") setCustomRepo("");
      await refreshStatus();
    } catch (err) {
      onToast(err instanceof Error ? err.message : String(err));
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
      const msg = await importLocalResources(picked, settings.fxServerPath);
      onToast(msg);
      await refreshStatus();
    } catch (err) {
      onToast(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleToggleServer = async () => {
    try {
      if (status.running) {
        const msg = await stopFxServer();
        onToast(msg);
      } else {
        const msg = await startFxServer(settings.fxServerPath);
        onToast(msg);
      }
      await refreshStatus();
    } catch (err) {
      onToast(err instanceof Error ? err.message : String(err));
    }
  };

  const handleSendCmd = async () => {
    if (!consoleInput.trim()) return;
    try {
      await sendFxServerCommand(consoleInput);
      setLogs((prev) => [...prev.slice(-150), `> ${consoleInput}`]);
      setConsoleInput("");
    } catch (err) {
      onToast(err instanceof Error ? err.message : String(err));
    }
  };

  return (
    <div className="glass-panel-backdrop" onClick={onClose}>
      <div className="glass-panel" onClick={(e) => e.stopPropagation()}>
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
            <button
              type="button"
              className="icon-circle-btn"
              onClick={onClose}
              aria-label="Close"
            >
              <X size={16} />
            </button>
          </div>
        </div>

        <div className="panel-body">
          {/* Runtime & Framework Status Strip */}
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

          {/* One-click Framework Installer Cards (QBCore / QBX / ESX) */}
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
                    {language === "vi" ? fw.descVi : fw.descEn}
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

          {/* Custom GitHub Repo / Local Folder Import */}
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

          {/* Quick server.cfg parameters (License Key + MySQL) */}
          <div className="settings-grid">
            <div className="field-group">
              <div className="field-label-row">
                <span>{t.serverManager.cfgParamsTitle} (License Key)</span>
              </div>
              <input
                type="text"
                className="glass-input"
                value={settings.serverLicenseKey}
                onChange={(e) =>
                  onUpdateSettings({ serverLicenseKey: e.target.value })
                }
                placeholder={t.serverManager.licensePlaceholder}
              />
            </div>
            <div className="field-group">
              <div className="field-label-row">
                <span>MySQL Connection String (oxmysql)</span>
              </div>
              <input
                type="text"
                className="glass-input"
                value={settings.mysqlConnectionString}
                onChange={(e) =>
                  onUpdateSettings({ mysqlConnectionString: e.target.value })
                }
                placeholder={t.serverManager.mysqlPlaceholder}
              />
            </div>
          </div>

          {/* Live FXServer Console */}
          <div className="field-group">
            <div className="field-label-row">
              <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                <Terminal size={14} /> {t.serverManager.consoleTitle}
              </span>
            </div>
            <div className="fx-console-box">
              {logs.length === 0 ? (
                <span style={{ color: "var(--text-muted)" }}>
                  [DFive] Chưa có log — bấm &quot;{t.serverManager.startServer}&quot; để khởi chạy FXServer Local.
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
      </div>
    </div>
  );
}

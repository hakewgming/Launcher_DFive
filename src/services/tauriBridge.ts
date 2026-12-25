import { LAUNCHER_CONFIG } from "@/config/launcher.config";
import type {
  FxInstallProgress,
  FxServerStatusInfo,
  LauncherSettings,
  ServerStatus,
  UpdateProgress,
} from "@/types/launcher";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export const DEFAULT_SETTINGS: LauncherSettings = {
  gtaPath: "",
  clientPath: "C:\\Users\\Player\\AppData\\Local\\DFive",
  launchArgs: "-windowed",
  language: "vi",
  discordRpcEnabled: true,
  autoUpdateOnPlay: true,
  windowMode: "fullscreen",
  bgmVolume: 35,
  bgmMuted: false,
};

export async function applyWindowDisplayMode(
  mode: "fullscreen" | "windowed"
): Promise<void> {
  if (!isTauriRuntime()) return;
  try {
    const { getCurrentWindow, LogicalSize } = await import(
      "@tauri-apps/api/window"
    );
    const win = getCurrentWindow();
    if (mode === "fullscreen") {
      await win.setFullscreen(false);
      await win.maximize();
    } else {
      await win.setFullscreen(false);
      await win.unmaximize();
      await win.setSize(new LogicalSize(1280, 760));
      await win.center();
    }
  } catch {
    // Ignore if window state call isn't supported
  }
}

const WEB_SETTINGS_KEY = "dfive_launcher_settings_v2";

export async function bootstrapWorkspace(): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<string>("bootstrap_workspace");
}

export async function loadSettings(): Promise<LauncherSettings> {
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<LauncherSettings>("load_settings");
  }
  try {
    const raw = localStorage.getItem(WEB_SETTINGS_KEY);
    return raw ? { ...DEFAULT_SETTINGS, ...JSON.parse(raw) } : DEFAULT_SETTINGS;
  } catch {
    return DEFAULT_SETTINGS;
  }
}

export async function saveSettings(settings: LauncherSettings): Promise<void> {
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("save_settings", { settings });
    return;
  }
  localStorage.setItem(WEB_SETTINGS_KEY, JSON.stringify(settings));
}

export async function detectGtaPath(): Promise<{
  found: boolean;
  path: string | null;
  source: string | null;
}> {
  if (!isTauriRuntime()) {
    return { found: false, path: null, source: null };
  }
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke("detect_gta_path");
}

export async function validateGtaPath(path: string): Promise<boolean> {
  if (!path.trim() || !isTauriRuntime()) return false;
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<boolean>("validate_gta_path", { path });
}

export async function pickFolderDialog(title: string): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const { open } = await import("@tauri-apps/plugin-dialog");
  const selected = await open({ directory: true, multiple: false, title });
  return typeof selected === "string" ? selected : null;
}

export async function clearClientCache(clientPath: string): Promise<{
  clearedBytes: number;
  clearedFolders: string[];
}> {
  if (!isTauriRuntime()) {
    return { clearedBytes: 0, clearedFolders: [] };
  }
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke("clear_client_cache", { clientPath });
}

/** Real server query only — returns offline when unreachable (no fake demo numbers) */
export async function fetchServerStatus(
  host: string,
  port: number
): Promise<ServerStatus> {
  if (isTauriRuntime()) {
    try {
      const { invoke } = await import("@tauri-apps/api/core");
      return await invoke<ServerStatus>("fetch_server_status", { host, port });
    } catch {
      // fall through to offline state
    }
  }

  return {
    online: false,
    players: 0,
    maxPlayers: LAUNCHER_CONFIG.mainServer.maxPlayers,
    ping: 0,
    hostname: LAUNCHER_CONFIG.mainServer.name,
    mapname: "Los Santos",
  };
}

export async function runAutoUpdate(
  mode: "github" | "cdn",
  updaterUrl: string,
  installDir: string,
  onProgress: (p: UpdateProgress) => void
): Promise<string> {
  if (!isTauriRuntime()) {
    throw new Error("Auto-Updater chỉ hoạt động trên ứng dụng Desktop DFive.");
  }
  const { invoke } = await import("@tauri-apps/api/core");
  const { listen } = await import("@tauri-apps/api/event");
  const unlisten = await listen<UpdateProgress>("update-progress", (ev) => {
    onProgress(ev.payload);
  });
  try {
    return await invoke<string>("run_auto_update", {
      mode,
      updaterUrl,
      installDir,
    });
  } finally {
    unlisten();
  }
}

export interface ClientUpdateCheckResult {
  updateAvailable: boolean;
  installedVersion: string | null;
  latestVersion: string;
  missingBinary: boolean;
}

export async function checkClientUpdate(
  updaterUrl: string,
  installDir: string
): Promise<ClientUpdateCheckResult | null> {
  if (!isTauriRuntime()) return null;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    return await invoke<ClientUpdateCheckResult>("check_client_update", {
      updaterUrl,
      installDir,
    });
  } catch {
    return null;
  }
}

export async function verifyAndRepairClient(
  mode: "github" | "cdn",
  updaterUrl: string,
  installDir: string,
  onProgress: (p: UpdateProgress) => void
): Promise<string> {
  if (!isTauriRuntime()) {
    throw new Error("Kiểm tra & Sửa lỗi chỉ hoạt động trên ứng dụng Desktop DFive.");
  }
  const { invoke } = await import("@tauri-apps/api/core");
  const { listen } = await import("@tauri-apps/api/event");
  const unlisten = await listen<UpdateProgress>("update-progress", (ev) => {
    onProgress(ev.payload);
  });
  try {
    return await invoke<string>("verify_and_repair_client", {
      mode,
      updaterUrl,
      installDir,
    });
  } finally {
    unlisten();
  }
}

export async function launchGame(params: {
  gtaPath: string;
  clientPath: string;
  serverHost: string;
  serverPort: number;
  launchArgs: string;
  username?: string;
  authToken?: string;
}): Promise<string> {
  if (!isTauriRuntime()) {
    throw new Error("Vui lòng chạy từ ứng dụng Desktop DFive Launcher (.exe).");
  }
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<string>("launch_game", {
    req: {
      gtaPath: params.gtaPath,
      clientPath: params.clientPath,
      serverAddress: `${params.serverHost}:${params.serverPort}`,
      launchArgs: params.launchArgs,
      username: params.username ?? null,
      authToken: params.authToken ?? null,
      protocol: LAUNCHER_CONFIG.mainServer.protocol,
    },
  });
}

export async function killStuckClient(clientPath: string): Promise<string> {
  if (!isTauriRuntime()) {
    throw new Error("Vui lòng chạy từ ứng dụng Desktop DFive Launcher (.exe).");
  }
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<string>("kill_stuck_client", { clientPath });
}

export interface DiscordPresencePayload {
  enabled: boolean;
  appId: string;
  details: string;
  presenceState: string;
  largeImageKey: string;
  largeImageText: string;
  smallImageKey: string;
  smallImageText: string;
  button1Label: string;
  button1Url: string;
  button2Label: string;
  button2Url: string;
}

export async function updateDiscordPresence(
  req: DiscordPresencePayload
): Promise<boolean> {
  if (!isTauriRuntime()) return false;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    return await invoke<boolean>("update_discord_presence", { req });
  } catch {
    return false;
  }
}

/* ================= Local FXServer & Framework Manager ================= */

export async function getFxServerStatus(
  serverDir: string,
  baseDir?: string
): Promise<FxServerStatusInfo> {
  if (!isTauriRuntime()) {
    return {
      serverDir: baseDir || serverDir,
      runtimeInstalled: false,
      configExists: false,
      running: false,
      installedResources: [],
      detectedFramework: null,
    };
  }
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<FxServerStatusInfo>("get_fxserver_status", {
    serverDir,
    baseDir: baseDir || null,
  });
}

export async function installFxServerRuntime(
  serverDir: string,
  onProgress: (p: FxInstallProgress) => void,
  artifactUrl?: string
): Promise<string> {
  if (!isTauriRuntime()) {
    throw new Error("Cài đặt FXServer chỉ hoạt động trên bản Desktop Windows.");
  }
  const { invoke } = await import("@tauri-apps/api/core");
  const { listen } = await import("@tauri-apps/api/event");
  const unlisten = await listen<FxInstallProgress>("fxserver-progress", (ev) =>
    onProgress(ev.payload)
  );
  try {
    return await invoke<string>("install_fxserver_runtime", {
      serverDir,
      artifactUrl: artifactUrl ?? null,
    });
  } finally {
    unlisten();
  }
}

export async function getSystemMetrics(): Promise<{
  cpuPercent: number;
  ramUsedMb: number;
  ramTotalMb: number;
  uptimeSecs: number;
}> {
  if (!isTauriRuntime()) {
    return { cpuPercent: 0, ramUsedMb: 0, ramTotalMb: 0, uptimeSecs: 0 };
  }
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke("get_system_metrics");
}

export async function getLivePlayers(port: number): Promise<
  Array<{ id: number; name: string; ping: number; identifiers: string[] }>
> {
  if (!isTauriRuntime()) return [];
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke("get_live_players", { port });
}

/* ================= FiveM Recipe Deployer (txAdmin-compatible) ================= */

export async function fetchPopularRecipes() {
  if (!isTauriRuntime()) return [];
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<import("@/types/launcher").PopularRecipe[]>(
    "fetch_popular_recipes"
  );
}

export async function fetchRecipeYaml(url: string): Promise<string> {
  if (!isTauriRuntime()) {
    throw new Error("Tải Recipe YAML chỉ hoạt động trên bản Desktop.");
  }
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<string>("fetch_recipe_yaml", { url });
}

export async function parseRecipeYaml(rawYaml: string) {
  if (!isTauriRuntime()) {
    throw new Error("Phân tích Recipe YAML chỉ hoạt động trên bản Desktop.");
  }
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<import("@/types/launcher").ParsedRecipeSummary>(
    "parse_recipe_yaml",
    { rawYaml }
  );
}

export async function generateDeploymentLocation(
  txDataPath: string,
  templateName: string
) {
  if (!isTauriRuntime()) {
    return {
      deploymentId: "Server_000000",
      basePath: `${txDataPath}\\txData\\Server_000000.base`,
    };
  }
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<import("@/types/launcher").DeploymentLocation>(
    "generate_deployment_location",
    { txDataPath, templateName }
  );
}

export async function deployRecipe(
  req: {
    rawYaml: string;
    serverName: string;
    deploymentId: string;
    basePath: string;
    svLicense: string;
    maxClients: number;
    port: number;
    githubToken?: string;
    dbHost?: string;
    dbPort?: number;
    dbUsername?: string;
    dbPassword?: string;
    dbName?: string;
    dbDelete?: boolean;
  },
  onProgress: (p: import("@/types/launcher").RecipeProgressPayload) => void
) {
  if (!isTauriRuntime()) {
    throw new Error("Recipe Deployer chỉ hoạt động trên bản Desktop Windows.");
  }
  const { invoke } = await import("@tauri-apps/api/core");
  const { listen } = await import("@tauri-apps/api/event");
  const unlisten = await listen<
    import("@/types/launcher").RecipeProgressPayload
  >("recipe-progress", (ev) => onProgress(ev.payload));
  try {
    return await invoke<import("@/types/launcher").RecipeDeployResult>(
      "deploy_recipe",
      {
        req: {
          rawYaml: req.rawYaml,
          serverName: req.serverName,
          deploymentId: req.deploymentId,
          basePath: req.basePath,
          svLicense: req.svLicense,
          maxClients: req.maxClients,
          port: req.port,
          githubToken: req.githubToken || null,
          dbHost: req.dbHost || null,
          dbPort: req.dbPort ?? 3306,
          dbUsername: req.dbUsername || null,
          dbPassword: req.dbPassword ?? "",
          dbName: req.dbName || null,
          dbDelete: req.dbDelete ?? false,
        },
      }
    );
  } finally {
    unlisten();
  }
}

export async function useExistingServerData(params: {
  basePath: string;
  serverName: string;
  port: number;
  onesync: string;
}) {
  if (!isTauriRuntime()) {
    throw new Error("Chỉ hoạt động trên bản Desktop Windows.");
  }
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<import("@/types/launcher").RecipeDeployResult>(
    "use_existing_server_data",
    params
  );
}

export async function importLocalResources(
  sourceDir: string,
  serverDir: string
): Promise<string> {
  if (!isTauriRuntime()) {
    throw new Error("Nhập thư mục source chỉ hoạt động trên bản Desktop.");
  }
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<string>("import_local_resources", { sourceDir, serverDir });
}

export async function startFxServer(
  serverDir: string,
  baseDir?: string,
  onesync?: string,
  port?: number
): Promise<string> {
  if (!isTauriRuntime()) {
    throw new Error("Khởi động FXServer chỉ hoạt động trên bản Desktop.");
  }
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<string>("start_fxserver", {
    serverDir,
    baseDir: baseDir || null,
    onesync: onesync || "on",
    port: port ?? 30120,
  });
}

export async function stopFxServer(): Promise<string> {
  if (!isTauriRuntime()) return "";
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<string>("stop_fxserver");
}

export async function sendFxServerCommand(command: string): Promise<string> {
  if (!isTauriRuntime()) return "";
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<string>("send_fxserver_command", { command });
}

export async function executeResourceAction(
  action: "start" | "stop" | "restart" | "refresh",
  resource: string
): Promise<string> {
  if (!isTauriRuntime()) return "";
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<string>("resource_action", { action, resource });
}

export async function clearFxServerLogs(): Promise<void> {
  if (!isTauriRuntime()) return;
  const { invoke } = await import("@tauri-apps/api/core");
  await invoke("clear_fxserver_logs");
}

export async function setHitchFilter(hideHitch: boolean): Promise<boolean> {
  if (!isTauriRuntime()) return hideHitch;
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<boolean>("set_hitch_filter", { hideHitch });
}

export async function listenFxServerLogs(
  onLog: (line: string) => void
): Promise<() => void> {
  if (!isTauriRuntime()) return () => {};
  const { listen } = await import("@tauri-apps/api/event");
  return listen<string>("fxserver-log", (ev) => onLog(ev.payload));
}

export async function windowMinimize(): Promise<void> {
  if (!isTauriRuntime()) return;
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  await getCurrentWindow().minimize();
}

export async function minimizeToTray(): Promise<void> {
  if (!isTauriRuntime()) return;
  const { invoke } = await import("@tauri-apps/api/core");
  await invoke<void>("minimize_to_tray");
}

export async function getGameRunningStatus(): Promise<boolean> {
  if (!isTauriRuntime()) return false;
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<boolean>("get_game_running_status");
}

export async function fetchDynamicNews(): Promise<import("@/types/launcher").DynamicNewsPayload | null> {
  const ts = Date.now();
  const sources = [
    `https://auth.aststudio.online/api/public/news?t=${ts}`,
    `https://raw.githubusercontent.com/hakewgming/Launcher_DFive/main/public/news.json?t=${ts}`,
  ];
  for (const url of sources) {
    try {
      const controller = new AbortController();
      const timer = window.setTimeout(() => controller.abort(), 4500);
      const res = await fetch(url, {
        cache: "no-store",
        signal: controller.signal,
      });
      window.clearTimeout(timer);
      if (!res.ok) continue;
      const data = (await res.json()) as import("@/types/launcher").DynamicNewsPayload;
      if (data && (Array.isArray(data.items) || data.maintenanceBanner)) {
        return data;
      }
    } catch {
      // Try next source
    }
  }
  return null;
}

export async function windowClose(): Promise<void> {
  if (!isTauriRuntime()) return;
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  await getCurrentWindow().close();
}

export async function windowStartDragging(): Promise<void> {
  if (!isTauriRuntime()) return;
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  await getCurrentWindow().startDragging();
}

/* ================= Local server.zip, txAdmin Web Dashboard & File/CFG Manager ================= */

export interface TxAdminReadyPayload {
  url: string;
  pin: string | null;
}

export interface ServerFileEntry {
  name: string;
  relPath: string;
  isDir: boolean;
  size: number;
}

export async function pickZipFileDialog(title: string): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const { open } = await import("@tauri-apps/plugin-dialog");
  const selected = await open({
    directory: false,
    multiple: false,
    title,
    filters: [{ name: "FXServer Archive (.7z / .zip)", extensions: ["7z", "zip"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function importFxServerZip(
  zipPath: string,
  serverDir: string,
  onProgress: (p: FxInstallProgress) => void
): Promise<string> {
  if (!isTauriRuntime()) {
    throw new Error("Nhập server.zip chỉ hoạt động trên bản Desktop Windows.");
  }
  const { invoke } = await import("@tauri-apps/api/core");
  const { listen } = await import("@tauri-apps/api/event");
  const unlisten = await listen<FxInstallProgress>("fxserver-progress", (ev) =>
    onProgress(ev.payload)
  );
  try {
    return await invoke<string>("import_fxserver_zip", { zipPath, serverDir });
  } finally {
    unlisten();
  }
}

export async function startFxServerTxAdmin(
  serverDir: string,
  txPort = 40120
): Promise<string> {
  if (!isTauriRuntime()) {
    throw new Error("FXServer Web Dashboard chỉ hoạt động trên bản Desktop.");
  }
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<string>("start_fxserver_txadmin", { serverDir, txPort });
}

export async function listenTxAdminReady(
  onReady: (payload: TxAdminReadyPayload) => void
): Promise<() => void> {
  if (!isTauriRuntime()) return () => {};
  const { listen } = await import("@tauri-apps/api/event");
  return listen<TxAdminReadyPayload>("txadmin-ready", (ev) =>
    onReady(ev.payload)
  );
}

export async function openExternalUrl(url: string): Promise<void> {
  if (!isTauriRuntime()) {
    window.open(url, "_blank", "noopener,noreferrer");
    return;
  }
  const { openUrl } = await import("@tauri-apps/plugin-opener");
  await openUrl(url);
}

export async function readServerCfg(serverDir: string): Promise<string> {
  if (!isTauriRuntime()) return "";
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<string>("read_server_cfg", { serverDir });
}

export async function writeServerCfg(
  serverDir: string,
  content: string
): Promise<string> {
  if (!isTauriRuntime()) {
    throw new Error("Lưu server.cfg chỉ hoạt động trên bản Desktop.");
  }
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<string>("write_server_cfg", { serverDir, content });
}

export async function listServerFiles(
  serverDir: string,
  relPath: string
): Promise<ServerFileEntry[]> {
  if (!isTauriRuntime()) return [];
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<ServerFileEntry[]>("list_server_files", {
    serverDir,
    relPath,
  });
}

/* ================= App Self-Updater (GitHub Releases in-place /S upgrade) ================= */

export interface SelfUpdateCheckResult {
  updateAvailable: boolean;
  currentSha: string;
  latestSha: string;
  buildingSha?: string | null;
  version: string;
  downloadUrl: string;
  apiAssetUrl: string;
  notes: string;
}

export interface SelfUpdateProgress {
  stage: string;
  progress: number;
  message: string;
}

export async function checkAppSelfUpdate(
  repo: string,
  releaseTag: string,
  githubToken?: string
): Promise<SelfUpdateCheckResult | null> {
  if (!isTauriRuntime()) return null;
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<SelfUpdateCheckResult>("check_app_self_update", {
    repo,
    releaseTag,
    githubToken: githubToken ?? null,
  });
}

export async function installAppSelfUpdate(
  downloadUrl: string,
  apiAssetUrl: string,
  onProgress: (p: SelfUpdateProgress) => void,
  githubToken?: string
): Promise<string> {
  if (!isTauriRuntime()) {
    throw new Error("Tự cập nhật chỉ hoạt động trên ứng dụng Desktop Windows.");
  }
  const { invoke } = await import("@tauri-apps/api/core");
  const { listen } = await import("@tauri-apps/api/event");
  const unlisten = await listen<SelfUpdateProgress>("app-update-progress", (ev) =>
    onProgress(ev.payload)
  );
  try {
    return await invoke<string>("install_app_self_update", {
      downloadUrl,
      apiAssetUrl,
      githubToken: githubToken ?? null,
    });
  } finally {
    unlisten();
  }
}

export async function runAntiCheatScan(
  gtaPath: string,
  clientPath: string
): Promise<import("@/types/launcher").AntiCheatScanResult> {
  if (!isTauriRuntime()) {
    return {
      passed: true,
      blocked: false,
      findingsCount: 0,
      criticalCount: 0,
      summary: "Web preview mode: anti-cheat scan skipped.",
    };
  }
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke("run_anticheat_scan", { gtaPath, clientPath });
}

export async function startAntiCheatWatchdog(): Promise<boolean> {
  if (!isTauriRuntime()) return false;
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<boolean>("start_anticheat_watchdog");
}

export async function stopAntiCheatWatchdog(): Promise<boolean> {
  if (!isTauriRuntime()) return false;
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<boolean>("stop_anticheat_watchdog");
}

export async function getAntiCheatLogs(): Promise<
  import("@/types/launcher").AntiCheatLogEntry[]
> {
  if (!isTauriRuntime()) return [];
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke("get_anticheat_logs");
}

export async function clearAntiCheatLogs(): Promise<void> {
  if (!isTauriRuntime()) return;
  const { invoke } = await import("@tauri-apps/api/core");
  await invoke("clear_anticheat_logs");
}

export async function exportAntiCheatLogs(): Promise<string> {
  if (!isTauriRuntime()) return "[]";
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<string>("export_anticheat_logs");
}

export async function sendAntiCheatReport(params: {
  relayUrl?: string;
  username?: string;
  level: import("@/types/launcher").AntiCheatLevel;
  category: import("@/types/launcher").AntiCheatCategory;
  message: string;
  details?: string;
}): Promise<boolean> {
  if (!isTauriRuntime()) return false;
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<boolean>("send_anticheat_report", {
    relayUrl: params.relayUrl ?? null,
    username: params.username ?? null,
    level: params.level,
    category: params.category,
    message: params.message,
    details: params.details ?? null,
  });
}

export async function listenAntiCheatLogs(
  onLog: (entry: import("@/types/launcher").AntiCheatLogEntry) => void
): Promise<() => void> {
  if (!isTauriRuntime()) return () => {};
  const { listen } = await import("@tauri-apps/api/event");
  return listen<import("@/types/launcher").AntiCheatLogEntry>(
    "anticheat://log",
    (ev) => onLog(ev.payload)
  );
}

export async function listenAntiCheatViolations(
  onViolation: (entry: import("@/types/launcher").AntiCheatLogEntry) => void
): Promise<() => void> {
  if (!isTauriRuntime()) return () => {};
  const { listen } = await import("@tauri-apps/api/event");
  return listen<import("@/types/launcher").AntiCheatLogEntry>(
    "anticheat://violation",
    (ev) => onViolation(ev.payload)
  );
}

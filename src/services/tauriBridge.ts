import { LAUNCHER_CONFIG } from "@/config/launcher.config";
import type {
  LauncherSettings,
  ServerStatus,
  UpdateProgress,
} from "@/types/launcher";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

const DEFAULT_SETTINGS: LauncherSettings = {
  gtaPath: "",
  clientPath: "C:\\Users\\Player\\AppData\\Local\\DFive",
  launchArgs: "-windowed",
  language: "vi",
  discordRpcEnabled: true,
  updaterMode: LAUNCHER_CONFIG.updater.defaultMode,
  updaterUrl: LAUNCHER_CONFIG.updater.githubReleasesUrl,
  autoUpdateOnPlay: true,
};

const WEB_SETTINGS_KEY = "dfive_launcher_settings_web";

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
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke("detect_gta_path");
  }
  return {
    found: true,
    path: "C:\\Program Files (x86)\\Steam\\steamapps\\common\\Grand Theft Auto V",
    source: "Steam (Preview)",
  };
}

export async function validateGtaPath(path: string): Promise<boolean> {
  if (!path.trim()) return false;
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<boolean>("validate_gta_path", { path });
  }
  return path.toLowerCase().includes("grand theft auto") || path.toLowerCase().includes("gtav");
}

export async function pickFolderDialog(title: string): Promise<string | null> {
  if (isTauriRuntime()) {
    const { open } = await import("@tauri-apps/plugin-dialog");
    const selected = await open({ directory: true, multiple: false, title });
    return typeof selected === "string" ? selected : null;
  }
  return null;
}

export async function clearClientCache(clientPath: string): Promise<{
  clearedBytes: number;
  clearedFolders: string[];
}> {
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke("clear_client_cache", { clientPath });
  }
  await new Promise((r) => setTimeout(r, 400));
  return {
    clearedBytes: 184 * 1024 * 1024,
    clearedFolders: ["DFive.app/data/cache", "DFive.app/data/server-cache"],
  };
}

export async function fetchServerStatus(): Promise<ServerStatus> {
  const { host, port, name, demoFallbackPlayers, demoFallbackMaxPlayers, demoFallbackPing } =
    LAUNCHER_CONFIG.mainServer;

  if (isTauriRuntime()) {
    try {
      const { invoke } = await import("@tauri-apps/api/core");
      const status = await invoke<ServerStatus>("fetch_server_status", { host, port });
      if (status.online) return status;
    } catch {
      // fallback below
    }
  }

  // Graceful preview fallback when server is local/unconfigured
  return {
    online: true,
    players: demoFallbackPlayers,
    maxPlayers: demoFallbackMaxPlayers,
    ping: demoFallbackPing,
    hostname: name,
    mapname: "Los Santos",
    isDemoFallback: true,
  };
}

export async function runAutoUpdate(
  mode: "github" | "cdn",
  updaterUrl: string,
  installDir: string,
  onProgress: (p: UpdateProgress) => void
): Promise<string> {
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    const { listen } = await import("@tauri-apps/api/event");
    const unlisten = await listen<UpdateProgress>("update-progress", (ev) => {
      onProgress(ev.payload);
    });
    try {
      const msg = await invoke<string>("run_auto_update", {
        mode,
        updaterUrl,
        installDir,
      });
      return msg;
    } finally {
      unlisten();
    }
  }

  // Smooth simulated progress in browser preview mode
  const steps: UpdateProgress[] = [
    { stage: "checking", progress: 12, message: "Đang kiểm tra manifest..." },
    { stage: "downloading", progress: 38, message: "Đang tải dfive-client-core.pak...", currentFile: "dfive-client-core.pak" },
    { stage: "downloading", progress: 74, message: "Đang tải tuning-pack-v2.4.rpf...", currentFile: "tuning-pack-v2.4.rpf" },
    { stage: "verifying", progress: 92, message: "Đang xác thực SHA-256..." },
    { stage: "done", progress: 100, message: "Client đã sẵn sàng!" },
  ];

  for (const step of steps) {
    onProgress(step);
    await new Promise((r) => setTimeout(r, 380));
  }
  return "Client đã được cập nhật mới nhất.";
}

export async function launchGame(params: {
  gtaPath: string;
  clientPath: string;
  launchArgs: string;
  username?: string;
  authToken?: string;
}): Promise<string> {
  const { host, port, protocol } = LAUNCHER_CONFIG.mainServer;
  const serverAddress = `${host}:${port}`;

  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<string>("launch_game", {
      req: {
        gtaPath: params.gtaPath,
        clientPath: params.clientPath,
        serverAddress,
        launchArgs: params.launchArgs,
        username: params.username ?? null,
        authToken: params.authToken ?? null,
        protocol,
      },
    });
  }

  return `[Preview] Đã gọi ${protocol}://connect/${serverAddress} cho ${params.username ?? "Player"}`;
}

export async function updateDiscordPresence(
  enabled: boolean,
  details: string,
  presenceState: string
): Promise<void> {
  if (!isTauriRuntime()) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("update_discord_presence", {
      appId: LAUNCHER_CONFIG.discord.appId,
      details,
      presenceState,
      enabled,
    });
  } catch {
    // Discord RPC is optional; never block UI
  }
}

export async function windowMinimize(): Promise<void> {
  if (!isTauriRuntime()) return;
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  await getCurrentWindow().minimize();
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

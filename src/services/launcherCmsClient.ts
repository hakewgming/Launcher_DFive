import {
  HERO_FEED_ITEMS,
  INITIAL_NOTIFICATIONS,
  LAUNCHER_CONFIG,
} from "@/config/launcher.config";
import type { HeroFeedItem, NotificationItem } from "@/types/launcher";

export interface CmsDiscordRpcConfig {
  enabled: boolean;
  appId: string;
  details: string;
  state: string;
  largeImageKey: string;
  largeImageText: string;
  smallImageKey: string;
  smallImageText: string;
  button1Label: string;
  button1Url: string;
  button2Label: string;
  button2Url: string;
}

export interface LauncherCmsConfig {
  brandName: string;
  fullName: string;
  serverName: string;
  serverHost: string;
  serverPort: number;
  authApiUrl?: string;
  maxPlayers: number;
  iconLogoUrl: string;
  wordmarkLogoUrl: string;
  splashBackgroundUrl: string;
  playButtonTextVi: string;
  playButtonTextEn: string;
  discordUrl: string;
  websiteUrl: string;
  rulesUrl: string;
  maintenanceMode: boolean;
  maintenanceMessageVi: string;
  maintenanceMessageEn: string;
  discordRpc: CmsDiscordRpcConfig;
  feedItems: HeroFeedItem[];
  notifications: NotificationItem[];
  updatedAt?: number;
}

export const DEFAULT_DISCORD_RPC: CmsDiscordRpcConfig = {
  enabled: true,
  appId: "",
  details: "{serverName}",
  state: "{players}/{maxPlayers} đang chơi • DFive Launcher",
  largeImageKey: "dfive_logo",
  largeImageText: "Dual Fate Roleplay • DFive",
  smallImageKey: "",
  smallImageText: "DFive Launcher",
  button1Label: "Tham gia Discord",
  button1Url: LAUNCHER_CONFIG.links.discord,
  button2Label: "Trang chủ",
  button2Url: LAUNCHER_CONFIG.links.website,
};

const CMS_CACHE_KEY = "dfive_launcher_cms_cache_v1";

export const DEFAULT_LAUNCHER_CMS: LauncherCmsConfig = {
  brandName: LAUNCHER_CONFIG.brandName,
  fullName: LAUNCHER_CONFIG.fullName,
  serverName: LAUNCHER_CONFIG.mainServer.name,
  serverHost: LAUNCHER_CONFIG.mainServer.host,
  serverPort: LAUNCHER_CONFIG.mainServer.port,
  authApiUrl: LAUNCHER_CONFIG.authApi.baseUrl || "",
  maxPlayers: LAUNCHER_CONFIG.mainServer.maxPlayers,
  iconLogoUrl: "/brand/dfive-icon.png",
  wordmarkLogoUrl: "/brand/dfive-wordmark.png",
  splashBackgroundUrl: "/artworks/hero-main.jpg",
  playButtonTextVi: "CHƠI NGAY",
  playButtonTextEn: "PLAY NOW",
  discordUrl: LAUNCHER_CONFIG.links.discord,
  websiteUrl: LAUNCHER_CONFIG.links.website,
  rulesUrl: LAUNCHER_CONFIG.links.rules,
  maintenanceMode: false,
  maintenanceMessageVi:
    "Server đang bảo trì định kỳ. Vui lòng quay lại sau ít phút!",
  maintenanceMessageEn:
    "Server is currently under maintenance. Please check back shortly!",
  discordRpc: DEFAULT_DISCORD_RPC,
  feedItems: HERO_FEED_ITEMS,
  notifications: INITIAL_NOTIFICATIONS,
  updatedAt: 0,
};

export function isLoopbackUrl(url: string): boolean {
  const lower = (url || "").trim().toLowerCase();
  return (
    lower.includes("://127.0.0.1") ||
    lower.includes("://localhost") ||
    lower.includes("://[::1]") ||
    lower.includes("://0.0.0.0") ||
    lower === "127.0.0.1" ||
    lower === "localhost" ||
    lower === "0.0.0.0" ||
    lower === "::1" ||
    lower === "[::1]"
  );
}

/**
 * Resolves the effective Public Auth API base URL:
 * 1. Explicit `cms.authApiUrl` (e.g. `https://auth.dfive.vn` or `http://103.x.x.x:40120`)
 * 2. Explicit `LAUNCHER_CONFIG.authApi.baseUrl`
 * 3. Fallback `http://${cms.serverHost || LAUNCHER_CONFIG.mainServer.host}:40120`
 */
export function resolveAuthApiBaseUrl(cms: LauncherCmsConfig): string {
  const explicitCms = (cms.authApiUrl || "").trim().replace(/\/+$/, "");
  if (explicitCms) {
    if (explicitCms.startsWith("http://") || explicitCms.startsWith("https://")) {
      return explicitCms;
    }
    return `https://${explicitCms}`;
  }
  const explicitCfg = (LAUNCHER_CONFIG.authApi.baseUrl || "")
    .trim()
    .replace(/\/+$/, "");
  if (explicitCfg) {
    return explicitCfg;
  }
  const host = (cms.serverHost || LAUNCHER_CONFIG.mainServer.host || "127.0.0.1").trim();
  if (host.startsWith("http://") || host.startsWith("https://")) {
    return host.replace(/\/+$/, "");
  }
  return `http://${host}:40120`;
}

export function resolveCmsAssetUrl(url: string, adminBaseUrl: string): string {
  const trimmed = (url || "").trim();
  if (!trimmed) return "";
  if (
    trimmed.startsWith("http://") ||
    trimmed.startsWith("https://") ||
    trimmed.startsWith("data:")
  ) {
    return trimmed;
  }
  if (trimmed.startsWith("/api/public/media/")) {
    return `${adminBaseUrl.replace(/\/$/, "")}${trimmed}`;
  }
  return trimmed;
}

function normalizeCms(
  raw: Partial<LauncherCmsConfig>,
  adminBaseUrl: string
): LauncherCmsConfig {
  const merged: LauncherCmsConfig = {
    ...DEFAULT_LAUNCHER_CMS,
    ...raw,
    discordRpc: {
      ...DEFAULT_DISCORD_RPC,
      ...(raw.discordRpc || {}),
    },
    feedItems:
      Array.isArray(raw.feedItems) && raw.feedItems.length > 0
        ? raw.feedItems.map((item) => ({
            ...item,
            artwork: resolveCmsAssetUrl(item.artwork, adminBaseUrl),
          }))
        : DEFAULT_LAUNCHER_CMS.feedItems,
    notifications: Array.isArray(raw.notifications)
      ? raw.notifications
      : DEFAULT_LAUNCHER_CMS.notifications,
  };
  if (!merged.serverHost || isLoopbackUrl(merged.serverHost)) {
    merged.serverHost = DEFAULT_LAUNCHER_CMS.serverHost;
  }
  merged.iconLogoUrl = resolveCmsAssetUrl(
    merged.iconLogoUrl || "/brand/dfive-icon.png",
    adminBaseUrl
  );
  merged.wordmarkLogoUrl = resolveCmsAssetUrl(
    merged.wordmarkLogoUrl || "/brand/dfive-wordmark.png",
    adminBaseUrl
  );
  merged.splashBackgroundUrl = resolveCmsAssetUrl(
    merged.splashBackgroundUrl || "/artworks/hero-main.jpg",
    adminBaseUrl
  );
  return merged;
}

export function loadCachedLauncherCms(): LauncherCmsConfig {
  try {
    const raw = window.localStorage.getItem(CMS_CACHE_KEY);
    if (!raw) return DEFAULT_LAUNCHER_CMS;
    const parsed = JSON.parse(raw) as Partial<LauncherCmsConfig>;
    const safeServerHost =
      !parsed.serverHost || isLoopbackUrl(parsed.serverHost)
        ? DEFAULT_LAUNCHER_CMS.serverHost
        : parsed.serverHost;
    return {
      ...DEFAULT_LAUNCHER_CMS,
      ...parsed,
      serverHost: safeServerHost,
      feedItems:
        Array.isArray(parsed.feedItems) && parsed.feedItems.length > 0
          ? parsed.feedItems
          : DEFAULT_LAUNCHER_CMS.feedItems,
      notifications: Array.isArray(parsed.notifications)
        ? parsed.notifications
        : DEFAULT_LAUNCHER_CMS.notifications,
    };
  } catch {
    return DEFAULT_LAUNCHER_CMS;
  }
}

const GITHUB_CMS_RAW_URL =
  "https://raw.githubusercontent.com/hakewgming/Launcher_DFive/main/public/launcher-cms.json";

export async function fetchLiveLauncherCms(
  adminBaseUrl: string
): Promise<LauncherCmsConfig | null> {
  const base = adminBaseUrl.replace(/\/$/, "");
  const controller = new AbortController();
  const timer = window.setTimeout(() => controller.abort(), 3500);
  try {
    const resp = await fetch(
      `${base}/api/public/launcher-content?t=${Date.now()}`,
      {
        signal: controller.signal,
        cache: "no-store",
      }
    );
    if (!resp.ok) return null;
    const data = (await resp.json()) as Partial<LauncherCmsConfig>;
    return normalizeCms(data, base);
  } catch {
    return null;
  } finally {
    window.clearTimeout(timer);
  }
}

export async function fetchGithubLauncherCms(): Promise<LauncherCmsConfig | null> {
  const controller = new AbortController();
  const timer = window.setTimeout(() => controller.abort(), 5000);
  try {
    const resp = await fetch(`${GITHUB_CMS_RAW_URL}?t=${Date.now()}`, {
      signal: controller.signal,
      cache: "no-store",
    });
    if (!resp.ok) return null;
    const data = (await resp.json()) as Partial<LauncherCmsConfig>;
    const hostBase = data.serverHost
      ? `http://${data.serverHost}:40120`
      : "http://127.0.0.1:40120";
    return normalizeCms(data, hostBase);
  } catch {
    return null;
  } finally {
    window.clearTimeout(timer);
  }
}

/**
 * Fetches CMS from GitHub Raw HTTPS (works for all public players on the internet)
 * and optionally local DFive Admin (for instant local VPS preview), returning the newest one.
 */
export async function fetchBestLauncherCms(
  adminBaseUrl: string
): Promise<LauncherCmsConfig | null> {
  const [ghCms, localCms] = await Promise.all([
    fetchGithubLauncherCms(),
    fetchLiveLauncherCms(adminBaseUrl),
  ]);

  let best: LauncherCmsConfig | null = null;
  if (ghCms && localCms) {
    best =
      (localCms.updatedAt ?? 0) >= (ghCms.updatedAt ?? 0) ? localCms : ghCms;
  } else {
    best = localCms ?? ghCms;
  }

  if (best) {
    try {
      window.localStorage.setItem(CMS_CACHE_KEY, JSON.stringify(best));
    } catch {
      // ignore storage quota errors
    }
  }
  return best;
}

import {
  HERO_FEED_ITEMS,
  INITIAL_NOTIFICATIONS,
  LAUNCHER_CONFIG,
} from "@/config/launcher.config";
import type { HeroFeedItem, NotificationItem } from "@/types/launcher";

export interface LauncherCmsConfig {
  brandName: string;
  fullName: string;
  serverName: string;
  serverHost: string;
  serverPort: number;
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
  feedItems: HeroFeedItem[];
  notifications: NotificationItem[];
  updatedAt?: number;
}

const CMS_CACHE_KEY = "dfive_launcher_cms_cache_v1";

export const DEFAULT_LAUNCHER_CMS: LauncherCmsConfig = {
  brandName: LAUNCHER_CONFIG.brandName,
  fullName: LAUNCHER_CONFIG.fullName,
  serverName: LAUNCHER_CONFIG.mainServer.name,
  serverHost: LAUNCHER_CONFIG.mainServer.host,
  serverPort: LAUNCHER_CONFIG.mainServer.port,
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
  feedItems: HERO_FEED_ITEMS,
  notifications: INITIAL_NOTIFICATIONS,
  updatedAt: 0,
};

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
    return {
      ...DEFAULT_LAUNCHER_CMS,
      ...parsed,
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

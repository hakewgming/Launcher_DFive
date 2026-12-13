export type Language = "vi" | "en";

export type NavTab = "home" | "updates" | "settings";

export interface LauncherSettings {
  gtaPath: string;
  clientPath: string;
  launchArgs: string;
  language: Language;
  discordRpcEnabled: boolean;
  updaterMode: "github" | "cdn";
  updaterUrl: string;
  autoUpdateOnPlay: boolean;
}

export interface ServerStatus {
  online: boolean;
  players: number;
  maxPlayers: number;
  ping: number;
  hostname: string;
  mapname: string;
  isDemoFallback?: boolean;
}

export interface UserProfile {
  id: string;
  username: string;
  displayName: string;
  role: string;
  avatarUrl?: string;
  token: string;
  isDemo?: boolean;
}

export interface UpdateProgress {
  stage: "idle" | "checking" | "downloading" | "verifying" | "done" | "error";
  progress: number;
  message: string;
  currentFile?: string | null;
}

export interface HeroFeedItem {
  id: string;
  category: "server" | "update" | "event";
  badgeVi: string;
  badgeEn: string;
  titleVi: string;
  titleEn: string;
  subtitleVi: string;
  subtitleEn: string;
  descriptionVi: string;
  descriptionEn: string;
  date: string;
  version?: string;
  artwork: string;
  highlightsVi: string[];
  highlightsEn: string[];
}

export interface NotificationItem {
  id: string;
  titleVi: string;
  titleEn: string;
  time: string;
  unread: boolean;
}

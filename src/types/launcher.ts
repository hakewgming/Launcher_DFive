export type Language = "vi" | "en";

export type NavTab = "home" | "server" | "updates" | "settings";

export interface LauncherSettings {
  gtaPath: string;
  clientPath: string;
  fxServerPath: string;
  serverHost: string;
  serverPort: number;
  authApiUrl: string;
  launchArgs: string;
  language: Language;
  discordRpcEnabled: boolean;
  updaterMode: "github" | "cdn";
  updaterUrl: string;
  autoUpdateOnPlay: boolean;
  serverLicenseKey: string;
  mysqlConnectionString: string;
}

export interface ServerStatus {
  online: boolean;
  players: number;
  maxPlayers: number;
  ping: number;
  hostname: string;
  mapname: string;
}

export interface UserProfile {
  id: string;
  username: string;
  displayName: string;
  role: string;
  avatarUrl?: string;
  token: string;
}

export interface UpdateProgress {
  stage: "idle" | "checking" | "downloading" | "verifying" | "done" | "error";
  progress: number;
  message: string;
  currentFile?: string | null;
}

export interface FxServerStatusInfo {
  serverDir: string;
  runtimeInstalled: boolean;
  configExists: boolean;
  running: boolean;
  installedResources: string[];
  detectedFramework: string | null;
}

export interface FxInstallProgress {
  stage: string;
  progress: number;
  message: string;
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

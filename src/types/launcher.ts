export type Language = "vi" | "en";

export type NavTab = "home" | "updates" | "settings";

export type WindowDisplayMode = "fullscreen" | "windowed";

/** Public Player Launcher settings (no sensitive/admin fields) */
export interface LauncherSettings {
  gtaPath: string;
  clientPath: string;
  launchArgs: string;
  language: Language;
  discordRpcEnabled: boolean;
  autoUpdateOnPlay: boolean;
  windowMode?: WindowDisplayMode;
  bgmVolume?: number;
  bgmMuted?: boolean;
  skipIntro?: boolean;
  minimizeToTrayOnPlay?: boolean;
}

export interface MaintenanceBanner {
  active: boolean;
  level: "info" | "warning" | "danger";
  titleVi: string;
  titleEn: string;
  messageVi: string;
  messageEn: string;
}

export interface DynamicNewsPayload {
  version?: number;
  updatedAt?: string;
  maintenanceBanner?: MaintenanceBanner | null;
  items?: HeroFeedItem[];
}

/** Private Admin FXServer & DFive Admin settings (only inside DFive FXServer Manager app) */
export interface AdminConfig {
  fxServerPath: string;
  activeBasePath: string;
  onesync: string;
  serverName: string;
  serverHost: string;
  serverPort: number;
  webPort: number;
  fxserverArtifactUrl: string;
  authApiUrl: string;
  updaterMode: "github" | "cdn";
  updaterUrl: string;
  gitSourceRepo: string;
  githubToken: string;
  serverLicenseKey: string;
  mysqlConnectionString: string;
  language: Language;
  setupCompleted: boolean;
  adminUsername: string;
  adminPasswordHash: string;
}

export interface PopularRecipe {
  name: string;
  author: string;
  version: string;
  description: string;
  url: string;
  tags: string[];
  game: string;
}

export interface ParsedRecipeSummary {
  engine: number;
  onesync: string;
  name: string;
  version: string;
  author: string;
  description: string;
  taskCount: number;
  needsDatabase: boolean;
  variables: Record<string, string>;
  taskPreviews: string[];
}

export interface DeploymentLocation {
  deploymentId: string;
  basePath: string;
}

export interface RecipeProgressPayload {
  step: number;
  total: number;
  percent: number;
  action: string;
  detail: string;
  status: "running" | "done" | "error";
}

export interface RecipeDeployResult {
  basePath: string;
  deploymentId: string;
  onesync: string;
  resourcesCount: number;
  message: string;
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

export interface ResourceEntry {
  name: string;
  state: string;
}

export interface FxServerStatusInfo {
  serverDir: string;
  runtimeInstalled: boolean;
  configExists: boolean;
  running: boolean;
  installedResources: string[];
  resources?: ResourceEntry[];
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

export type AntiCheatLevel = "INFO" | "WARN" | "ALERT" | "CRITICAL";

export type AntiCheatCategory =
  | "INTEGRITY"
  | "PROCESS"
  | "MEMORY"
  | "NETWORK"
  | "EXPLOIT"
  | "SYSTEM";

export interface AntiCheatLogEntry {
  id: number;
  timestamp: string;
  level: AntiCheatLevel;
  category: AntiCheatCategory;
  message: string;
  details?: string | null;
}

export interface AntiCheatScanResult {
  passed: boolean;
  blocked: boolean;
  findingsCount: number;
  criticalCount: number;
  summary: string;
  clientHash?: string | null;
}

import type { HeroFeedItem, NotificationItem } from "@/types/launcher";

/**
 * Central configuration for DFive Launcher.
 * Edit these values to point to your own FXServer/VMP server, Auth API, CDN, and Discord App.
 */
export const LAUNCHER_CONFIG = {
  brandName: "DFive",
  fullName: "DFive Launcher",
  version: "1.0.0",

  /** Main Direct Connect server (no public server browser) */
  mainServer: {
    name: "DFive Roleplay • Season 2",
    host: "127.0.0.1", // Change to your server IP or domain (e.g. play.dfive.vn)
    port: 30120,
    protocol: "dfive" as "dfive" | "vmp", // Matches LINK_PROTOCOL in v-mp/vmp LauncherConfig.h
    demoFallbackPlayers: 142,
    demoFallbackMaxPlayers: 200,
    demoFallbackPing: 18,
  },

  /**
   * Custom Backend Auth API (Username / Password).
   * Leave empty ("") to enable built-in Demo Login mode until your backend is live.
   * Expected endpoint: POST `${baseUrl}/auth/login` -> { token, user: { id, username, displayName, role, avatarUrl } }
   */
  authApi: {
    baseUrl: "", // Example: "https://api.dfive.vn/v1"
    loginPath: "/auth/login",
    mePath: "/auth/me",
  },

  /** Default updater endpoints (switchable in Quick Settings) */
  updater: {
    defaultMode: "github" as "github" | "cdn",
    githubReleasesUrl:
      "https://api.github.com/repos/hakewgming/Launcher_DFive/releases/latest",
    cdnManifestUrl: "https://cdn.dfive.vn/updates/manifest.json",
  },

  /** Discord Rich Presence Application ID (create at https://discord.com/developers/applications) */
  discord: {
    appId: "YOUR_DISCORD_APP_ID",
  },

  /** External community links */
  links: {
    discord: "https://discord.gg/dfive",
    website: "https://dfive.vn",
    rules: "https://dfive.vn/rules",
  },
};

export const HERO_FEED_ITEMS: HeroFeedItem[] = [
  {
    id: "main-server",
    category: "server",
    badgeVi: "SERVER CHÍNH",
    badgeEn: "MAIN SERVER",
    titleVi: "DFive Roleplay • Season 2",
    titleEn: "DFive Roleplay • Season 2",
    subtitleVi: "Los Santos • Direct Connect",
    subtitleEn: "Los Santos • Direct Connect",
    descriptionVi:
      "Trải nghiệm thành phố nhập vai thế hệ mới trên nền tảng VMP tùy biến. Tối ưu FPS mượt mà, đồng bộ tự động và kết nối thẳng chỉ với một cú nhấp.",
    descriptionEn:
      "Experience next-gen roleplay built on a customized VMP framework. Smooth FPS optimization, automatic updates, and one-click direct connect.",
    date: "LIVE",
    artwork: "/artworks/hero-main.jpg",
    highlightsVi: [
      "Kết nối trực tiếp ổn định, không cần tìm qua danh sách server công cộng",
      "Hệ thống kinh tế, nghề nghiệp và băng đảng cân bằng cho Season 2",
      "Đồng bộ tài nguyên & tự động cập nhật client ngay trên Launcher",
    ],
    highlightsEn: [
      "Direct connect to the main server without public browser clutter",
      "Rebalanced economy, jobs, and faction systems for Season 2",
      "Automatic client synchronization directly inside the launcher",
    ],
  },
  {
    id: "patch-2-4",
    category: "update",
    badgeVi: "BẢN CẬP NHẬT MỚI",
    badgeEn: "NEW UPDATE",
    titleVi: "Underground Tuning v2.4",
    titleEn: "Underground Tuning v2.4",
    subtitleVi: "Gara độ xe & tối ưu Shader",
    subtitleEn: "Custom Garage & Shader Pack",
    descriptionVi:
      "Bổ sung 18 mẫu xe JDM độ thân rộng, hệ thống tinh chỉnh ECU thời gian thực và cải thiện hiệu năng dựng hình ban đêm giúp tăng thêm 15% FPS.",
    descriptionEn:
      "Adds 18 widebody JDM vehicles, real-time ECU tuning, and night-time rendering improvements boosting FPS by up to 15%.",
    date: "12/12/2026",
    version: "v2.4.0",
    artwork: "/artworks/hero-update.jpg",
    highlightsVi: [
      "18 mẫu xe độ mới với âm thanh động cơ tùy chỉnh riêng",
      "Hệ thống Gara ngầm mới tại khu công nghiệp Cypress Flats",
      "Giảm dung lượng cache server xuống 30% giúp vào game nhanh hơn",
    ],
    highlightsEn: [
      "18 new custom-tuned vehicles with bespoke engine audio",
      "New underground tuning bay in Cypress Flats",
      "30% smaller server cache footprint for faster loading times",
    ],
  },
  {
    id: "coastal-rush",
    category: "event",
    badgeVi: "SỰ KIỆN TUẦN",
    badgeEn: "WEEKLY EVENT",
    titleVi: "Coastal Sunset Grand Prix",
    titleEn: "Coastal Sunset Grand Prix",
    subtitleVi: "Giải đua cao tốc ven biển",
    subtitleEn: "Pacific Coast Highway Race",
    descriptionVi:
      "Tham gia giải đua đường trường dọc tuyến đường biển phía Tây vào 20:00 Thứ Bảy tuần này. Tổng giải thưởng tiền mặt in-game và siêu xe phiên bản giới hạn.",
    descriptionEn:
      "Join the coastal highway championship this Saturday at 20:00. Compete for in-game cash prizes and a limited-edition hypercar.",
    date: "14/12/2026",
    artwork: "/artworks/hero-event.jpg",
    highlightsVi: [
      "Mở đăng ký trực tiếp tại sảnh chính lúc 19:30",
      "Cấm sử dụng Nitro nâng cấp trái phép — hệ thống tự kiểm duyệt",
      "Top 3 nhận huy hiệu Discord & skin xe độc quyền Season 2",
    ],
    highlightsEn: [
      "Registration opens at the main plaza at 19:30",
      "Fair-play telemetry checks enabled automatically",
      "Top 3 racers receive exclusive Discord badges & Season 2 livery",
    ],
  },
];

export const INITIAL_NOTIFICATIONS: NotificationItem[] = [
  {
    id: "n1",
    titleVi: "Bản cập nhật Underground Tuning v2.4 đã sẵn sàng tải xuống",
    titleEn: "Underground Tuning v2.4 update is ready to download",
    time: "10m",
    unread: true,
  },
  {
    id: "n2",
    titleVi: "Server DFive Roleplay đang hoạt động ổn định (Ping 18ms)",
    titleEn: "DFive Roleplay server is online and healthy (18ms)",
    time: "1h",
    unread: true,
  },
  {
    id: "n3",
    titleVi: "Mở đăng ký giải đua Coastal Sunset Grand Prix cuối tuần này",
    titleEn: "Coastal Sunset Grand Prix registration is now open",
    time: "4h",
    unread: false,
  },
];

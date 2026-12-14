use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CmsHeroFeedItem {
    pub id: String,
    pub category: String, // "server" | "update" | "event"
    pub badge_vi: String,
    pub badge_en: String,
    pub title_vi: String,
    pub title_en: String,
    pub subtitle_vi: String,
    pub subtitle_en: String,
    pub description_vi: String,
    pub description_en: String,
    pub date: String,
    #[serde(default)]
    pub version: Option<String>,
    pub artwork: String,
    #[serde(default)]
    pub highlights_vi: Vec<String>,
    #[serde(default)]
    pub highlights_en: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CmsNotificationItem {
    pub id: String,
    pub title_vi: String,
    pub title_en: String,
    pub time: String,
    #[serde(default = "default_true")]
    pub unread: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherCmsConfig {
    pub brand_name: String,
    pub full_name: String,
    pub server_name: String,
    pub server_host: String,
    pub server_port: u16,
    pub max_players: u32,
    pub icon_logo_url: String,
    pub wordmark_logo_url: String,
    pub splash_background_url: String,
    pub play_button_text_vi: String,
    pub play_button_text_en: String,
    pub discord_url: String,
    pub website_url: String,
    pub rules_url: String,
    #[serde(default)]
    pub maintenance_mode: bool,
    #[serde(default)]
    pub maintenance_message_vi: String,
    #[serde(default)]
    pub maintenance_message_en: String,
    pub feed_items: Vec<CmsHeroFeedItem>,
    pub notifications: Vec<CmsNotificationItem>,
    #[serde(default)]
    pub updated_at: u64,
}

impl Default for LauncherCmsConfig {
    fn default() -> Self {
        Self {
            brand_name: "DFive".to_string(),
            full_name: "DFive Launcher".to_string(),
            server_name: "Dual Fate Roleplay • DFive".to_string(),
            server_host: "127.0.0.1".to_string(),
            server_port: 30120,
            max_players: 200,
            icon_logo_url: "/brand/dfive-icon.png".to_string(),
            wordmark_logo_url: "/brand/dfive-wordmark.png".to_string(),
            splash_background_url: "/artworks/hero-main.jpg".to_string(),
            play_button_text_vi: "CHƠI NGAY".to_string(),
            play_button_text_en: "PLAY NOW".to_string(),
            discord_url: "https://discord.gg/dfive".to_string(),
            website_url: "https://dfive.vn".to_string(),
            rules_url: "https://dfive.vn/rules".to_string(),
            maintenance_mode: false,
            maintenance_message_vi:
                "Server đang bảo trì định kỳ. Vui lòng quay lại sau ít phút!".to_string(),
            maintenance_message_en:
                "Server is currently under maintenance. Please check back shortly!".to_string(),
            feed_items: vec![
                CmsHeroFeedItem {
                    id: "main-server".to_string(),
                    category: "server".to_string(),
                    badge_vi: "SERVER CHÍNH".to_string(),
                    badge_en: "MAIN SERVER".to_string(),
                    title_vi: "Dual Fate Roleplay • Season 2".to_string(),
                    title_en: "Dual Fate Roleplay • Season 2".to_string(),
                    subtitle_vi: "DFive • Los Santos • Direct Connect".to_string(),
                    subtitle_en: "DFive • Los Santos • Direct Connect".to_string(),
                    description_vi: "Trải nghiệm thành phố nhập vai thế hệ mới trên nền tảng DFive độc quyền. Tối ưu FPS mượt mà, đồng bộ tự động và kết nối thẳng chỉ với một cú nhấp.".to_string(),
                    description_en: "Experience next-gen roleplay built on the exclusive DFive platform. Smooth FPS optimization, automatic updates, and one-click direct connect.".to_string(),
                    date: "LIVE".to_string(),
                    version: None,
                    artwork: "/artworks/hero-main.jpg".to_string(),
                    highlights_vi: vec![
                        "Kết nối trực tiếp ổn định, không cần tìm qua danh sách server công cộng".to_string(),
                        "Hệ thống kinh tế, nghề nghiệp và băng đảng cân bằng cho Season 2".to_string(),
                        "Đồng bộ tài nguyên & tự động cập nhật client ngay trên DFive Launcher".to_string(),
                    ],
                    highlights_en: vec![
                        "Direct connect to the main server without public browser clutter".to_string(),
                        "Rebalanced economy, jobs, and faction systems for Season 2".to_string(),
                        "Automatic client synchronization directly inside DFive Launcher".to_string(),
                    ],
                },
                CmsHeroFeedItem {
                    id: "patch-2-4".to_string(),
                    category: "update".to_string(),
                    badge_vi: "BẢN CẬP NHẬT MỚI".to_string(),
                    badge_en: "NEW UPDATE".to_string(),
                    title_vi: "Underground Tuning v2.4".to_string(),
                    title_en: "Underground Tuning v2.4".to_string(),
                    subtitle_vi: "Gara độ xe & tối ưu Shader".to_string(),
                    subtitle_en: "Custom Garage & Shader Pack".to_string(),
                    description_vi: "Bổ sung 18 mẫu xe JDM độ thân rộng, hệ thống tinh chỉnh ECU thời gian thực và cải thiện hiệu năng dựng hình ban đêm giúp tăng thêm 15% FPS.".to_string(),
                    description_en: "Adds 18 widebody JDM vehicles, real-time ECU tuning, and night-time rendering improvements boosting FPS by up to 15%.".to_string(),
                    date: "12/12/2026".to_string(),
                    version: Some("v2.4.0".to_string()),
                    artwork: "/artworks/hero-update.jpg".to_string(),
                    highlights_vi: vec![
                        "18 mẫu xe độ mới với âm thanh động cơ tùy chỉnh riêng".to_string(),
                        "Hệ thống Gara ngầm mới tại khu công nghiệp Cypress Flats".to_string(),
                        "Giảm dung lượng cache server xuống 30% giúp vào game nhanh hơn".to_string(),
                    ],
                    highlights_en: vec![
                        "18 new custom-tuned vehicles with bespoke engine audio".to_string(),
                        "New underground tuning bay in Cypress Flats".to_string(),
                        "30% smaller server cache footprint for faster loading times".to_string(),
                    ],
                },
                CmsHeroFeedItem {
                    id: "coastal-rush".to_string(),
                    category: "event".to_string(),
                    badge_vi: "SỰ KIỆN TUẦN".to_string(),
                    badge_en: "WEEKLY EVENT".to_string(),
                    title_vi: "Coastal Sunset Grand Prix".to_string(),
                    title_en: "Coastal Sunset Grand Prix".to_string(),
                    subtitle_vi: "Giải đua cao tốc ven biển".to_string(),
                    subtitle_en: "Pacific Coast Highway Race".to_string(),
                    description_vi: "Tham gia giải đua đường trường dọc tuyến đường biển phía Tây vào 20:00 Thứ Bảy tuần này. Tổng giải thưởng tiền mặt in-game và siêu xe phiên bản giới hạn.".to_string(),
                    description_en: "Join the coastal highway championship this Saturday at 20:00. Compete for in-game cash prizes and a limited-edition hypercar.".to_string(),
                    date: "14/12/2026".to_string(),
                    version: None,
                    artwork: "/artworks/hero-event.jpg".to_string(),
                    highlights_vi: vec![
                        "Mở đăng ký trực tiếp tại sảnh chính lúc 19:30".to_string(),
                        "Cấm sử dụng Nitro nâng cấp trái phép — hệ thống tự kiểm duyệt".to_string(),
                        "Top 3 nhận huy hiệu Discord & skin xe độc quyền Season 2".to_string(),
                    ],
                    highlights_en: vec![
                        "Registration opens at the main plaza at 19:30".to_string(),
                        "Fair-play telemetry checks enabled automatically".to_string(),
                        "Top 3 racers receive exclusive Discord badges & Season 2 livery".to_string(),
                    ],
                },
            ],
            notifications: vec![
                CmsNotificationItem {
                    id: "n1".to_string(),
                    title_vi: "Bản cập nhật Underground Tuning v2.4 đã sẵn sàng tải xuống".to_string(),
                    title_en: "Underground Tuning v2.4 update is ready to download".to_string(),
                    time: "10m".to_string(),
                    unread: true,
                },
                CmsNotificationItem {
                    id: "n2".to_string(),
                    title_vi: "Server DFive Roleplay đang hoạt động ổn định".to_string(),
                    title_en: "DFive Roleplay server is online and healthy".to_string(),
                    time: "1h".to_string(),
                    unread: true,
                },
            ],
            updated_at: now_unix(),
        }
    }
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn cms_root_dir() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("DFive")
}

fn cms_file_path() -> PathBuf {
    cms_root_dir().join("launcher-cms.json")
}

fn cms_media_dir() -> PathBuf {
    cms_root_dir().join("launcher-media")
}

pub fn read_launcher_cms_sync() -> LauncherCmsConfig {
    let path = cms_file_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(cfg) = serde_json::from_str::<LauncherCmsConfig>(&raw) {
            return cfg;
        }
    }
    LauncherCmsConfig::default()
}

pub fn save_launcher_cms_sync(mut cfg: LauncherCmsConfig) -> Result<LauncherCmsConfig, String> {
    cfg.updated_at = now_unix();
    let path = cms_file_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(&cfg).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(cfg)
}

pub fn reset_launcher_cms_sync() -> Result<LauncherCmsConfig, String> {
    save_launcher_cms_sync(LauncherCmsConfig::default())
}

fn decode_base64_str(input: &str) -> Result<Vec<u8>, String> {
    // Strip optional data URI prefix (e.g. "data:image/png;base64,...")
    let b64 = match input.find(',') {
        Some(idx) if input[..idx].contains("base64") => &input[idx + 1..],
        _ => input,
    };
    let mut out = Vec::with_capacity(b64.len() * 3 / 4);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;

    for byte in b64.bytes() {
        let val = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' | b'\r' | b'\n' | b' ' | b'\t' => continue,
            _ => return Err("Dữ liệu ảnh base64 không hợp lệ.".to_string()),
        };
        buf = (buf << 6) | (val as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    Ok(out)
}

pub fn save_media_base64(filename: &str, data_base64: &str) -> Result<String, String> {
    let bytes = decode_base64_str(data_base64)?;
    if bytes.is_empty() {
        return Err("File ảnh trống.".to_string());
    }
    if bytes.len() > 15 * 1024 * 1024 {
        return Err("Kích thước ảnh tối đa là 15 MB.".to_string());
    }

    let ext = filename
        .rsplit('.')
        .next()
        .unwrap_or("png")
        .to_lowercase();
    let safe_ext = match ext.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg" => ext,
        _ => "png".to_string(),
    };

    let stem: String = filename
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("asset")
        .split('.')
        .next()
        .unwrap_or("asset")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(32)
        .collect();
    let safe_stem = if stem.is_empty() {
        "img".to_string()
    } else {
        stem
    };

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let final_name = format!("{safe_stem}_{unique}.{safe_ext}");

    let dir = cms_media_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    fs::write(dir.join(&final_name), &bytes).map_err(|e| e.to_string())?;

    Ok(format!("/api/public/media/{final_name}"))
}

pub fn read_media_file(filename: &str) -> Option<(Vec<u8>, &'static str)> {
    // Strict path traversal protection
    if filename.is_empty()
        || filename.contains("..")
        || filename.contains('/')
        || filename.contains('\\')
    {
        return None;
    }
    let path = cms_media_dir().join(filename);
    let bytes = fs::read(&path).ok()?;
    let ext = filename.rsplit('.').next().unwrap_or("").to_lowercase();
    let mime = match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        _ => "application/octet-stream",
    };
    Some((bytes, mime))
}

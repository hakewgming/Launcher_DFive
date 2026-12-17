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
pub struct CmsDiscordRpcConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub app_id: String,
    #[serde(default)]
    pub details: String,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub large_image_key: String,
    #[serde(default)]
    pub large_image_text: String,
    #[serde(default)]
    pub small_image_key: String,
    #[serde(default)]
    pub small_image_text: String,
    #[serde(default)]
    pub button1_label: String,
    #[serde(default)]
    pub button1_url: String,
    #[serde(default)]
    pub button2_label: String,
    #[serde(default)]
    pub button2_url: String,
}

impl Default for CmsDiscordRpcConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            app_id: String::new(),
            details: "{serverName}".to_string(),
            state: "{players}/{maxPlayers} đang chơi • DFive Launcher".to_string(),
            large_image_key: "dfive_logo".to_string(),
            large_image_text: "Dual Fate Roleplay • DFive".to_string(),
            small_image_key: String::new(),
            small_image_text: "DFive Launcher".to_string(),
            button1_label: "Tham gia Discord".to_string(),
            button1_url: "https://discord.gg/dfive".to_string(),
            button2_label: "Trang chủ".to_string(),
            button2_url: "https://dfive.vn".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherCmsConfig {
    pub brand_name: String,
    pub full_name: String,
    pub server_name: String,
    pub server_host: String,
    pub server_port: u16,
    #[serde(default)]
    pub auth_api_url: String,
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
    #[serde(default)]
    pub discord_rpc: CmsDiscordRpcConfig,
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
            server_host: "play.aststudio.online".to_string(),
            server_port: 30120,
            auth_api_url: "https://auth.aststudio.online".to_string(),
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
            discord_rpc: CmsDiscordRpcConfig::default(),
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

fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((bytes.len() + 2) / 3 * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

async fn github_upsert_file(
    client: &reqwest::Client,
    repo: &str,
    path: &str,
    content_bytes: &[u8],
    commit_msg: &str,
    token: &str,
) -> Result<(), String> {
    let url = format!("https://api.github.com/repos/{repo}/contents/{path}");

    // 1. Check if file exists to get current SHA
    let mut existing_sha: Option<String> = None;
    if let Ok(resp) = client
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(val) = resp.json::<serde_json::Value>().await {
                existing_sha = val.get("sha").and_then(|v| v.as_str()).map(|s| s.to_string());
            }
        }
    }

    // 2. PUT updated content with [skip ci] so Windows .exe workflow isn't retriggered
    let mut body = serde_json::json!({
        "message": commit_msg,
        "content": encode_base64(content_bytes),
        "branch": "main",
    });
    if let Some(sha) = existing_sha {
        body["sha"] = serde_json::Value::String(sha);
    }

    let put_resp = client
        .put(&url)
        .header("Accept", "application/vnd.github+json")
        .header("Authorization", format!("Bearer {token}"))
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Lỗi kết nối GitHub API khi đẩy {path}: {e}"))?;

    if !put_resp.status().is_success() {
        let status = put_resp.status();
        let err_text = put_resp.text().await.unwrap_or_default();
        return Err(format!(
            "GitHub API trả về HTTP {status} khi cập nhật {path}: {err_text}"
        ));
    }
    Ok(())
}

async fn maybe_upload_local_media_to_github(
    client: &reqwest::Client,
    repo: &str,
    token: &str,
    url: &str,
) -> Result<String, String> {
    if let Some(fname) = url.strip_prefix("/api/public/media/") {
        if let Some((bytes, _mime)) = read_media_file(fname) {
            let gh_path = format!("public/cms-media/{fname}");
            github_upsert_file(
                client,
                repo,
                &gh_path,
                &bytes,
                &format!("chore(cms): upload media {fname} [skip ci]"),
                token,
            )
            .await?;
            return Ok(format!(
                "https://raw.githubusercontent.com/{repo}/main/{gh_path}"
            ));
        }
    }
    Ok(url.to_string())
}

/// Publishes `LauncherCmsConfig` (and any locally uploaded `/api/public/media/*` images)
/// to `public/launcher-cms.json` on GitHub so all Public `DFive Launcher` clients on the
/// internet immediately receive the latest VPS IP, Port, Logos, Wallpapers, News & Maintenance state.
pub async fn publish_cms_to_github(
    cfg: &LauncherCmsConfig,
    repo: &str,
    token: &str,
) -> Result<LauncherCmsConfig, String> {
    let tok = token.trim();
    if tok.is_empty() {
        return Err(
            "Chưa có GitHub Token! Hãy nhập GitHub Token (quyền repo / Contents: Read & Write) vào tab 'Bảo mật' của DFive FXServer Manager trước."
                .to_string(),
        );
    }

    let client = reqwest::Client::builder()
        .user_agent("DFive-Admin-CMS/1.0")
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;

    let mut published = cfg.clone();
    published.updated_at = now_unix();

    // Rewrite & upload any locally uploaded media files so players on the internet load them via HTTPS
    published.icon_logo_url =
        maybe_upload_local_media_to_github(&client, repo, tok, &published.icon_logo_url).await?;
    published.wordmark_logo_url =
        maybe_upload_local_media_to_github(&client, repo, tok, &published.wordmark_logo_url)
            .await?;
    published.splash_background_url =
        maybe_upload_local_media_to_github(&client, repo, tok, &published.splash_background_url)
            .await?;
    for item in &mut published.feed_items {
        item.artwork =
            maybe_upload_local_media_to_github(&client, repo, tok, &item.artwork).await?;
    }

    let json = serde_json::to_string_pretty(&published).map_err(|e| e.to_string())?;
    github_upsert_file(
        &client,
        repo,
        "public/launcher-cms.json",
        json.as_bytes(),
        "chore(cms): update launcher-cms.json from DFive Admin [skip ci]",
        tok,
    )
    .await?;

    // Save the updated config (with HTTPS media URLs) locally too
    let _ = save_launcher_cms_sync(published.clone());
    Ok(published)
}

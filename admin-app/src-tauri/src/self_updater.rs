use crate::admin_config::read_admin_config_sync;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};

const BUILD_SHA: Option<&str> = option_env!("DFIVE_BUILD_SHA");
const LOOP_COOLDOWN_SECS: u64 = 600;
static LAST_CHECKED_SHA: OnceLock<Mutex<String>> = OnceLock::new();

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelfUpdateCheckResult {
    pub update_available: bool,
    pub current_sha: String,
    pub latest_sha: String,
    pub building_sha: Option<String>,
    pub version: String,
    pub download_url: String,
    pub api_asset_url: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelfUpdateProgress {
    pub stage: String, // "downloading" | "installing" | "error"
    pub progress: f64,
    pub message: String,
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    body: Option<String>,
    assets: Vec<GhAsset>,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    url: String,
    browser_download_url: String,
    updated_at: String,
}

#[derive(Debug, Deserialize)]
struct BuildMeta {
    sha: String,
    version: Option<String>,
    #[serde(rename = "setupAsset")]
    setup_asset: Option<String>,
}

fn short_sha(s: &str) -> String {
    s.trim().chars().take(7).collect()
}

fn default_setup_asset_for_tag(release_tag: &str) -> &'static str {
    if release_tag.to_lowercase().contains("admin") {
        "DFive.FXServer.Manager_1.0.0_x64-setup.exe"
    } else {
        "DFive_1.0.0_x64-setup.exe"
    }
}

fn resolve_token(passed: Option<String>) -> Option<String> {
    if let Some(t) = passed {
        let trimmed = t.trim().to_string();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }
    let cfg = read_admin_config_sync();
    let cfg_tok = cfg.github_token.trim().to_string();
    if !cfg_tok.is_empty() {
        return Some(cfg_tok);
    }
    None
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn append_cache_bust(url: &str, ts: u64) -> String {
    if url.contains('?') {
        format!("{url}&t={ts}")
    } else {
        format!("{url}?t={ts}")
    }
}

fn attempt_marker_path() -> PathBuf {
    std::env::temp_dir()
        .join("DFiveSelfUpdate")
        .join("last_attempt_admin.txt")
}

fn set_last_checked_sha(sha: &str) {
    let lock = LAST_CHECKED_SHA.get_or_init(|| Mutex::new(String::new()));
    if let Ok(mut guard) = lock.lock() {
        *guard = sha.to_string();
    }
}

fn get_last_checked_sha() -> String {
    LAST_CHECKED_SHA
        .get()
        .and_then(|m| m.lock().ok().map(|g| g.clone()))
        .unwrap_or_default()
}

fn record_update_attempt(sha: &str) {
    if sha.trim().is_empty() {
        return;
    }
    let marker = attempt_marker_path();
    if let Some(parent) = marker.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let payload = format!("{}|{}", sha.trim(), now_unix());
    let _ = fs::write(marker, payload);
}

fn clear_update_attempt() {
    let _ = fs::remove_file(attempt_marker_path());
}

fn is_recently_attempted(sha: &str) -> bool {
    if sha.trim().is_empty() {
        return false;
    }
    let Ok(raw) = fs::read_to_string(attempt_marker_path()) else {
        return false;
    };
    let mut parts = raw.trim().splitn(2, '|');
    let recorded_sha = parts.next().unwrap_or("").trim();
    let recorded_ts = parts
        .next()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .unwrap_or(0);
    if !recorded_sha.eq_ignore_ascii_case(sha.trim()) {
        return false;
    }
    now_unix().saturating_sub(recorded_ts) < LOOP_COOLDOWN_SECS
}

#[tauri::command]
pub async fn check_app_self_update(
    repo: String,
    release_tag: String,
    github_token: Option<String>,
) -> Result<SelfUpdateCheckResult, String> {
    let current_full = BUILD_SHA.unwrap_or("dev").to_string();
    let current = short_sha(&current_full);
    let token = resolve_token(github_token);
    let ts = now_unix();

    let client = reqwest::Client::builder()
        .user_agent("DFive-SelfUpdater/1.3")
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;

    // 1. Primary (Zero API rate-limit!): fetch build-meta.json directly from GitHub Releases CDN
    let direct_meta_url = format!(
        "https://github.com/{repo}/releases/download/{release_tag}/build-meta.json?t={ts}"
    );
    if let Ok(resp) = client
        .get(&direct_meta_url)
        .header("Cache-Control", "no-cache")
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(raw_text) = resp.text().await {
                let clean_json = raw_text.trim_start_matches('\u{feff}').trim();
                if let Ok(meta) = serde_json::from_str::<BuildMeta>(clean_json) {
                    let latest_sha = short_sha(&meta.sha);
                    let version = meta.version.unwrap_or_else(|| release_tag.clone());
                    let asset_name = meta
                        .setup_asset
                        .unwrap_or_else(|| default_setup_asset_for_tag(&release_tag).to_string());
                    let download_url = format!(
                        "https://github.com/{repo}/releases/download/{release_tag}/{asset_name}"
                    );
                    if !latest_sha.is_empty() && current.eq_ignore_ascii_case(&latest_sha) {
                        clear_update_attempt();
                    }
                    let mut update_available = current != "dev"
                        && !latest_sha.is_empty()
                        && !current.eq_ignore_ascii_case(&latest_sha);
                    let mut notes = String::new();
                    if update_available && is_recently_attempted(&latest_sha) {
                        update_available = false;
                        notes = "Đã thử cập nhật bản này gần đây — tạm dừng tự cập nhật để tránh vòng lặp."
                            .to_string();
                    }
                    if update_available {
                        set_last_checked_sha(&latest_sha);
                    }

                    return Ok(SelfUpdateCheckResult {
                        update_available,
                        current_sha: current,
                        latest_sha,
                        building_sha: None,
                        version,
                        download_url,
                        api_asset_url: String::new(),
                        notes,
                    });
                }
            }
        }
    }

    // 2. Fallback: GitHub Releases REST API (used for private repos with token)
    let api_url = format!("https://api.github.com/repos/{repo}/releases/tags/{release_tag}");
    let mut req = client
        .get(&api_url)
        .header("Accept", "application/vnd.github+json");
    if let Some(ref tok) = token {
        req = req.header("Authorization", format!("Bearer {tok}"));
    }

    let resp = req
        .send()
        .await
        .map_err(|e| format!("Không thể kiểm tra cập nhật GitHub: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("GitHub API trả về HTTP {}", resp.status()));
    }

    let release: GhRelease = resp
        .json()
        .await
        .map_err(|e| format!("Dữ liệu Release không hợp lệ: {e}"))?;

    let mut meta_setup_asset: Option<String> = None;
    let mut latest_sha = String::new();
    let mut version = release.tag_name.clone();

    if let Some(meta_asset) = release.assets.iter().find(|a| a.name == "build-meta.json") {
        let mut meta_req = if let Some(ref tok) = token {
            client
                .get(&meta_asset.url)
                .header("Accept", "application/octet-stream")
                .header("Authorization", format!("Bearer {tok}"))
        } else {
            client.get(&meta_asset.browser_download_url)
        };
        meta_req = meta_req.header("User-Agent", "DFive-SelfUpdater/1.3");

        if let Ok(meta_resp) = meta_req.send().await {
            if meta_resp.status().is_success() {
                if let Ok(raw_text) = meta_resp.text().await {
                    let clean_json = raw_text.trim_start_matches('\u{feff}').trim();
                    if let Ok(meta) = serde_json::from_str::<BuildMeta>(clean_json) {
                        latest_sha = short_sha(&meta.sha);
                        if let Some(v) = meta.version {
                            version = v;
                        }
                        meta_setup_asset = meta.setup_asset;
                    }
                }
            }
        }
    }

    let preferred_name = meta_setup_asset
        .as_deref()
        .unwrap_or_else(|| default_setup_asset_for_tag(&release_tag));

    let setup_asset = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(preferred_name))
        .or_else(|| {
            release
                .assets
                .iter()
                .find(|a| a.name.to_lowercase().ends_with("-setup.exe"))
        })
        .ok_or_else(|| "Không tìm thấy bộ cài *-setup.exe trong Release.".to_string())?;

    if latest_sha.is_empty() {
        latest_sha = short_sha(&setup_asset.updated_at);
    }

    if !latest_sha.is_empty() && current.eq_ignore_ascii_case(&latest_sha) {
        clear_update_attempt();
    }

    let mut update_available =
        current != "dev" && !latest_sha.is_empty() && !current.eq_ignore_ascii_case(&latest_sha);
    let mut notes = release.body.unwrap_or_default();

    if update_available && is_recently_attempted(&latest_sha) {
        update_available = false;
        notes = "Đã thử cập nhật bản này gần đây — tạm dừng tự cập nhật để tránh vòng lặp."
            .to_string();
    }
    if update_available {
        set_last_checked_sha(&latest_sha);
    }

    Ok(SelfUpdateCheckResult {
        update_available,
        current_sha: current,
        latest_sha,
        building_sha: None,
        version,
        download_url: setup_asset.browser_download_url.clone(),
        api_asset_url: setup_asset.url.clone(),
        notes,
    })
}

#[tauri::command]
pub async fn install_app_self_update(
    app: AppHandle,
    download_url: String,
    api_asset_url: String,
    github_token: Option<String>,
) -> Result<String, String> {
    let token = resolve_token(github_token);
    let client = reqwest::Client::builder()
        .user_agent("DFive-SelfUpdater/1.3")
        .build()
        .map_err(|e| e.to_string())?;

    let req = if let Some(ref tok) = token {
        if !api_asset_url.trim().is_empty() {
            client
                .get(&api_asset_url)
                .header("Accept", "application/octet-stream")
                .header("Authorization", format!("Bearer {tok}"))
        } else {
            let busted_url = append_cache_bust(&download_url, now_unix());
            client.get(&busted_url).header("Cache-Control", "no-cache")
        }
    } else {
        let busted_url = append_cache_bust(&download_url, now_unix());
        client.get(&busted_url).header("Cache-Control", "no-cache")
    };

    let _ = app.emit(
        "app-update-progress",
        SelfUpdateProgress {
            stage: "downloading".to_string(),
            progress: 5.0,
            message: "Đang tải bản cập nhật mới từ GitHub...".to_string(),
        },
    );

    let resp = req
        .send()
        .await
        .map_err(|e| format!("Lỗi tải bộ cài cập nhật: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Không thể tải bộ cài (HTTP {})", resp.status()));
    }

    let total = resp.content_length().unwrap_or(0);
    let mut downloaded = 0u64;

    let update_dir = std::env::temp_dir().join("DFiveSelfUpdate");
    fs::create_dir_all(&update_dir).map_err(|e| e.to_string())?;
    let installer_path = update_dir.join("dfive-admin-update-setup.exe");

    let mut file = File::create(&installer_path).map_err(|e| e.to_string())?;
    let mut stream = resp.bytes_stream();

    while let Some(chunk) = stream.next().await {
        let data = chunk.map_err(|e| e.to_string())?;
        file.write_all(&data).map_err(|e| e.to_string())?;
        downloaded += data.len() as u64;
        let pct = if total > 0 {
            5.0 + (downloaded as f64 / total as f64) * 90.0
        } else {
            50.0
        };
        let _ = app.emit(
            "app-update-progress",
            SelfUpdateProgress {
                stage: "downloading".to_string(),
                progress: pct.min(95.0),
                message: format!("Đang tải bản cập nhật ({:.0}%)...", pct.min(95.0)),
            },
        );
    }
    drop(file);

    let target_sha = get_last_checked_sha();
    record_update_attempt(&target_sha);

    let _ = app.emit(
        "app-update-progress",
        SelfUpdateProgress {
            stage: "installing".to_string(),
            progress: 100.0,
            message: "Đang cập nhật trực tiếp & tự khởi động lại...".to_string(),
        },
    );

    #[cfg(windows)]
    {
        let current_exe = std::env::current_exe()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let setup_str = installer_path.to_string_lossy().to_string();
        let pid = std::process::id();

        let ps_script = format!(
            "Wait-Process -Id {pid} -Timeout 20 -ErrorAction SilentlyContinue; \
             Start-Sleep -Milliseconds 1200; \
             Start-Process -FilePath '{setup}' -ArgumentList '/S' -Wait; \
             Start-Sleep -Milliseconds 800; \
             $canonical = Join-Path $env:LOCALAPPDATA 'DFive FXServer Manager\\dfive-fxserver-manager.exe'; \
             if (Test-Path $canonical) {{ Start-Process -FilePath $canonical }} \
             elseif (Test-Path '{cur}') {{ Start-Process -FilePath '{cur}' }}",
            pid = pid,
            setup = setup_str.replace('\'', "''"),
            cur = current_exe.replace('\'', "''"),
        );

        std::process::Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_script])
            .spawn()
            .map_err(|e| format!("Không thể chạy trình cài đặt tự động: {e}"))?;

        app.exit(0);
    }

    Ok("Đã tải xong bản cập nhật.".to_string())
}

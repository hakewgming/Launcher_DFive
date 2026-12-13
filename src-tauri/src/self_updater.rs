use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Write;
use tauri::{AppHandle, Emitter};

const BUILD_SHA: Option<&str> = option_env!("DFIVE_BUILD_SHA");

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelfUpdateCheckResult {
    pub update_available: bool,
    pub current_sha: String,
    pub latest_sha: String,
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
}

fn short_sha(s: &str) -> String {
    s.trim().chars().take(7).collect()
}

#[tauri::command]
pub async fn check_app_self_update(
    repo: String,
    release_tag: String,
    github_token: Option<String>,
) -> Result<SelfUpdateCheckResult, String> {
    let current_full = BUILD_SHA.unwrap_or("dev").to_string();
    let current = short_sha(&current_full);

    let client = reqwest::Client::builder()
        .user_agent("DFive-SelfUpdater/1.0")
        .build()
        .map_err(|e| e.to_string())?;

    let api_url = format!("https://api.github.com/repos/{repo}/releases/tags/{release_tag}");
    let mut req = client.get(&api_url).header("Accept", "application/vnd.github+json");
    if let Some(ref tok) = github_token {
        if !tok.trim().is_empty() {
            req = req.header("Authorization", format!("Bearer {}", tok.trim()));
        }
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

    let setup_asset = release
        .assets
        .iter()
        .find(|a| a.name.to_lowercase().ends_with("-setup.exe"))
        .ok_or_else(|| "Không tìm thấy bộ cài *-setup.exe trong Release.".to_string())?;

    // Check build-meta.json if present for exact Git SHA comparison
    let mut latest_sha = setup_asset.updated_at.clone();
    let mut version = release.tag_name.clone();

    if let Some(meta_asset) = release.assets.iter().find(|a| a.name == "build-meta.json") {
        let mut meta_req = if github_token.as_deref().map(|t| !t.trim().is_empty()).unwrap_or(false) {
            client
                .get(&meta_asset.url)
                .header("Accept", "application/octet-stream")
                .header("Authorization", format!("Bearer {}", github_token.as_deref().unwrap_or("").trim()))
        } else {
            client.get(&meta_asset.browser_download_url)
        };
        meta_req = meta_req.header("User-Agent", "DFive-SelfUpdater/1.0");

        if let Ok(meta_resp) = meta_req.send().await {
            if meta_resp.status().is_success() {
                if let Ok(meta) = meta_resp.json::<BuildMeta>().await {
                    latest_sha = short_sha(&meta.sha);
                    if let Some(v) = meta.version {
                        version = v;
                    }
                }
            }
        }
    }

    let update_available =
        current != "dev" && !latest_sha.is_empty() && !current.eq_ignore_ascii_case(&latest_sha);

    Ok(SelfUpdateCheckResult {
        update_available,
        current_sha: current,
        latest_sha,
        version,
        download_url: setup_asset.browser_download_url.clone(),
        api_asset_url: setup_asset.url.clone(),
        notes: release.body.unwrap_or_default(),
    })
}

#[tauri::command]
pub async fn install_app_self_update(
    app: AppHandle,
    download_url: String,
    api_asset_url: String,
    github_token: Option<String>,
) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .user_agent("DFive-SelfUpdater/1.0")
        .build()
        .map_err(|e| e.to_string())?;

    let has_token = github_token
        .as_deref()
        .map(|t| !t.trim().is_empty())
        .unwrap_or(false);

    let req = if has_token && !api_asset_url.trim().is_empty() {
        client
            .get(&api_asset_url)
            .header("Accept", "application/octet-stream")
            .header(
                "Authorization",
                format!("Bearer {}", github_token.as_deref().unwrap_or("").trim()),
            )
    } else {
        client.get(&download_url)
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
    let installer_path = update_dir.join("dfive-update-setup.exe");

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

        // Silent in-place NSIS upgrade (/S) — no uninstall needed, preserves settings, auto-relaunches updated app
        let ps_script = format!(
            "Start-Sleep -Seconds 1; Start-Process -FilePath '{}' -ArgumentList '/S' -Wait; if (Test-Path '{}') {{ Start-Process -FilePath '{}' }}",
            setup_str.replace('\'', "''"),
            current_exe.replace('\'', "''"),
            current_exe.replace('\'', "''"),
        );

        std::process::Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_script])
            .spawn()
            .map_err(|e| format!("Không thể chạy trình cài đặt tự động: {e}"))?;

        app.exit(0);
    }

    Ok("Đã tải xong bản cập nhật.".to_string())
}

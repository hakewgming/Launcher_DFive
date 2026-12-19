use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgressPayload {
    pub stage: String, // "checking" | "downloading" | "verifying" | "done" | "error"
    pub progress: f64, // 0.0 - 100.0
    pub message: String,
    pub current_file: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CdnManifestFile {
    pub path: String,
    pub url: String,
    pub sha256: Option<String>,
    pub size: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CdnManifest {
    pub version: String,
    pub files: Vec<CdnManifestFile>,
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    assets: Vec<GitHubAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

fn emit_progress(app: &AppHandle, stage: &str, progress: f64, message: &str, file: Option<String>) {
    let _ = app.emit(
        "update-progress",
        UpdateProgressPayload {
            stage: stage.to_string(),
            progress,
            message: message.to_string(),
            current_file: file,
        },
    );
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Ok(hex::encode(hasher.finalize()))
}

async fn download_to_file(
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    app: &AppHandle,
    file_label: &str,
    base_pct: f64,
    span_pct: f64,
) -> Result<u64, String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Không thể tạo thư mục: {e}"))?;
    }

    let tmp_path = dest.with_extension(format!(
        "{}.tmp",
        dest.extension().and_then(|e| e.to_str()).unwrap_or("part")
    ));
    let _ = fs::remove_file(&tmp_path);
    let _ = fs::remove_file(dest);

    let resp = client
        .get(url)
        .header("User-Agent", "DFive-Launcher/1.0")
        .send()
        .await
        .map_err(|e| format!("Lỗi kết nối tải {file_label}: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("HTTP {} khi tải {}", resp.status(), file_label));
    }

    let total = resp.content_length().unwrap_or(0);
    let mut downloaded = 0u64;
    let mut file = fs::File::create(&tmp_path).map_err(|e| format!("Không thể ghi file tạm: {e}"))?;
    let mut stream = resp.bytes_stream();

    while let Some(chunk) = stream.next().await {
        let data = match chunk {
            Ok(d) => d,
            Err(e) => {
                drop(file);
                let _ = fs::remove_file(&tmp_path);
                return Err(format!("Lỗi luồng dữ liệu khi tải {file_label}: {e}"));
            }
        };
        if let Err(e) = file.write_all(&data) {
            drop(file);
            let _ = fs::remove_file(&tmp_path);
            return Err(format!("Lỗi ghi dữ liệu {file_label}: {e}"));
        }
        downloaded += data.len() as u64;

        let pct = if total > 0 {
            base_pct + (downloaded as f64 / total as f64) * span_pct
        } else {
            base_pct + span_pct * 0.5
        };

        emit_progress(
            app,
            "downloading",
            pct.min(99.0),
            &format!("Đang tải {file_label}..."),
            Some(file_label.to_string()),
        );
    }

    file.flush()
        .map_err(|e| format!("Lỗi flush dữ liệu {file_label}: {e}"))?;
    drop(file);

    fs::rename(&tmp_path, dest).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        format!("Không thể hoàn tất file {file_label}: {e}")
    })?;

    Ok(downloaded)
}

#[tauri::command]
pub async fn run_auto_update(
    app: AppHandle,
    mode: String,
    updater_url: String,
    install_dir: String,
) -> Result<String, String> {
    emit_progress(&app, "checking", 5.0, "Đang kiểm tra bản cập nhật...", None);

    let client = reqwest::Client::builder()
        .user_agent("DFive-Launcher/1.0")
        .build()
        .map_err(|e| e.to_string())?;

    let target_root = PathBuf::from(&install_dir);
    fs::create_dir_all(&target_root).map_err(|e| e.to_string())?;

    if mode == "cdn" {
        let resp = client
            .get(&updater_url)
            .send()
            .await
            .map_err(|e| format!("Không thể tải manifest từ CDN: {e}"))?;

        if !resp.status().is_success() {
            return Err(format!("CDN trả về mã lỗi {}", resp.status()));
        }

        let manifest: CdnManifest = resp
            .json()
            .await
            .map_err(|e| format!("Manifest JSON không hợp lệ: {e}"))?;

        let total_files = manifest.files.len().max(1);
        let mut updated_count = 0usize;

        for (idx, item) in manifest.files.iter().enumerate() {
            let dest = target_root.join(&item.path);
            let needs_download = if dest.exists() {
                if let Some(ref expected) = item.sha256 {
                    sha256_file(&dest).map(|h| !h.eq_ignore_ascii_case(expected)).unwrap_or(true)
                } else {
                    false
                }
            } else {
                true
            };

            let base_pct = 10.0 + (idx as f64 / total_files as f64) * 85.0;
            let span_pct = 85.0 / total_files as f64;

            if needs_download {
                download_to_file(&client, &item.url, &dest, &app, &item.path, base_pct, span_pct)
                    .await?;
                updated_count += 1;
            }
        }

        emit_progress(&app, "done", 100.0, "Client đã được cập nhật mới nhất!", None);
        return Ok(format!(
            "Đã đồng bộ phiên bản {} ({} tệp cập nhật).",
            manifest.version, updated_count
        ));
    }

    // Default: GitHub Releases mode
    let resp = client
        .get(&updater_url)
        .send()
        .await
        .map_err(|e| format!("Không thể kết nối GitHub Releases: {e}"))?;

    if !resp.status().is_success() {
        emit_progress(&app, "done", 100.0, "Chưa có bản phát hành mới trên GitHub.", None);
        return Ok("Chưa có release mới (đang dùng bản hiện tại).".to_string());
    }

    let release: GitHubRelease = resp
        .json()
        .await
        .map_err(|e| format!("Không thể đọc dữ liệu GitHub Release: {e}"))?;

    let version_file = target_root.join(".dfive_version");
    let current_ver = fs::read_to_string(&version_file).unwrap_or_default();

    let has_client_exe = target_root.join("DFive.exe").exists()
        || target_root.join("FiveM.exe").exists()
        || target_root.join("DFive.app").join("FiveM.exe").exists();

    if current_ver.trim() == release.tag_name.trim() && has_client_exe {
        emit_progress(&app, "done", 100.0, "Bạn đang ở phiên bản mới nhất!", None);
        return Ok(format!("Phiên bản {} đã là mới nhất.", release.tag_name));
    }

    // Prefer DFiveClient.zip from DFive-Cfx Releases
    let client_asset = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("DFiveClient.zip"))
        .or_else(|| {
            release
                .assets
                .iter()
                .find(|a| a.name.to_lowercase().ends_with(".zip") && a.name.to_lowercase().contains("client"))
        })
        .or_else(|| release.assets.first());

    let manifest_asset = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("manifest.json"));

    let mut expected_zip_sha256: Option<String> = None;
    let mut expected_zip_size: Option<u64> = None;
    if let Some(m_asset) = manifest_asset {
        let manifest_path = target_root.join("manifest.json");
        if download_to_file(
            &client,
            &m_asset.browser_download_url,
            &manifest_path,
            &app,
            "manifest.json",
            10.0,
            5.0,
        )
        .await
        .is_ok()
        {
            if let Ok(raw) = fs::read_to_string(&manifest_path) {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                    expected_zip_sha256 = val
                        .get("archive")
                        .and_then(|a| a.get("sha256"))
                        .and_then(|s| s.as_str())
                        .map(|s| s.to_string());
                    expected_zip_size = val
                        .get("archive")
                        .and_then(|a| a.get("size"))
                        .and_then(|n| n.as_u64());
                }
            }
        }
    }

    if let Some(asset) = client_asset {
        let dest = target_root.join(&asset.name);
        let actual_size = download_to_file(
            &client,
            &asset.browser_download_url,
            &dest,
            &app,
            &asset.name,
            15.0,
            65.0,
        )
        .await?;

        if let Some(expected_size) = expected_zip_size {
            if actual_size != expected_size {
                let _ = fs::remove_file(&dest);
                return Err(format!(
                    "Sai dung lượng gói {} (expected_size={} bytes, actual_size={} bytes). File tạm đã được xóa, vui lòng thử lại.",
                    asset.name, expected_size, actual_size
                ));
            }
        }

        if let Some(ref expected) = expected_zip_sha256 {
            emit_progress(&app, "verifying", 82.0, "Đang xác minh SHA-256 gói Client...", Some(asset.name.clone()));
            let actual = sha256_file(&dest)?;
            if !actual.eq_ignore_ascii_case(expected) {
                let _ = fs::remove_file(&dest);
                let size_info = match expected_zip_size {
                    Some(exp) => format!("expected_size={exp}, actual_size={actual_size}"),
                    None => format!("actual_size={actual_size}"),
                };
                return Err(format!(
                    "Sai mã băm SHA-256 cho {} (mong đợi {}, thực tế {}; {}).",
                    asset.name, expected, actual, size_info
                ));
            }
        }

        if asset.name.to_lowercase().ends_with(".zip") {
            emit_progress(&app, "verifying", 88.0, "Đang giải nén DFive Client...", Some(asset.name.clone()));
            let extracted = std::process::Command::new("tar")
                .args(["-xf"])
                .arg(&dest)
                .arg("-C")
                .arg(&target_root)
                .status()
                .map(|s| s.success())
                .unwrap_or(false);

            if !extracted {
                #[cfg(windows)]
                {
                    let ps_status = std::process::Command::new("powershell")
                        .args([
                            "-NoProfile",
                            "-Command",
                            &format!(
                                "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
                                dest.display().to_string().replace('\'', "''"),
                                target_root.display().to_string().replace('\'', "''")
                            ),
                        ])
                        .status()
                        .map_err(|e| format!("Không thể giải nén {}: {e}", asset.name))?;
                    if !ps_status.success() {
                        return Err(format!("Giải nén {} thất bại.", asset.name));
                    }
                }
                #[cfg(not(windows))]
                {
                    return Err(format!("Không thể giải nén {}.", asset.name));
                }
            }

            let _ = fs::remove_file(&dest);
        }
    }

    let _ = fs::write(&version_file, &release.tag_name);
    emit_progress(&app, "done", 100.0, "Cập nhật hoàn tất!", None);
    Ok(format!("Đã cập nhật lên phiên bản {}.", release.tag_name))
}

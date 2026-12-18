use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GtaDetectionResult {
    pub found: bool,
    pub path: Option<String>,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheClearResult {
    pub cleared_bytes: u64,
    pub cleared_folders: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchGameRequest {
    pub gta_path: String,
    pub client_path: String,
    pub server_address: String,
    pub launch_args: String,
    pub username: Option<String>,
    pub auth_token: Option<String>,
    pub protocol: String, // "dfive"
}

fn has_gta_executable(dir: &Path) -> bool {
    dir.join("GTA5.exe").exists() || dir.join("GTA5_Enhanced.exe").exists()
}

#[cfg(windows)]
fn detect_from_registry() -> Option<(String, String)> {
    use winreg::enums::*;
    use winreg::RegKey;

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let registry_checks = [
        (
            r"SOFTWARE\WOW6432Node\Rockstar Games\Grand Theft Auto V",
            "InstallFolder",
            "Rockstar Games",
        ),
        (
            r"SOFTWARE\Rockstar Games\Grand Theft Auto V",
            "InstallFolder",
            "Rockstar Games",
        ),
        (
            r"SOFTWARE\WOW6432Node\Rockstar Games\GTAV",
            "InstallFolderSteam",
            "Steam",
        ),
    ];

    for (subkey, value_name, source) in registry_checks {
        if let Ok(key) = hklm.open_subkey(subkey) {
            if let Ok(folder) = key.get_value::<String, _>(value_name) {
                let p = PathBuf::from(&folder);
                if has_gta_executable(&p) {
                    return Some((folder, source.to_string()));
                }
            }
        }
    }
    None
}

#[cfg(not(windows))]
fn detect_from_registry() -> Option<(String, String)> {
    None
}

#[tauri::command]
pub fn detect_gta_path() -> GtaDetectionResult {
    if let Some((path, source)) = detect_from_registry() {
        return GtaDetectionResult {
            found: true,
            path: Some(path),
            source: Some(source),
        };
    }

    let common_paths = [
        (r"C:\Program Files (x86)\Steam\steamapps\common\Grand Theft Auto V", "Steam"),
        (r"D:\SteamLibrary\steamapps\common\Grand Theft Auto V", "Steam"),
        (r"E:\SteamLibrary\steamapps\common\Grand Theft Auto V", "Steam"),
        (r"C:\Program Files\Epic Games\GTAV", "Epic Games"),
        (r"D:\Epic Games\GTAV", "Epic Games"),
        (r"C:\Program Files\Rockstar Games\Grand Theft Auto V", "Rockstar Games"),
        (r"D:\Games\Grand Theft Auto V", "Local Drive"),
    ];

    for (candidate, source) in common_paths {
        let p = Path::new(candidate);
        if has_gta_executable(p) {
            return GtaDetectionResult {
                found: true,
                path: Some(candidate.to_string()),
                source: Some(source.to_string()),
            };
        }
    }

    GtaDetectionResult {
        found: false,
        path: None,
        source: None,
    }
}

#[tauri::command]
pub fn validate_gta_path(path: String) -> bool {
    has_gta_executable(Path::new(&path))
}

fn dir_size(path: &Path) -> u64 {
    if !path.exists() {
        return 0;
    }
    let mut total = 0u64;
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                total += dir_size(&p);
            } else if let Ok(meta) = entry.metadata() {
                total += meta.len();
            }
        }
    }
    total
}

#[tauri::command]
pub fn clear_client_cache(client_path: String) -> Result<CacheClearResult, String> {
    let base = PathBuf::from(&client_path);
    // DFive client cache directories
    let cache_targets = [
        "DFive.app/data/cache",
        "DFive.app/data/server-cache",
        "DFive.app/data/server-cache-priv",
        "DFive.app/data/nui-storage",
        "data/cache",
        "data/server-cache",
        "data/server-cache-priv",
    ];

    let mut cleared_bytes = 0u64;
    let mut cleared_folders = Vec::new();

    for rel in cache_targets {
        let target = base.join(rel);
        if target.exists() {
            cleared_bytes += dir_size(&target);
            if fs::remove_dir_all(&target).is_ok() {
                cleared_folders.push(rel.to_string());
            }
        }
    }

    Ok(CacheClearResult {
        cleared_bytes,
        cleared_folders,
    })
}

/// Writes CitizenFX.ini pointing to the user's GTA V installation
fn sync_client_ini(client_dir: &Path, gta_path: &str) -> Result<(), String> {
    if gta_path.trim().is_empty() {
        return Ok(());
    }
    let ini_content = format!("[Game]\nIVPath={}\n", gta_path);
    let ini_candidates = [
        client_dir.join("DFive.app").join("CitizenFX.ini"),
        client_dir.join("CitizenFX.ini"),
    ];
    for ini_path in ini_candidates {
        if let Some(parent) = ini_path.parent() {
            if parent.exists() {
                let _ = fs::write(&ini_path, &ini_content);
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub fn launch_game(req: LaunchGameRequest) -> Result<String, String> {
    let client_dir = PathBuf::from(&req.client_path);
    sync_client_ini(&client_dir, &req.gta_path)?;

    let exe_candidates = [
        client_dir.join("DFive.exe"),
        client_dir.join("FiveM.exe"),
        client_dir.join("DFive.app").join("DFive.exe"),
        client_dir.join("DFive.app").join("FiveM.exe"),
    ];

    if let Some(exe_path) = exe_candidates.into_iter().find(|p| p.exists()) {
        let mut cmd = Command::new(&exe_path);
        if let Some(parent) = exe_path.parent() {
            cmd.current_dir(parent);
        }

        // IMPORTANT: extra flags (e.g. -windowed) MUST come BEFORE +connect,
        // otherwise Cfx's console parser passes them as extra arguments to `connect`
        // and rejects it with "Argument count mismatch (passed 2, wanted 1)".
        for extra_arg in req.launch_args.split_whitespace() {
            cmd.arg(extra_arg);
        }

        cmd.arg("+connect").arg(&req.server_address);

        if let Some(ref username) = req.username {
            if !username.trim().is_empty() {
                cmd.env("DFIVE_USERNAME", username);
            }
        }
        if let Some(ref token) = req.auth_token {
            if !token.trim().is_empty() {
                cmd.env("DFIVE_AUTH_TOKEN", token);
            }
        }

        cmd.spawn()
            .map_err(|e| format!("Không thể khởi chạy {}: {e}", exe_path.display()))?;

        return Ok(format!(
            "Đã khởi chạy {} và kết nối tới {}",
            exe_path.display(),
            req.server_address
        ));
    }

    // Fallback: launch via registered URL protocol (dfive://connect/<addr>)
    let uri = format!("{}://connect/{}", req.protocol, req.server_address);
    #[cfg(windows)]
    {
        Command::new("cmd")
            .args(["/C", "start", "", &uri])
            .spawn()
            .map_err(|e| format!("Không thể mở giao thức {uri}: {e}"))?;
        return Ok(format!("Đã gửi lệnh kết nối qua giao thức {uri}"));
    }

    #[cfg(not(windows))]
    {
        Err(format!(
            "Không tìm thấy DFive.exe hoặc FiveM.exe trong {}. Vui lòng chạy Auto-Update hoặc kiểm tra thư mục Client.",
            req.client_path
        ))
    }
}

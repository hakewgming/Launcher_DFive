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

fn append_launch_log(client_dir: &Path, line: &str) {
    use std::io::Write;
    let log_path = client_dir.join("launcher_launch.log");
    let ts = chrono::Utc::now().to_rfc3339();
    let entry = format!("[{ts}] {line}\n");
    eprint!("{entry}");
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&log_path) {
        let _ = f.write_all(entry.as_bytes());
    }
}

fn read_latest_cfx_log_tail(client_dir: &Path, max_lines: usize) -> Option<String> {
    let logs_dir = client_dir.join("logs");
    let mut latest: Option<(std::time::SystemTime, PathBuf)> = None;
    if let Ok(entries) = fs::read_dir(&logs_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if name.starts_with("citizenfx_log_") && name.ends_with(".log") {
                if let Ok(meta) = entry.metadata() {
                    if let Ok(mtime) = meta.modified() {
                        if latest.as_ref().map(|(t, _)| mtime > *t).unwrap_or(true) {
                            latest = Some((mtime, p));
                        }
                    }
                }
            }
        }
    }
    let (_, path) = latest?;
    let content = fs::read_to_string(&path).ok()?;
    let lines: Vec<&str> = content.lines().collect();
    let start = lines.len().saturating_sub(max_lines);
    Some(format!(
        "Latest log ({}):\n{}",
        path.display(),
        lines[start..].join("\n")
    ))
}

#[tauri::command]
pub fn get_game_running_status() -> bool {
    let mut sys = sysinfo::System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    for p in sys.processes().values() {
        let name = p.name().to_string_lossy().to_lowercase();
        if name == "fivem.exe"
            || name == "dfive.exe"
            || name.contains("gameprocess")
            || name.contains("gtaprocess")
        {
            return true;
        }
    }
    false
}

#[tauri::command]
pub fn kill_stuck_client(client_path: String) -> Result<String, String> {
    let client_dir = PathBuf::from(&client_path);
    let mut sys = sysinfo::System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let mut killed: Vec<String> = Vec::new();
    for p in sys.processes().values() {
        let name = p.name().to_string_lossy().to_lowercase();
        if name == "fivem.exe"
            || name == "dfive.exe"
            || name.starts_with("fivem_")
            || name.contains("gameprocess")
            || name.contains("gtaprocess")
        {
            if p.kill() {
                killed.push(format!("{} (pid={})", p.name().to_string_lossy(), p.pid()));
            }
        }
    }
    append_launch_log(
        &client_dir,
        &format!("kill_stuck_client terminated {} process(es): {:?}", killed.len(), killed),
    );
    if !killed.is_empty() {
        std::thread::sleep(std::time::Duration::from_millis(800));
    }
    Ok(format!("Đã đóng {} tiến trình cũ.", killed.len()))
}

#[tauri::command]
pub fn launch_game(req: LaunchGameRequest) -> Result<String, String> {
    use std::process::Stdio;

    let client_dir = PathBuf::from(&req.client_path);

    if req.gta_path.trim().is_empty() || !validate_gta_path(req.gta_path.clone()) {
        let msg = "Thư mục GTA V không hợp lệ (không tìm thấy GTA5.exe). Vui lòng mở Cài đặt và chọn đúng thư mục cài đặt GTA V.".to_string();
        append_launch_log(&client_dir, &format!("Blocked launch due to invalid GTA path: {}", req.gta_path));
        return Err(msg);
    }

    // Single-instance guard: launching a 2nd FiveM.exe while the game is already running crashes with 0xc0000005.
    let mut sys = sysinfo::System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let running: Vec<String> = sys
        .processes()
        .values()
        .filter_map(|p| {
            let name = p.name().to_string_lossy().to_lowercase();
            if name == "fivem.exe"
                || name == "dfive.exe"
                || name.contains("gameprocess")
                || name.contains("gtaprocess")
            {
                Some(format!("{} (pid={})", p.name().to_string_lossy(), p.pid()))
            } else {
                None
            }
        })
        .collect();
    if !running.is_empty() {
        let msg = format!(
            "DFive Client đang chạy ({}). Vui lòng kiểm tra cửa sổ game hoặc đóng tiến trình cũ trước khi bấm Play lại.",
            running.join(", ")
        );
        append_launch_log(&client_dir, &format!("Blocked duplicate launch: {msg}"));
        return Err(msg);
    }

    sync_client_ini(&client_dir, &req.gta_path)?;

    let exe_candidates = [
        client_dir.join("DFive.exe"),
        client_dir.join("FiveM.exe"),
        client_dir.join("DFive.app").join("DFive.exe"),
        client_dir.join("DFive.app").join("FiveM.exe"),
    ];

    if let Some(exe_path) = exe_candidates.into_iter().find(|p| p.exists()) {
        let mut cmd = Command::new(&exe_path);
        let work_dir = exe_path.parent().unwrap_or(&client_dir).to_path_buf();
        cmd.current_dir(&work_dir);
        // Clean detached stdio (never CREATE_NO_WINDOW / SW_HIDE, never unread Stdio::piped)
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        // Filter out legacy `-windowed` (not a FiveM.exe CLI flag; GTA V windowed mode is controlled via settings/Alt+Enter)
        // and place all valid extra args BEFORE `+connect` so Cfx never throws Argument count mismatch.
        let mut args: Vec<String> = Vec::new();
        for extra_arg in req.launch_args.split_whitespace() {
            if extra_arg.eq_ignore_ascii_case("-windowed") {
                continue;
            }
            args.push(extra_arg.to_string());
        }
        args.push("+connect".to_string());
        args.push(req.server_address.clone());

        for a in &args {
            cmd.arg(a);
        }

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

        let cmd_preview = format!("\"{}\" {}", exe_path.display(), args.join(" "));
        append_launch_log(
            &client_dir,
            &format!("Launching Cfx client: {cmd_preview} (cwd={})", work_dir.display()),
        );

        let mut child = cmd.spawn().map_err(|e| {
            let msg = format!("Không thể khởi chạy {}: {e}", exe_path.display());
            append_launch_log(&client_dir, &msg);
            msg
        })?;
        let pid = child.id();
        append_launch_log(&client_dir, &format!("Spawned PID={pid}"));

        // Background diagnostic watcher: verify exit code & GTAProcess liveness instead of silent disappearance
        let watch_dir = client_dir.clone();
        std::thread::spawn(move || {
            for &delay_secs in &[3u64, 10u64, 20u64] {
                std::thread::sleep(std::time::Duration::from_secs(delay_secs));
                if let Ok(Some(status)) = child.try_wait() {
                    append_launch_log(
                        &watch_dir,
                        &format!("Bootstrap PID={pid} exited with status={status}"),
                    );
                }
                let mut sys = sysinfo::System::new();
                sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
                let alive: Vec<String> = sys
                    .processes()
                    .values()
                    .filter_map(|p| {
                        let name = p.name().to_string_lossy().to_lowercase();
                        if name.contains("fivem") || name.contains("gtaprocess") || name.contains("gta5") {
                            Some(format!("{} (pid={})", p.name().to_string_lossy(), p.pid()))
                        } else {
                            None
                        }
                    })
                    .collect();

                append_launch_log(
                    &watch_dir,
                    &format!("Watch (+{delay_secs}s) alive game processes: {:?}", alive),
                );

                if alive.is_empty() {
                    if let Some(tail) = read_latest_cfx_log_tail(&watch_dir, 15) {
                        append_launch_log(&watch_dir, &format!("Game exited early! {tail}"));
                    }
                    break;
                }
            }
        });

        return Ok(format!(
            "Đã khởi chạy {} (PID {pid}) → {}",
            exe_path.display(),
            req.server_address
        ));
    }

    // Fallback: launch via registered URL protocol (dfive://connect/<addr>)
    let uri = format!("{}://connect/{}", req.protocol, req.server_address);
    append_launch_log(&client_dir, &format!("Fallback protocol launch: {uri}"));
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

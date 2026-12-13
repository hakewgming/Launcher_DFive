use crate::admin_config::DEFAULT_FXSERVER_7Z_URL;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::net::UdpSocket;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use sysinfo::System;
use tauri::{AppHandle, Emitter};
use zip::ZipArchive;

pub fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if matches!(chars.peek(), Some('[')) {
                chars.next();
                while let Some(&nc) = chars.peek() {
                    chars.next();
                    if nc.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[derive(Clone)]
pub struct FxServerState {
    pub child: Arc<Mutex<Option<Child>>>,
    pub logs: Arc<Mutex<Vec<String>>>,
    pub started_at: Arc<Mutex<Option<Instant>>>,
    pub rcon_password: Arc<Mutex<String>>,
    pub server_port: Arc<Mutex<u16>>,
}

impl FxServerState {
    pub fn new() -> Self {
        Self {
            child: Arc::new(Mutex::new(None)),
            logs: Arc::new(Mutex::new(Vec::new())),
            started_at: Arc::new(Mutex::new(None)),
            rcon_password: Arc::new(Mutex::new(String::new())),
            server_port: Arc::new(Mutex::new(30120)),
        }
    }

    pub fn push_log(&self, line: String) {
        let clean = strip_ansi(&line);
        if let Ok(mut guard) = self.logs.lock() {
            guard.push(clean);
            if guard.len() > 500 {
                let drain_n = guard.len() - 500;
                guard.drain(0..drain_n);
            }
        }
    }

    pub fn is_running(&self) -> bool {
        if let Ok(mut guard) = self.child.lock() {
            if let Some(ref mut child) = *guard {
                match child.try_wait() {
                    Ok(None) => return true,
                    _ => {
                        *guard = None;
                        if let Ok(mut s) = self.started_at.lock() {
                            *s = None;
                        }
                    }
                }
            }
        }
        false
    }

    pub fn uptime_secs(&self) -> u64 {
        if !self.is_running() {
            return 0;
        }
        self.started_at
            .lock()
            .ok()
            .and_then(|s| s.map(|t| t.elapsed().as_secs()))
            .unwrap_or(0)
    }

    /// Sends a command to FXServer via native UDP RCON first (100% reliable on Windows),
    /// falling back to CRLF piped stdin if RCON is unavailable.
    pub fn send_command(&self, command: &str) -> Result<String, String> {
        let clean_cmd = command.trim();
        if clean_cmd.is_empty() {
            return Err("Lệnh trống.".to_string());
        }
        if !self.is_running() {
            return Err("FXServer chưa chạy.".to_string());
        }

        self.push_log(format!("> {clean_cmd}"));

        // 1. Try native FXServer UDP RCON on 127.0.0.1:<port>
        let pass = self.rcon_password.lock().map(|g| g.clone()).unwrap_or_default();
        let port = self.server_port.lock().map(|g| *g).unwrap_or(30120);

        if !pass.is_empty() {
            if let Ok(sock) = UdpSocket::bind("127.0.0.1:0") {
                let _ = sock.set_read_timeout(Some(Duration::from_millis(1200)));
                let mut packet = vec![0xff, 0xff, 0xff, 0xff];
                packet.extend_from_slice(format!("rcon {pass} {clean_cmd}").as_bytes());
                if sock.send_to(&packet, format!("127.0.0.1:{port}")).is_ok() {
                    let mut buf = [0u8; 8192];
                    if let Ok((n, _)) = sock.recv_from(&mut buf) {
                        let raw = String::from_utf8_lossy(&buf[..n]).to_string();
                        let stripped = strip_ansi(
                            raw.trim_start_matches('\u{fffd}')
                                .trim_start_matches("print\n")
                                .trim(),
                        );
                        if !stripped.is_empty() {
                            for line in stripped.lines() {
                                self.push_log(line.to_string());
                            }
                            return Ok(stripped);
                        }
                        return Ok(format!("Đã thực thi lệnh: {clean_cmd}"));
                    }
                }
            }
        }

        // 2. Fallback: write CRLF to piped stdin
        let mut guard = self.child.lock().map_err(|e| e.to_string())?;
        if let Some(ref mut child) = *guard {
            if let Some(ref mut stdin) = child.stdin {
                write!(stdin, "{clean_cmd}\r\n").map_err(|e| e.to_string())?;
                stdin.flush().map_err(|e| e.to_string())?;
                return Ok(format!("Đã gửi lệnh: {clean_cmd}"));
            }
        }
        Err("Không thể gửi lệnh tới FXServer.".to_string())
    }

    pub fn stop_process(&self) -> String {
        if let Ok(mut guard) = self.child.lock() {
            if let Some(mut child) = guard.take() {
                let _ = child.kill();
                let _ = child.wait();
                if let Ok(mut s) = self.started_at.lock() {
                    *s = None;
                }
                self.push_log("[DFive Admin] Đã dừng FXServer.".to_string());
                return "Đã dừng FXServer.".to_string();
            }
        }
        "FXServer hiện không chạy.".to_string()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FxServerStatusInfo {
    pub server_dir: String,
    pub runtime_installed: bool,
    pub config_exists: bool,
    pub running: bool,
    pub uptime_secs: u64,
    pub installed_resources: Vec<String>,
    pub detected_framework: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemMetrics {
    pub cpu_percent: f32,
    pub ram_used_mb: u64,
    pub ram_total_mb: u64,
    pub uptime_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LivePlayer {
    pub id: u32,
    pub name: String,
    pub ping: u32,
    pub identifiers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FxInstallProgress {
    pub stage: String,
    pub progress: f64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerFileEntry {
    pub name: String,
    pub rel_path: String,
    pub is_dir: bool,
    pub size: u64,
}

fn emit_fx_progress(app: &AppHandle, stage: &str, progress: f64, message: &str) {
    let _ = app.emit(
        "fxserver-progress",
        FxInstallProgress {
            stage: stage.to_string(),
            progress,
            message: message.to_string(),
        },
    );
}

fn emit_fx_log(app: Option<&AppHandle>, state: &FxServerState, line: &str) {
    let clean = strip_ansi(line);
    state.push_log(clean.clone());
    if let Some(a) = app {
        let _ = a.emit("fxserver-log", clean);
    }
}

pub fn detect_framework(resources_dir: &Path) -> Option<String> {
    if !resources_dir.exists() {
        return None;
    }
    let checks: [(&str, &[&str]); 3] = [
        ("QBX (Qbox)", &["[qbx]/qbx_core", "qbx_core"]),
        ("QBCore", &["[qb]/qb-core", "qb-core"]),
        ("ESX Legacy", &["[esx]/es_extended", "[esx]/esx_core", "es_extended"]),
    ];
    for (name, paths) in checks {
        for rel in paths {
            if resources_dir.join(rel).exists() {
                return Some(name.to_string());
            }
        }
    }
    None
}

fn scan_real_resources_recursive(dir: &Path, depth: u8, out: &mut Vec<String>) {
    if depth > 4 || !dir.exists() {
        return;
    }
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || name == "node_modules" || name == "txData" {
                continue;
            }
            if path.join("fxmanifest.lua").exists() || path.join("__resource.lua").exists() {
                out.push(name);
            } else {
                scan_real_resources_recursive(&path, depth + 1, out);
            }
        }
    }
}

pub fn list_top_resources(resources_dir: &Path) -> Vec<String> {
    let mut items = Vec::new();
    scan_real_resources_recursive(resources_dir, 0, &mut items);
    items.sort();
    items.dedup();
    items
}

pub fn build_status_info(state: &FxServerState, server_dir: &str) -> FxServerStatusInfo {
    let root = PathBuf::from(server_dir);
    let bin_exe = root.join("bin").join("FXServer.exe");
    let cfg_path = root.join("server.cfg");
    let res_dir = root.join("resources");

    FxServerStatusInfo {
        server_dir: server_dir.to_string(),
        runtime_installed: bin_exe.exists(),
        config_exists: cfg_path.exists(),
        running: state.is_running(),
        uptime_secs: state.uptime_secs(),
        installed_resources: list_top_resources(&res_dir),
        detected_framework: detect_framework(&res_dir),
    }
}

#[tauri::command]
pub fn get_fxserver_status(
    state: tauri::State<'_, FxServerState>,
    server_dir: String,
) -> FxServerStatusInfo {
    build_status_info(&state, &server_dir)
}

pub fn collect_system_metrics(state: &FxServerState) -> SystemMetrics {
    let mut sys = System::new();
    sys.refresh_cpu_usage();
    sys.refresh_memory();
    SystemMetrics {
        cpu_percent: sys.global_cpu_usage(),
        ram_used_mb: sys.used_memory() / (1024 * 1024),
        ram_total_mb: sys.total_memory() / (1024 * 1024),
        uptime_secs: state.uptime_secs(),
    }
}

#[tauri::command]
pub fn get_system_metrics(state: tauri::State<'_, FxServerState>) -> SystemMetrics {
    collect_system_metrics(&state)
}

pub async fn fetch_live_players_internal(port: u16) -> Vec<LivePlayer> {
    let url = format!("http://127.0.0.1:{port}/players.json");
    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(2))
        .build()
    {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };
    match client.get(&url).send().await {
        Ok(resp) if resp.status().is_success() => {
            resp.json::<Vec<LivePlayer>>().await.unwrap_or_default()
        }
        _ => Vec::new(),
    }
}

#[tauri::command]
pub async fn get_live_players(port: u16) -> Vec<LivePlayer> {
    fetch_live_players_internal(port).await
}

async fn download_bytes_to_file(
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    app: &AppHandle,
    label: &str,
    base_pct: f64,
    span_pct: f64,
) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let resp = client
        .get(url)
        .header("User-Agent", "DFive-Admin/1.0")
        .send()
        .await
        .map_err(|e| format!("Lỗi tải {label}: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("HTTP {} khi tải {label}", resp.status()));
    }

    let total = resp.content_length().unwrap_or(0);
    let mut downloaded = 0u64;
    let mut file = File::create(dest).map_err(|e| e.to_string())?;
    let mut stream = resp.bytes_stream();

    while let Some(chunk) = stream.next().await {
        let data = chunk.map_err(|e| e.to_string())?;
        file.write_all(&data).map_err(|e| e.to_string())?;
        downloaded += data.len() as u64;
        let pct = if total > 0 {
            base_pct + (downloaded as f64 / total as f64) * span_pct
        } else {
            base_pct + span_pct * 0.5
        };
        emit_fx_progress(app, "downloading", pct.min(99.0), &format!("Đang tải {label}..."));
    }
    Ok(())
}

fn extract_zip_file(zip_path: &Path, target_dir: &Path, strip_top_dir: bool) -> Result<(), String> {
    let file = File::open(zip_path).map_err(|e| format!("Không thể mở zip: {e}"))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("Zip không hợp lệ: {e}"))?;
    fs::create_dir_all(target_dir).map_err(|e| e.to_string())?;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let enclosed = match entry.enclosed_name() {
            Some(p) => p.to_path_buf(),
            None => continue,
        };

        let rel_path = if strip_top_dir {
            let mut comps = enclosed.components();
            comps.next();
            comps.as_path().to_path_buf()
        } else {
            enclosed
        };

        if rel_path.as_os_str().is_empty() {
            continue;
        }

        let out_path = target_dir.join(&rel_path);
        if entry.is_dir() {
            fs::create_dir_all(&out_path).map_err(|e| e.to_string())?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut out_file = File::create(&out_path).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut out_file).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn extract_archive_auto(archive_path: &Path, target_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(target_dir).map_err(|e| e.to_string())?;
    let ext = archive_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    if ext == "7z" {
        sevenz_rust::decompress_file(archive_path, target_dir)
            .map_err(|e| format!("Lỗi giải nén file .7z: {e}"))?;
        return Ok(());
    }

    // Default: .zip (detect whether FXServer.exe is nested 1 level deep)
    let file = File::open(archive_path).map_err(|e| format!("Không thể mở file zip: {e}"))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("File zip không hợp lệ: {e}"))?;
    let mut strip_top = false;
    for i in 0..archive.len() {
        if let Ok(entry) = archive.by_index(i) {
            let name = entry.name().replace('\\', "/");
            if name.ends_with("/FXServer.exe") && name.matches('/').count() == 1 {
                strip_top = true;
                break;
            }
        }
    }
    drop(archive);
    extract_zip_file(archive_path, target_dir, strip_top)
}

/// Downloads and extracts FXServer from the configured server.7z (or server.zip) artifact URL
#[tauri::command]
pub async fn install_fxserver_runtime(
    app: AppHandle,
    server_dir: String,
    artifact_url: Option<String>,
) -> Result<String, String> {
    let url = artifact_url
        .filter(|u| !u.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_FXSERVER_7Z_URL.to_string());

    emit_fx_progress(
        &app,
        "checking",
        5.0,
        "Đang kết nối tải FXServer Windows (server.7z)...",
    );

    let client = reqwest::Client::builder()
        .user_agent("DFive-Admin/1.0")
        .build()
        .map_err(|e| e.to_string())?;

    let ext = if url.to_lowercase().ends_with(".zip") {
        "zip"
    } else {
        "7z"
    };

    let root = PathBuf::from(&server_dir);
    let bin_dir = root.join("bin");
    let tmp_archive = root.join(format!(".tmp_fxserver.{ext}"));

    download_bytes_to_file(
        &client,
        &url,
        &tmp_archive,
        &app,
        &format!("FXServer Windows (server.{ext})"),
        10.0,
        65.0,
    )
    .await?;

    emit_fx_progress(&app, "extracting", 80.0, "Đang giải nén FXServer.exe (có thể mất 10–20 giây)...");
    let bin_clone = bin_dir.clone();
    let archive_clone = tmp_archive.clone();
    tokio::task::spawn_blocking(move || extract_archive_auto(&archive_clone, &bin_clone))
        .await
        .map_err(|e| e.to_string())??;

    let _ = fs::remove_file(&tmp_archive);
    emit_fx_progress(&app, "done", 100.0, "Đã cài đặt FXServer.exe thành công!");

    Ok(format!("Đã cài đặt FXServer.exe vào {}", bin_dir.display()))
}

/// Imports a user-supplied local server.7z or server.zip containing FXServer.exe
#[tauri::command]
pub async fn import_fxserver_zip(
    app: AppHandle,
    zip_path: String,
    server_dir: String,
) -> Result<String, String> {
    let src = PathBuf::from(&zip_path);
    if !src.exists() {
        return Err("Không tìm thấy file server.7z / server.zip đã chọn.".to_string());
    }

    emit_fx_progress(&app, "extracting", 25.0, "Đang giải nén FXServer vào bin/...");
    let bin_dir = PathBuf::from(&server_dir).join("bin");
    let src_clone = src.clone();
    let bin_clone = bin_dir.clone();
    tokio::task::spawn_blocking(move || extract_archive_auto(&src_clone, &bin_clone))
        .await
        .map_err(|e| e.to_string())??;

    emit_fx_progress(&app, "done", 100.0, "Đã cài FXServer.exe từ file cục bộ!");
    Ok(format!("Đã giải nén FXServer vào {}", bin_dir.display()))
}

fn generate_server_cfg(
    framework: &str,
    server_name: &str,
    max_players: u32,
    license_key: &str,
    mysql_conn: &str,
) -> String {
    let key_line = if license_key.trim().is_empty() {
        "sv_licenseKey \"REPLACE_WITH_YOUR_CFX_LICENSE_KEY\"".to_string()
    } else {
        format!("sv_licenseKey \"{}\"", license_key.trim())
    };

    let framework_ensures = match framework {
        "qbcore" => "ensure oxmysql\nensure qb-core",
        "qbx" => "ensure oxmysql\nensure ox_lib\nensure qbx_core",
        "esx" => "ensure oxmysql\nensure es_extended",
        _ => "# Thêm các resource tùy chỉnh của bạn bên dưới",
    };

    format!(
        r#"# =====================================================
# DFive Server Configuration — {server_name}
# Managed by DFive Admin (http://localhost:40120)
# =====================================================

endpoint_add_tcp "0.0.0.0:30120"
endpoint_add_udp "0.0.0.0:30120"

sv_hostname "{server_name}"
sets sv_projectName "{server_name}"
sets sv_projectDesc "Dedicated Dual Fate Roleplay Server powered by DFive"
sets locale "vi-VN"
sv_maxclients {max_players}

set mysql_connection_string "{mysql_conn}"
{key_line}

# Core resources
ensure mapmanager
ensure chat
ensure spawnmanager
ensure sessionmanager
ensure basic-gamemode
ensure hardcap

# Framework ({framework})
{framework_ensures}
"#
    )
}

#[tauri::command]
pub async fn install_framework(
    app: AppHandle,
    server_dir: String,
    framework: String,
    custom_repo_url: Option<String>,
    server_name: String,
    max_players: u32,
    license_key: String,
    mysql_connection_string: String,
) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .user_agent("DFive-Admin/1.0")
        .build()
        .map_err(|e| e.to_string())?;

    let root = PathBuf::from(&server_dir);
    let res_dir = root.join("resources");
    fs::create_dir_all(&res_dir).map_err(|e| e.to_string())?;

    let packages: Vec<(&str, String, PathBuf)> = match framework.as_str() {
        "qbcore" => vec![
            (
                "qb-core",
                "https://github.com/qbcore-framework/qb-core/archive/refs/heads/main.zip".to_string(),
                res_dir.join("[qb]").join("qb-core"),
            ),
            (
                "oxmysql",
                "https://github.com/overextended/oxmysql/archive/refs/heads/main.zip".to_string(),
                res_dir.join("[standalone]").join("oxmysql"),
            ),
            (
                "cfx-server-data",
                "https://github.com/citizenfx/cfx-server-data/archive/refs/heads/master.zip".to_string(),
                res_dir.join("[cfx-default]"),
            ),
        ],
        "qbx" => vec![
            (
                "qbx_core",
                "https://github.com/Qbox-project/qbx_core/archive/refs/heads/main.zip".to_string(),
                res_dir.join("[qbx]").join("qbx_core"),
            ),
            (
                "ox_lib",
                "https://github.com/overextended/ox_lib/archive/refs/heads/master.zip".to_string(),
                res_dir.join("[ox]").join("ox_lib"),
            ),
            (
                "oxmysql",
                "https://github.com/overextended/oxmysql/archive/refs/heads/main.zip".to_string(),
                res_dir.join("[ox]").join("oxmysql"),
            ),
        ],
        "esx" => vec![
            (
                "esx_core",
                "https://github.com/esx-framework/esx_core/archive/refs/heads/main.zip".to_string(),
                res_dir.join("[esx]").join("esx_core"),
            ),
            (
                "oxmysql",
                "https://github.com/overextended/oxmysql/archive/refs/heads/main.zip".to_string(),
                res_dir.join("[standalone]").join("oxmysql"),
            ),
        ],
        "custom" => {
            let repo = custom_repo_url
                .unwrap_or_default()
                .trim()
                .trim_end_matches('/')
                .trim_end_matches(".git")
                .to_string();
            if !repo.starts_with("https://github.com/") {
                return Err("Vui lòng nhập URL GitHub hợp lệ (ví dụ: https://github.com/user/my-resource).".to_string());
            }
            let repo_name = repo.split('/').last().unwrap_or("custom_resource").to_string();
            let zip_url = format!("{repo}/archive/refs/heads/main.zip");
            vec![("custom-resource", zip_url, res_dir.join("[custom]").join(repo_name))]
        }
        _ => return Err(format!("Framework không được hỗ trợ: {framework}")),
    };

    let count = packages.len().max(1);
    for (idx, (label, url, target_path)) in packages.iter().enumerate() {
        let base_pct = 5.0 + (idx as f64 / count as f64) * 85.0;
        let span_pct = 85.0 / count as f64;
        let tmp_zip = root.join(format!(".tmp_{label}.zip"));

        let res = download_bytes_to_file(&client, url, &tmp_zip, &app, label, base_pct, span_pct * 0.7).await;
        if let Err(e) = res {
            if framework == "custom" && url.ends_with("main.zip") {
                let fallback_url = url.replace("main.zip", "master.zip");
                download_bytes_to_file(&client, &fallback_url, &tmp_zip, &app, label, base_pct, span_pct * 0.7).await?;
            } else {
                return Err(e);
            }
        }

        emit_fx_progress(
            &app,
            "extracting",
            base_pct + span_pct * 0.85,
            &format!("Đang giải nén {label}..."),
        );
        extract_zip_file(&tmp_zip, target_path, true)?;
        let _ = fs::remove_file(&tmp_zip);
    }

    let cfg_path = root.join("server.cfg");
    if !cfg_path.exists() || framework != "custom" {
        let cfg_content = generate_server_cfg(
            &framework,
            &server_name,
            max_players,
            &license_key,
            &mysql_connection_string,
        );
        fs::write(&cfg_path, cfg_content).map_err(|e| e.to_string())?;
    }

    emit_fx_progress(&app, "done", 100.0, "Cài đặt source framework hoàn tất!");
    Ok(format!("Đã cài đặt {} vào {}", framework.to_uppercase(), res_dir.display()))
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in fs::read_dir(src).map_err(|e| e.to_string())?.flatten() {
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if src_path.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn import_local_resources(source_dir: String, server_dir: String) -> Result<String, String> {
    let src = PathBuf::from(&source_dir);
    if !src.exists() || !src.is_dir() {
        return Err("Thư mục nguồn không tồn tại.".to_string());
    }
    let folder_name = src
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "imported".to_string());
    let dest = PathBuf::from(&server_dir)
        .join("resources")
        .join("[custom]")
        .join(&folder_name);

    copy_dir_recursive(&src, &dest)?;
    Ok(format!("Đã nhập source {} vào {}", folder_name, dest.display()))
}

pub fn spawn_fxserver_internal(
    app: Option<AppHandle>,
    state: &FxServerState,
    server_dir: &str,
) -> Result<String, String> {
    let root = PathBuf::from(server_dir);
    let exe = root.join("bin").join("FXServer.exe");
    let cfg = root.join("server.cfg");

    if !exe.exists() {
        return Err("Chưa cài đặt FXServer.exe. Hãy bấm 'Tải FXServer (server.7z)' hoặc 'Nhập server.7z / .zip' trước.".to_string());
    }
    if !cfg.exists() {
        return Err("Chưa có file server.cfg. Hãy cài một Framework (QBCore / QBX / ESX) hoặc tạo server.cfg trước.".to_string());
    }

    let mut guard = state.child.lock().map_err(|e| e.to_string())?;
    if let Some(ref mut existing) = *guard {
        if existing.try_wait().ok().flatten().is_none() {
            return Err("FXServer đang chạy rồi.".to_string());
        }
    }

    let rcon_secret = format!(
        "dfive_rcon_{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(123456)
    );
    if let Ok(mut pass_guard) = state.rcon_password.lock() {
        *pass_guard = rcon_secret.clone();
    }

    let mut child = Command::new(&exe)
        .current_dir(&root)
        .arg("+exec")
        .arg("server.cfg")
        .arg("+set")
        .arg("rcon_password")
        .arg(&rcon_secret)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Không thể khởi động FXServer.exe: {e}"))?;

    if let Some(stdout) = child.stdout.take() {
        let app_clone = app.clone();
        let state_clone = state.clone();
        std::thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines().map_while(Result::ok) {
                emit_fx_log(app_clone.as_ref(), &state_clone, &line);
            }
        });
    }

    if let Some(stderr) = child.stderr.take() {
        let app_clone = app.clone();
        let state_clone = state.clone();
        std::thread::spawn(move || {
            let reader = BufReader::new(stderr);
            for line in reader.lines().map_while(Result::ok) {
                emit_fx_log(app_clone.as_ref(), &state_clone, &format!("[ERR] {line}"));
            }
        });
    }

    *guard = Some(child);
    if let Ok(mut s) = state.started_at.lock() {
        *s = Some(Instant::now());
    }
    emit_fx_log(
        app.as_ref(),
        state,
        "[DFive Admin] Đã khởi động FXServer (RCON local đã bật)...",
    );
    Ok("Đã khởi động FXServer thành công.".to_string())
}

#[tauri::command]
pub fn start_fxserver(
    app: AppHandle,
    state: tauri::State<'_, FxServerState>,
    server_dir: String,
) -> Result<String, String> {
    spawn_fxserver_internal(Some(app), &state, &server_dir)
}

#[tauri::command]
pub fn stop_fxserver(
    app: AppHandle,
    state: tauri::State<'_, FxServerState>,
) -> Result<String, String> {
    let msg = state.stop_process();
    let _ = app.emit("fxserver-log", "[DFive Admin] Đã dừng FXServer.".to_string());
    Ok(msg)
}

#[tauri::command]
pub fn send_fxserver_command(
    state: tauri::State<'_, FxServerState>,
    command: String,
) -> Result<String, String> {
    state.send_command(&command)
}

#[tauri::command]
pub fn read_server_cfg(server_dir: String) -> Result<String, String> {
    let cfg = PathBuf::from(&server_dir).join("server.cfg");
    if !cfg.exists() {
        return Ok(String::new());
    }
    fs::read_to_string(&cfg).map_err(|e| format!("Không thể đọc server.cfg: {e}"))
}

#[tauri::command]
pub fn write_server_cfg(server_dir: String, content: String) -> Result<String, String> {
    let root = PathBuf::from(&server_dir);
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let cfg = root.join("server.cfg");
    fs::write(&cfg, content).map_err(|e| format!("Không thể lưu server.cfg: {e}"))?;
    Ok("Đã lưu server.cfg thành công.".to_string())
}

#[tauri::command]
pub fn list_server_files(
    server_dir: String,
    rel_path: String,
) -> Result<Vec<ServerFileEntry>, String> {
    let root = PathBuf::from(&server_dir);
    let clean_rel = rel_path.trim().trim_start_matches('/').trim_start_matches('\\');
    let target = if clean_rel.is_empty() {
        root.clone()
    } else {
        root.join(clean_rel)
    };

    if !target.exists() {
        return Ok(Vec::new());
    }

    let mut entries = Vec::new();
    for entry in fs::read_dir(&target).map_err(|e| e.to_string())?.flatten() {
        let path = entry.path();
        let meta = entry.metadata().ok();
        let name = entry.file_name().to_string_lossy().to_string();
        let rel = if clean_rel.is_empty() {
            name.clone()
        } else {
            format!("{clean_rel}/{name}")
        };
        entries.push(ServerFileEntry {
            name,
            rel_path: rel,
            is_dir: path.is_dir(),
            size: meta.map(|m| m.len()).unwrap_or(0),
        });
    }

    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(entries)
}

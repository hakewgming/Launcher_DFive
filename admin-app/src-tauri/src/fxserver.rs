use crate::admin_config::DEFAULT_FXSERVER_7Z_URL;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::net::UdpSocket;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceEntry {
    pub name: String,
    pub state: String, // "started" | "stopped" | "starting" | "stopping" | "missing" | "unknown"
}

#[derive(Clone)]
pub struct FxServerState {
    pub child: Arc<Mutex<Option<Child>>>,
    pub logs: Arc<Mutex<Vec<String>>>,
    pub started_at: Arc<Mutex<Option<Instant>>>,
    pub rcon_password: Arc<Mutex<String>>,
    pub bridge_token: Arc<Mutex<String>>,
    pub server_port: Arc<Mutex<u16>>,
    pub resource_states: Arc<Mutex<HashMap<String, String>>>,
    pub app_handle: Arc<Mutex<Option<AppHandle>>>,
    pub http_client: reqwest::Client,
    pub sys_monitor: Arc<Mutex<(System, Instant, SystemMetrics)>>,
    pub cached_disk_scan: Arc<Mutex<Option<(String, Instant, Vec<String>, Option<String>)>>>,
    pub last_bridge_poll: Arc<Mutex<Option<Instant>>>,
    pub suppress_hitch: Arc<Mutex<bool>>,
    pub hitch_tracker: Arc<Mutex<(u64, Instant)>>,
    pub require_launcher_auth: Arc<Mutex<bool>>,
}

impl FxServerState {
    pub fn new() -> Self {
        let http_client = reqwest::Client::builder()
            .timeout(Duration::from_secs(3))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        let mut sys = System::new();
        sys.refresh_memory();
        let init_metrics = SystemMetrics {
            cpu_percent: 0.0,
            ram_used_mb: sys.used_memory() / (1024 * 1024),
            ram_total_mb: sys.total_memory() / (1024 * 1024),
            uptime_secs: 0,
        };
        let past = Instant::now() - Duration::from_secs(10);
        Self {
            child: Arc::new(Mutex::new(None)),
            logs: Arc::new(Mutex::new(Vec::new())),
            started_at: Arc::new(Mutex::new(None)),
            rcon_password: Arc::new(Mutex::new(String::new())),
            bridge_token: Arc::new(Mutex::new(String::new())),
            server_port: Arc::new(Mutex::new(30120)),
            resource_states: Arc::new(Mutex::new(HashMap::new())),
            app_handle: Arc::new(Mutex::new(None)),
            http_client,
            sys_monitor: Arc::new(Mutex::new((sys, past, init_metrics))),
            cached_disk_scan: Arc::new(Mutex::new(None)),
            last_bridge_poll: Arc::new(Mutex::new(None)),
            suppress_hitch: Arc::new(Mutex::new(true)),
            hitch_tracker: Arc::new(Mutex::new((0, Instant::now()))),
            require_launcher_auth: Arc::new(Mutex::new(true)),
        }
    }

    pub async fn bridge_post(&self, path: &str, body: serde_json::Value) -> bool {
        if !self.is_running() {
            return false;
        }
        let token = self.bridge_token.lock().map(|g| g.clone()).unwrap_or_default();
        let port = self.server_port.lock().map(|g| *g).unwrap_or(30120);
        if token.is_empty() {
            return false;
        }
        let url = format!("http://127.0.0.1:{port}/dfive_bridge{path}");
        matches!(
            self.http_client
                .post(&url)
                .header("X-DFive-Token", &token)
                .json(&body)
                .send()
                .await,
            Ok(resp) if resp.status().is_success()
        )
    }

    pub async fn bridge_allow_ip(
        &self,
        ip: &str,
        account_id: u64,
        username: &str,
        ttl_secs: u64,
    ) -> bool {
        self.bridge_post(
            "/allow-ip",
            serde_json::json!({
                "ip": ip,
                "account_id": account_id,
                "username": username,
                "ttl": ttl_secs
            }),
        )
        .await
    }

    pub async fn bridge_revoke_ip(&self, ip: &str) {
        if ip.trim().is_empty() {
            return;
        }
        let _ = self
            .bridge_post("/revoke-ip", serde_json::json!({ "ip": ip }))
            .await;
    }

    pub async fn bridge_set_require_launcher_auth(&self, enabled: bool) {
        if let Ok(mut g) = self.require_launcher_auth.lock() {
            *g = enabled;
        }
        let _ = self
            .bridge_post("/auth-config", serde_json::json!({ "requireLauncherAuth": enabled }))
            .await;
    }

    pub fn set_app_handle(&self, handle: AppHandle) {
        if let Ok(mut guard) = self.app_handle.lock() {
            *guard = Some(handle);
        }
    }

    pub fn clear_logs(&self) {
        if let Ok(mut guard) = self.logs.lock() {
            guard.clear();
        }
        if let Ok(mut ht) = self.hitch_tracker.lock() {
            *ht = (0, Instant::now());
        }
    }

    pub fn invalidate_disk_cache(&self) {
        if let Ok(mut guard) = self.cached_disk_scan.lock() {
            *guard = None;
        }
    }

    pub fn push_log(&self, line: String) {
        let clean = strip_ansi(&line);

        // Suppress FXServer hitch-warning spam so real script logs & errors stay visible
        let low = clean.to_lowercase();
        let is_hitch = low.contains("thread hitch warning") && low.contains("timer interval of");
        if is_hitch {
            let suppress = self.suppress_hitch.lock().map(|g| *g).unwrap_or(true);
            if suppress {
                let mut summary_to_emit: Option<String> = None;
                if let Ok(mut ht) = self.hitch_tracker.lock() {
                    ht.0 += 1;
                    if ht.1.elapsed() >= Duration::from_secs(60) {
                        let count = ht.0;
                        ht.0 = 0;
                        ht.1 = Instant::now();
                        summary_to_emit = Some(format!(
                            "[DFive Admin] ⚠ Đã tự động ẩn {count} dòng cảnh báo hitch (CPU/VPS tải cao) trong 60s qua để giữ Console sạch."
                        ));
                    }
                }
                if let Some(msg) = summary_to_emit {
                    if let Ok(mut guard) = self.logs.lock() {
                        guard.push(msg.clone());
                        if guard.len() > 500 {
                            let drain_n = guard.len() - 500;
                            guard.drain(0..drain_n);
                        }
                    }
                    if let Ok(guard) = self.app_handle.lock() {
                        if let Some(ref handle) = *guard {
                            let _ = handle.emit("fxserver-log", msg);
                        }
                    }
                }
                return;
            }
        }

        // Opportunistically track Started / Stopped resource lines from FXServer stdout
        if let Some(rest) = clean.split("Started resource ").nth(1) {
            if let Some(res_name) = rest.split_whitespace().next() {
                let name = res_name.trim_matches(|c: char| !c.is_alphanumeric() && c != '_' && c != '-');
                if !name.is_empty() && name != "dfive_bridge" {
                    if let Ok(mut map) = self.resource_states.lock() {
                        map.insert(name.to_string(), "started".to_string());
                    }
                }
            }
        } else if let Some(rest) = clean.split("Stopped resource ").nth(1) {
            if let Some(res_name) = rest.split_whitespace().next() {
                let name = res_name.trim_matches(|c: char| !c.is_alphanumeric() && c != '_' && c != '-');
                if !name.is_empty() && name != "dfive_bridge" {
                    if let Ok(mut map) = self.resource_states.lock() {
                        map.insert(name.to_string(), "stopped".to_string());
                    }
                }
            }
        }

        if let Ok(mut guard) = self.logs.lock() {
            guard.push(clean.clone());
            if guard.len() > 500 {
                let drain_n = guard.len() - 500;
                guard.drain(0..drain_n);
            }
        }

        if let Ok(guard) = self.app_handle.lock() {
            if let Some(ref handle) = *guard {
                let _ = handle.emit("fxserver-log", clean);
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
                        if let Ok(mut map) = self.resource_states.lock() {
                            map.clear();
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

    pub fn update_resource_states_from_list(&self, list: &[ResourceEntry]) {
        if let Ok(mut map) = self.resource_states.lock() {
            map.clear();
            for item in list {
                map.insert(item.name.clone(), item.state.clone());
            }
        }
    }

    /// Queries the internal `dfive_bridge` HTTP endpoint inside FXServer for live resource states.
    /// Throttled to once every 4s unless `force` is true (e.g., right after start/stop/restart/refresh).
    pub async fn fetch_live_resources(&self, force: bool) -> Option<Vec<ResourceEntry>> {
        if !self.is_running() {
            return None;
        }
        if !force {
            if let Ok(guard) = self.last_bridge_poll.lock() {
                if let Some(last) = *guard {
                    if last.elapsed() < Duration::from_secs(4) {
                        return None;
                    }
                }
            }
        }
        if let Ok(mut guard) = self.last_bridge_poll.lock() {
            *guard = Some(Instant::now());
        }

        let token = self.bridge_token.lock().map(|g| g.clone()).unwrap_or_default();
        let port = self.server_port.lock().map(|g| *g).unwrap_or(30120);
        if token.is_empty() {
            return None;
        }

        let url = format!("http://127.0.0.1:{port}/dfive_bridge/resources");
        let resp = self
            .http_client
            .get(&url)
            .header("X-DFive-Token", &token)
            .timeout(Duration::from_millis(1500))
            .send()
            .await
            .ok()?;

        if !resp.status().is_success() {
            return None;
        }

        let val: serde_json::Value = resp.json().await.ok()?;
        let arr = val.get("resources")?.as_array()?;
        let mut out = Vec::with_capacity(arr.len());
        for item in arr {
            if let (Some(name), Some(state)) = (
                item.get("name").and_then(|v| v.as_str()),
                item.get("state").and_then(|v| v.as_str()),
            ) {
                out.push(ResourceEntry {
                    name: name.to_string(),
                    state: state.to_string(),
                });
            }
        }
        self.update_resource_states_from_list(&out);
        Some(out)
    }

    /// Sends a command to FXServer via:
    /// 1) Internal `dfive_bridge` HTTP handler (native `ExecuteCommand`, 100% reliable on Windows)
    /// 2) Native FXServer UDP RCON fallback
    /// 3) Piped CRLF stdin fallback
    pub async fn send_command_async(&self, command: &str) -> Result<String, String> {
        let clean_cmd = command.trim();
        if clean_cmd.is_empty() {
            return Err("Lệnh trống.".to_string());
        }
        if !self.is_running() {
            return Err("FXServer chưa chạy.".to_string());
        }

        self.push_log(format!("> {clean_cmd}"));

        let token = self.bridge_token.lock().map(|g| g.clone()).unwrap_or_default();
        let port = self.server_port.lock().map(|g| *g).unwrap_or(30120);

        // 1. Primary: dfive_bridge HTTP ExecuteCommand (exact same native API as txAdmin)
        if !token.is_empty() {
            let url = format!("http://127.0.0.1:{port}/dfive_bridge/exec");
            if let Ok(resp) = self
                .http_client
                .post(&url)
                .header("X-DFive-Token", &token)
                .json(&serde_json::json!({ "command": clean_cmd }))
                .send()
                .await
            {
                if resp.status().is_success() {
                    let lower = clean_cmd.to_lowercase();
                    if lower == "refresh" {
                        self.invalidate_disk_cache();
                    }
                    if lower.starts_with("ensure ")
                        || lower.starts_with("start ")
                        || lower.starts_with("stop ")
                        || lower.starts_with("restart ")
                        || lower == "refresh"
                    {
                        tokio::time::sleep(Duration::from_millis(220)).await;
                        let _ = self.fetch_live_resources(true).await;
                    }
                    return Ok(format!("Đã thực thi lệnh: {clean_cmd}"));
                }
            }
        }

        // 2. Fallback: native FXServer UDP RCON on 127.0.0.1:<port>
        let pass = self.rcon_password.lock().map(|g| g.clone()).unwrap_or_default();
        if !pass.is_empty() {
            if let Ok(sock) = UdpSocket::bind("127.0.0.1:0") {
                let _ = sock.set_read_timeout(Some(Duration::from_millis(1000)));
                let mut packet = vec![0xff, 0xff, 0xff, 0xff];
                packet.extend_from_slice(format!("rcon {pass} {clean_cmd}\n").as_bytes());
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

        // 3. Fallback: write CRLF to piped stdin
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
        // 1. Gracefully kick all connected players via dfive_bridge BEFORE killing FXServer.exe
        // so every DFive Client immediately receives a clean DropPlayer disconnect packet (<1s)
        let is_running = self
            .child
            .lock()
            .ok()
            .and_then(|mut g| g.as_mut().map(|c| c.try_wait().ok().flatten().is_none()))
            .unwrap_or(false);

        if is_running {
            let port = self.server_port.lock().map(|p| *p).unwrap_or(30120);
            let token = self
                .bridge_token
                .lock()
                .map(|t| t.clone())
                .unwrap_or_default();
            if !token.is_empty() {
                let body = serde_json::json!({
                    "reason": "Máy chủ Dual Fate Roleplay đang tắt hoặc khởi động lại. Vui lòng kết nối lại sau giây lát!"
                })
                .to_string();
                let addr: std::net::SocketAddr = ([127, 0, 0, 1], port).into();
                if let Ok(mut stream) =
                    std::net::TcpStream::connect_timeout(&addr, Duration::from_millis(1200))
                {
                    let _ = stream.set_write_timeout(Some(Duration::from_millis(1200)));
                    let _ = stream.set_read_timeout(Some(Duration::from_millis(1200)));
                    let req = format!(
                        "POST /dfive_bridge/kick-all HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nx-dfive-token: {token}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = stream.write_all(req.as_bytes());
                    let _ = stream.flush();
                    let mut buf = [0u8; 256];
                    let _ = std::io::Read::read(&mut stream, &mut buf);
                    // Give FXServer 750ms to flush UDP disconnect packets to all connected clients
                    std::thread::sleep(Duration::from_millis(750));
                }
            }
        }

        if let Ok(mut guard) = self.child.lock() {
            if let Some(mut child) = guard.take() {
                let _ = child.kill();
                let _ = child.wait();
                if let Ok(mut s) = self.started_at.lock() {
                    *s = None;
                }
                if let Ok(mut map) = self.resource_states.lock() {
                    map.clear();
                }
                self.push_log("[DFive Admin] ⏹ Đã ngắt kết nối người chơi & dừng FXServer.".to_string());
                return "Đã ngắt kết nối người chơi & dừng FXServer.".to_string();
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
    pub resources: Vec<ResourceEntry>,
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
    if let Some(a) = app {
        state.set_app_handle(a.clone());
    }
    state.push_log(line.to_string());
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
            if name.starts_with('.')
                || name == "node_modules"
                || name == "txData"
                || name == "[dfive]"
                || name == "dfive_bridge"
            {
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

pub fn build_status_info(
    state: &FxServerState,
    runtime_dir: &str,
    data_dir: &str,
) -> FxServerStatusInfo {
    let bin_exe = PathBuf::from(runtime_dir).join("bin").join("FXServer.exe");
    let data_root = PathBuf::from(data_dir);
    let cfg_path = data_root.join("server.cfg");
    let res_dir = data_root.join("resources");
    let running = state.is_running();

    // Cache recursive disk scan for 15s per data_dir to avoid NTFS I/O spikes on VPS
    let (installed, detected_framework) = {
        let mut cached_hit: Option<(Vec<String>, Option<String>)> = None;
        if let Ok(guard) = state.cached_disk_scan.lock() {
            if let Some((ref cached_dir, ref at, ref list, ref fw)) = *guard {
                if cached_dir == data_dir && at.elapsed() < Duration::from_secs(15) {
                    cached_hit = Some((list.clone(), fw.clone()));
                }
            }
        }
        if let Some(hit) = cached_hit {
            hit
        } else {
            let list = list_top_resources(&res_dir);
            let fw = detect_framework(&res_dir);
            if let Ok(mut guard) = state.cached_disk_scan.lock() {
                *guard = Some((data_dir.to_string(), Instant::now(), list.clone(), fw.clone()));
            }
            (list, fw)
        }
    };

    let live_map = state
        .resource_states
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();

    let mut resources: Vec<ResourceEntry> = installed
        .iter()
        .map(|name| {
            let st = if running {
                live_map
                    .get(name)
                    .cloned()
                    .unwrap_or_else(|| "stopped".to_string())
            } else {
                "stopped".to_string()
            };
            ResourceEntry {
                name: name.clone(),
                state: st,
            }
        })
        .collect();

    // Include any runtime-discovered resources not caught by static folder scan
    if running {
        for (name, st) in &live_map {
            if name != "dfive_bridge" && !resources.iter().any(|r| r.name == *name) {
                resources.push(ResourceEntry {
                    name: name.clone(),
                    state: st.clone(),
                });
            }
        }
        resources.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    }

    FxServerStatusInfo {
        server_dir: data_dir.to_string(),
        runtime_installed: bin_exe.exists(),
        config_exists: cfg_path.exists(),
        running,
        uptime_secs: state.uptime_secs(),
        installed_resources: installed,
        resources,
        detected_framework,
    }
}

#[tauri::command]
pub async fn get_fxserver_status(
    state: tauri::State<'_, FxServerState>,
    server_dir: String,
    base_dir: Option<String>,
) -> Result<FxServerStatusInfo, String> {
    let effective = base_dir
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| server_dir.clone());
    if state.is_running() {
        let _ = state.fetch_live_resources(false).await;
    }
    Ok(build_status_info(&state, &server_dir, &effective))
}

pub fn collect_system_metrics(state: &FxServerState) -> SystemMetrics {
    let uptime = state.uptime_secs();
    if let Ok(mut guard) = state.sys_monitor.lock() {
        let (ref mut sys, ref mut last_refresh, ref mut cached) = *guard;
        if last_refresh.elapsed() >= Duration::from_secs(3) {
            sys.refresh_cpu_usage();
            sys.refresh_memory();
            *last_refresh = Instant::now();
            *cached = SystemMetrics {
                cpu_percent: sys.global_cpu_usage(),
                ram_used_mb: sys.used_memory() / (1024 * 1024),
                ram_total_mb: sys.total_memory() / (1024 * 1024),
                uptime_secs: uptime,
            };
        } else {
            cached.uptime_secs = uptime;
        }
        return cached.clone();
    }
    SystemMetrics {
        cpu_percent: 0.0,
        ram_used_mb: 0,
        ram_total_mb: 0,
        uptime_secs: uptime,
    }
}

#[tauri::command]
pub fn get_system_metrics(state: tauri::State<'_, FxServerState>) -> SystemMetrics {
    collect_system_metrics(&state)
}

#[tauri::command]
pub fn clear_fxserver_logs(state: tauri::State<'_, FxServerState>) -> Result<(), String> {
    state.clear_logs();
    Ok(())
}

#[tauri::command]
pub fn set_hitch_filter(
    state: tauri::State<'_, FxServerState>,
    hide_hitch: bool,
) -> Result<bool, String> {
    if let Ok(mut g) = state.suppress_hitch.lock() {
        *g = hide_hitch;
    }
    Ok(hide_hitch)
}

pub async fn fetch_live_players_internal(state: &FxServerState, port: u16) -> Vec<LivePlayer> {
    if !state.is_running() {
        return Vec::new();
    }
    let url = format!("http://127.0.0.1:{port}/players.json");
    match state
        .http_client
        .get(&url)
        .timeout(Duration::from_millis(1200))
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => {
            resp.json::<Vec<LivePlayer>>().await.unwrap_or_default()
        }
        _ => Vec::new(),
    }
}

#[tauri::command]
pub async fn get_live_players(
    state: tauri::State<'_, FxServerState>,
    port: u16,
) -> Result<Vec<LivePlayer>, String> {
    Ok(fetch_live_players_internal(&state, port).await)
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

const DFIVE_BRIDGE_MANIFEST: &str = r#"fx_version 'cerulean'
games { 'gta5', 'rdr3' }

author 'DFive Admin'
description 'Internal DFive Admin HTTP Bridge & DFive Account Identity Provider'
version '1.1.0'

server_only 'yes'
server_script 'server.lua'

server_exports {
    'GetPlayerLicense',
    'GetPlayerAccount'
}
"#;

const DFIVE_BRIDGE_SERVER_LUA: &str = r#"local allowedIps = {}
local playerAccounts = {}
local lastVerifiedByIp = {}
local requireLauncherAuth = true

local function getToken()
    return GetConvar('dfive_bridge_token', '')
end

local function isDevMode()
    return GetConvarInt('dfive_ac_dev_mode', 0) == 1
end

local function isAuthorized(req)
    local expected = getToken()
    if expected == '' then return false end
    local headers = req.headers or {}
    local provided = headers['x-dfive-token'] or headers['X-DFive-Token'] or ''
    return provided == expected
end

local function normalizeIp(raw)
    if not raw or raw == '' then return '' end
    local ip = tostring(raw):gsub('^::ffff:', '')
    ip = ip:gsub(':%d+$', '')
    return ip
end

local function sanitizeIdPart(raw, maxLen)
    local s = tostring(raw or ''):lower():gsub('[^a-z0-9_]', '')
    if s == '' then return '' end
    if maxLen and #s > maxLen then
        s = s:sub(1, maxLen)
    end
    return s
end

-- Stable 32-bit FNV-1a hex hash (8 chars) for dev fallback
local function hashHex(str)
    local hash = 2166136261
    local s = tostring(str or 'unknown')
    for i = 1, #s do
        hash = (hash ~ s:byte(i)) & 0xffffffff
        hash = (hash * 16777619) & 0xffffffff
    end
    return string.format('%08x', hash)
end

-- Deterministic 34-char lowercase hex digest (136 bits) so total license length is always 48 chars
-- Format: "license:dfive_<34_hex>" (exact 48 chars, matching Rockstar license length & MySQL VARCHAR(50))
local function hashLongHex34(seed)
    local salt = GetConvar('dfive_license_salt', 'dfive_dual_fate_rp_v1')
    local parts = {}
    for r = 1, 5 do
        parts[r] = hashHex(salt .. ':r' .. tostring(r) .. ':' .. tostring(seed) .. ':dfive')
    end
    return table.concat(parts):sub(1, 34)
end

-- Always returns fixed 48-char "license:dfive_<34_hex>" bound permanently to dfive_auth account_id
local function buildDFiveLicense(accountId, username)
    local idPart = ''
    if accountId ~= nil and tostring(accountId) ~= '' and tostring(accountId) ~= '0' then
        idPart = 'uid:' .. sanitizeIdPart(accountId, 36)
    elseif username ~= nil and tostring(username) ~= '' then
        idPart = 'usr:' .. sanitizeIdPart(username, 36)
    end
    if idPart == '' then return nil end
    return 'license:dfive_' .. hashLongHex34(idPart)
end

local function resolveDevFallbackLicense(src)
    local ids = GetPlayerIdentifiers(src) or {}
    local steamId, discordId
    for _, id in ipairs(ids) do
        if type(id) == 'string' then
            if id:sub(1, 6) == 'steam:' then
                steamId = id:sub(7)
            elseif id:sub(1, 8) == 'discord:' then
                discordId = id:sub(9)
            end
        end
    end
    if steamId and steamId ~= '' then
        return 'license:dfive_' .. hashLongHex34('dev_steam:' .. sanitizeIdPart(steamId, 36))
    end
    if discordId and discordId ~= '' then
        return 'license:dfive_' .. hashLongHex34('dev_discord:' .. sanitizeIdPart(discordId, 36))
    end
    local endpoint = normalizeIp(GetPlayerEndpoint(src))
    local pName = GetPlayerName(src) or ''
    local seed = (pName ~= '' and (pName .. '@' .. endpoint)) or endpoint
    return 'license:dfive_' .. hashLongHex34('dev_ep:' .. seed)
end

local function listResources()
    local count = GetNumResources()
    local items = {}
    for i = 0, count - 1 do
        local name = GetResourceByFindIndex(i)
        if name and name ~= 'dfive_bridge' and name ~= '_cfx_internal' and name ~= 'monitor' then
            items[#items + 1] = {
                name = name,
                state = GetResourceState(name) or 'unknown'
            }
        end
    end
    table.sort(items, function(a, b) return a.name < b.name end)
    return items
end

local function getPlayerAccount(src)
    if src == nil then return nil end
    local key = tostring(src)
    local rec = playerAccounts[key]
    if rec and rec.license then
        return rec
    end

    -- Late lookup by IP in case a resource queries before playerConnecting finished storing
    local endpoint = normalizeIp(GetPlayerEndpoint(src))
    local now = os.time()
    local ticket = endpoint ~= '' and allowedIps[endpoint] or nil
    if ticket and ticket.expires and now <= ticket.expires then
        local lic = buildDFiveLicense(ticket.account_id, ticket.username)
        if lic then
            rec = {
                account_id = ticket.account_id,
                username = ticket.username,
                license = lic,
                endpoint = endpoint,
                is_dev_fallback = false
            }
            playerAccounts[key] = rec
            lastVerifiedByIp[endpoint] = {
                account_id = ticket.account_id,
                username = ticket.username,
                license = lic,
                expires = now + 43200
            }
            return rec
        end
    end

    local cached = endpoint ~= '' and lastVerifiedByIp[endpoint] or nil
    if cached and cached.expires and now <= cached.expires and cached.license then
        rec = {
            account_id = cached.account_id,
            username = cached.username,
            license = cached.license,
            endpoint = endpoint,
            is_dev_fallback = false
        }
        playerAccounts[key] = rec
        return rec
    end

    -- Strict Production Rule: when requireLauncherAuth is ON, NEVER mint fallback licenses (even with sv_lan 1)
    -- unless Admin explicitly enables dfive_ac_dev_mode 1.
    if isDevMode() or (not requireLauncherAuth) then
        local fallbackLic = resolveDevFallbackLicense(src)
        print(string.format('^3[DFive Auth] Fallback license for src=%s (%s): %s^0', key, tostring(GetPlayerName(src) or 'unknown'), fallbackLic))
        rec = {
            account_id = 0,
            username = tostring(GetPlayerName(src) or 'dev'),
            license = fallbackLic,
            endpoint = endpoint,
            is_dev_fallback = true
        }
        playerAccounts[key] = rec
        return rec
    end

    return nil
end

local function getPlayerLicense(src)
    local rec = getPlayerAccount(src)
    if rec and rec.license then
        return rec.license
    end
    return nil
end

exports('GetPlayerLicense', getPlayerLicense)
exports('GetPlayerAccount', getPlayerAccount)

-- Deep FXServer Sync: authenticate via DFive Launcher play ticket & bind DFive license before qb-core
AddEventHandler('playerConnecting', function(playerName, _setKickReason, deferrals)
    local src = source
    local key = tostring(src)
    local endpoint = normalizeIp(GetPlayerEndpoint(src))
    local ticket = endpoint ~= '' and allowedIps[endpoint] or nil
    local now = os.time()
    local hasValidTicket = ticket and ticket.expires and now <= ticket.expires
    local cached = endpoint ~= '' and lastVerifiedByIp[endpoint] or nil
    local hasCachedSession = cached and cached.expires and now <= cached.expires and cached.license

    -- Bind synchronously BEFORE any Wait() so qb-core playerConnecting never reads nil!
    if hasValidTicket then
        local lic = buildDFiveLicense(ticket.account_id, ticket.username)
        if lic then
            playerAccounts[key] = {
                account_id = ticket.account_id,
                username = ticket.username,
                license = lic,
                endpoint = endpoint,
                is_dev_fallback = false
            }
            lastVerifiedByIp[endpoint] = {
                account_id = ticket.account_id,
                username = ticket.username,
                license = lic,
                expires = now + 43200
            }
        end
    elseif hasCachedSession then
        playerAccounts[key] = {
            account_id = cached.account_id,
            username = cached.username,
            license = cached.license,
            endpoint = endpoint,
            is_dev_fallback = false
        }
    end

    if not requireLauncherAuth then
        if not playerAccounts[key] then
            local fallbackLic = resolveDevFallbackLicense(src)
            print(string.format('^3[DFive Auth] No ticket (auth optional) for %s (%s), using license %s^0', tostring(playerName), endpoint, fallbackLic))
            playerAccounts[key] = {
                account_id = 0,
                username = tostring(playerName or 'player'),
                license = fallbackLic,
                endpoint = endpoint,
                is_dev_fallback = true
            }
        end
        return
    end

    deferrals.defer()
    Wait(50)
    deferrals.update('Đang xác thực phiên đăng nhập DFive Launcher...')

    if playerAccounts[key] and playerAccounts[key].license then
        local rec = playerAccounts[key]
        print(string.format('^2[DFive Auth] Cho phep ^7%s ^2(%s - TK: %s - %s) vao server tu DFive Launcher!^0', tostring(playerName), endpoint, tostring(rec.username), rec.license))
        deferrals.done()
    elseif isDevMode() then
        local fallbackLic = resolveDevFallbackLicense(src)
        playerAccounts[key] = {
            account_id = 0,
            username = tostring(playerName or 'dev'),
            license = fallbackLic,
            endpoint = endpoint,
            is_dev_fallback = true
        }
        print(string.format('^3[DFive Auth][DEV] Bypass ticket for ^7%s ^3(%s) -> %s^0', tostring(playerName), endpoint, fallbackLic))
        deferrals.done()
    else
        print(string.format('^1[DFive Auth] Tu choi ^7%s ^1(%s): chua dang nhap qua DFive Launcher!^0', tostring(playerName), endpoint))
        deferrals.done('⛔ Bạn phải đăng nhập tài khoản và bấm CHƠI NGAY trên ứng dụng DFive Launcher chính thức để vào server!')
    end
end)

-- Remap temporary connecting source ID -> permanent server source ID
AddEventHandler('playerJoining', function(oldId)
    local newSrc = tostring(source)
    local oldKey = tostring(oldId)
    if playerAccounts[oldKey] then
        playerAccounts[newSrc] = playerAccounts[oldKey]
        if oldKey ~= newSrc then
            playerAccounts[oldKey] = nil
        end
    else
        -- Re-bind by IP if playerConnecting was missed
        getPlayerAccount(source)
    end
end)

AddEventHandler('playerDropped', function()
    playerAccounts[tostring(source)] = nil
end)

SetHttpHandler(function(req, res)
    if not isAuthorized(req) then
        res.writeHead(403, { ['Content-Type'] = 'application/json' })
        res.send(json.encode({ ok = false, message = 'Forbidden' }))
        return
    end

    if req.path == '/resources' and req.method == 'GET' then
        res.writeHead(200, { ['Content-Type'] = 'application/json' })
        res.send(json.encode({ ok = true, resources = listResources(), requireLauncherAuth = requireLauncherAuth }))
        return
    end

    if req.path == '/allow-ip' and req.method == 'POST' then
        req.setDataHandler(function(body)
            local okParse, payload = pcall(json.decode, body or '{}')
            if okParse and type(payload) == 'table' and type(payload.ip) == 'string' then
                local ip = normalizeIp(payload.ip)
                -- First-time game cache verification + resource install can take 10-25 minutes,
                -- so enforce at least 60 minutes TTL on play tickets.
                local rawTtl = tonumber(payload.ttl) or 3600
                local ttl = math.max(rawTtl, 3600)
                local accountId = payload.account_id or payload.accountId or payload.uid
                local username = tostring(payload.username or 'Player')
                local now = os.time()
                allowedIps[ip] = {
                    account_id = accountId,
                    username = username,
                    expires = now + ttl
                }
                local lic = buildDFiveLicense(accountId, username)
                if lic then
                    lastVerifiedByIp[ip] = {
                        account_id = accountId,
                        username = username,
                        license = lic,
                        expires = now + 43200
                    }
                end
                print(string.format('^5[DFive Auth] Da cap ve vao server cho %s (account_id=%s, ip=%s) trong %ds^0', username, tostring(accountId or 'n/a'), ip, ttl))
            end
            res.writeHead(200, { ['Content-Type'] = 'application/json' })
            res.send(json.encode({ ok = true }))
        end)
        return
    end

    if req.path == '/revoke-ip' and req.method == 'POST' then
        req.setDataHandler(function(body)
            local okParse, payload = pcall(json.decode, body or '{}')
            if okParse and type(payload) == 'table' and type(payload.ip) == 'string' then
                local ip = normalizeIp(payload.ip)
                allowedIps[ip] = nil
                lastVerifiedByIp[ip] = nil
                -- Also kick currently connected player with that IP if online
                for _, pid in ipairs(GetPlayers()) do
                    if normalizeIp(GetPlayerEndpoint(pid)) == ip then
                        DropPlayer(pid, 'Tài khoản DFive của bạn đã bị khóa bởi quản trị viên.')
                    end
                end
            end
            res.writeHead(200, { ['Content-Type'] = 'application/json' })
            res.send(json.encode({ ok = true }))
        end)
        return
    end

    if req.path == '/kick-all' and req.method == 'POST' then
        req.setDataHandler(function(body)
            local okParse, payload = pcall(json.decode, body or '{}')
            local reason = (okParse and type(payload) == 'table' and type(payload.reason) == 'string' and payload.reason ~= '')
                and payload.reason
                or 'Máy chủ Dual Fate Roleplay đang tắt hoặc khởi động lại. Vui lòng kết nối lại sau giây lát!'
            local kicked = 0
            for _, pid in ipairs(GetPlayers()) do
                DropPlayer(pid, reason)
                kicked = kicked + 1
            end
            print(string.format('^3[DFive Admin] Da ngat ket noi %d nguoi choi truoc khi dung/khoi dong lai FXServer.^0', kicked))
            res.writeHead(200, { ['Content-Type'] = 'application/json' })
            res.send(json.encode({ ok = true, kicked = kicked }))
        end)
        return
    end

    if req.path == '/auth-config' and req.method == 'POST' then
        req.setDataHandler(function(body)
            local okParse, payload = pcall(json.decode, body or '{}')
            if okParse and type(payload) == 'table' and type(payload.requireLauncherAuth) == 'boolean' then
                requireLauncherAuth = payload.requireLauncherAuth
                print(string.format('^3[DFive Auth] Bat buoc dang nhap qua DFive Launcher: %s^0', tostring(requireLauncherAuth)))
            end
            res.writeHead(200, { ['Content-Type'] = 'application/json' })
            res.send(json.encode({ ok = true, requireLauncherAuth = requireLauncherAuth }))
        end)
        return
    end

    if req.path == '/exec' and req.method == 'POST' then
        req.setDataHandler(function(body)
            local okParse, payload = pcall(json.decode, body or '{}')
            local cmd = (okParse and type(payload) == 'table' and type(payload.command) == 'string') and payload.command or ''
            cmd = cmd:match('^%s*(.-)%s*$') or ''
            if cmd == '' then
                res.writeHead(400, { ['Content-Type'] = 'application/json' })
                res.send(json.encode({ ok = false, message = 'Empty command' }))
                return
            end
            ExecuteCommand(cmd)
            res.writeHead(200, { ['Content-Type'] = 'application/json' })
            res.send(json.encode({ ok = true, command = cmd, resources = listResources() }))
        end)
        return
    end

    res.writeHead(404, { ['Content-Type'] = 'application/json' })
    res.send(json.encode({ ok = false, message = 'Not found' }))
end)
"#;

fn find_named_dir_recursive(root: &Path, target_name: &str, max_depth: usize) -> Option<PathBuf> {
    if max_depth == 0 {
        return None;
    }
    let entries = fs::read_dir(root).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if entry
                .file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case(target_name)
            {
                return Some(path);
            }
            if let Some(found) = find_named_dir_recursive(&path, target_name, max_depth - 1) {
                return Some(found);
            }
        }
    }
    None
}

fn ensure_qbcore_dfive_license_patch(base_dir: &Path) {
    let resources_dir = base_dir.join("resources");
    let Some(qb_dir) = find_named_dir_recursive(&resources_dir, "qb-core", 5) else {
        return;
    };

    // 1. Patch qb-core/server/functions.lua so QBCore.Functions.GetIdentifier falls back to dfive_bridge
    let func_path = qb_dir.join("server").join("functions.lua");
    if let Ok(raw) = fs::read_to_string(&func_path) {
        if !raw.contains("exports['dfive_bridge']:GetPlayerLicense") {
            if let Some(start) = raw.find("function QBCore.Functions.GetIdentifier(") {
                if let Some(rel_end) = raw[start..].find("\nend") {
                    let end = start + rel_end + "\nend".len();
                    let replacement = r#"function QBCore.Functions.GetIdentifier(source, idtype)
    if GetConvarInt('sv_fxdkMode', 0) == 1 then return 'license:fxdk' end
    local targetType = idtype or 'license'
    local identifiers = GetPlayerIdentifiers(source)
    for _, identifier in pairs(identifiers) do
        if string.find(identifier, targetType) then
            return identifier
        end
    end
    if targetType == 'license' or targetType == 'license2' then
        if GetResourceState('dfive_bridge') == 'started' then
            local ok, dfiveLic = pcall(function()
                return exports['dfive_bridge']:GetPlayerLicense(source)
            end)
            if ok and type(dfiveLic) == 'string' and dfiveLic ~= '' then
                return dfiveLic
            end
        end
    end
    return nil
end"#;
                    let mut patched = String::with_capacity(raw.len() + 512);
                    patched.push_str(&raw[..start]);
                    patched.push_str(replacement);
                    patched.push_str(&raw[end..]);
                    let _ = fs::write(func_path.with_extension("lua.bak"), &raw);
                    let _ = fs::write(&func_path, patched);
                }
            }
        }
    }

    // 2. Patch direct GetPlayerIdentifierByType(src, 'license') calls in qb-core/server/events.lua & player.lua
    for rel in ["events.lua", "player.lua"] {
        let p = qb_dir.join("server").join(rel);
        if let Ok(raw) = fs::read_to_string(&p) {
            if raw.contains("GetPlayerIdentifierByType(") {
                let updated = raw
                    .replace("GetPlayerIdentifierByType(src, 'license')", "QBCore.Functions.GetIdentifier(src, 'license')")
                    .replace("GetPlayerIdentifierByType(src, \"license\")", "QBCore.Functions.GetIdentifier(src, 'license')")
                    .replace("GetPlayerIdentifierByType(source, 'license')", "QBCore.Functions.GetIdentifier(source, 'license')")
                    .replace("GetPlayerIdentifierByType(source, \"license\")", "QBCore.Functions.GetIdentifier(source, 'license')")
                    .replace("GetPlayerIdentifierByType(src, 'license2')", "QBCore.Functions.GetIdentifier(src, 'license2')")
                    .replace("GetPlayerIdentifierByType(source, 'license2')", "QBCore.Functions.GetIdentifier(source, 'license2')");
                if updated != raw {
                    let _ = fs::write(p.with_extension("lua.bak"), &raw);
                    let _ = fs::write(&p, updated);
                }
            }
        }
    }
}

const DFIVE_LOADSCREEN_MANIFEST: &[u8] =
    include_bytes!("../../../fxserver-resources/dfive_loadingscreen/fxmanifest.lua");
const DFIVE_LOADSCREEN_CLIENT: &[u8] =
    include_bytes!("../../../fxserver-resources/dfive_loadingscreen/client.lua");
const DFIVE_LOADSCREEN_HTML: &[u8] =
    include_bytes!("../../../fxserver-resources/dfive_loadingscreen/html/index.html");
const DFIVE_LOADSCREEN_BG1: &[u8] =
    include_bytes!("../../../fxserver-resources/dfive_loadingscreen/html/bg.jpg");
const DFIVE_LOADSCREEN_BG2: &[u8] =
    include_bytes!("../../../fxserver-resources/dfive_loadingscreen/html/bg2.jpg");
const DFIVE_LOADSCREEN_BG3: &[u8] =
    include_bytes!("../../../fxserver-resources/dfive_loadingscreen/html/bg3.jpg");
const DFIVE_LOADSCREEN_LOGO: &[u8] =
    include_bytes!("../../../fxserver-resources/dfive_loadingscreen/html/logo.png");
const DFIVE_LOADSCREEN_BGM: &[u8] =
    include_bytes!("../../../fxserver-resources/dfive_loadingscreen/html/audio/theme.mp3");

fn write_if_size_differs(path: &Path, bytes: &[u8]) {
    let same = fs::metadata(path)
        .map(|m| m.len() == bytes.len() as u64)
        .unwrap_or(false);
    if !same {
        let _ = fs::write(path, bytes);
    }
}

fn ensure_dfive_loadingscreen_resource(base_dir: &Path) {
    let ls_dir = base_dir
        .join("resources")
        .join("[dfive]")
        .join("dfive_loadingscreen");
    let html_dir = ls_dir.join("html");
    let audio_dir = html_dir.join("audio");
    if fs::create_dir_all(&audio_dir).is_err() {
        return;
    }

    let _ = fs::write(ls_dir.join("fxmanifest.lua"), DFIVE_LOADSCREEN_MANIFEST);
    let _ = fs::write(ls_dir.join("client.lua"), DFIVE_LOADSCREEN_CLIENT);
    let _ = fs::write(html_dir.join("index.html"), DFIVE_LOADSCREEN_HTML);
    write_if_size_differs(&html_dir.join("bg.jpg"), DFIVE_LOADSCREEN_BG1);
    write_if_size_differs(&html_dir.join("bg2.jpg"), DFIVE_LOADSCREEN_BG2);
    write_if_size_differs(&html_dir.join("bg3.jpg"), DFIVE_LOADSCREEN_BG3);
    write_if_size_differs(&html_dir.join("logo.png"), DFIVE_LOADSCREEN_LOGO);
    write_if_size_differs(&audio_dir.join("theme.mp3"), DFIVE_LOADSCREEN_BGM);

    // Replace default qb-loading with dfive_loadingscreen in server.cfg automatically
    let cfg_path = base_dir.join("server.cfg");
    if let Ok(raw) = fs::read_to_string(&cfg_path) {
        let mut changed = false;
        let mut has_dfive_ls = false;
        let mut out_lines: Vec<String> = Vec::new();
        for line in raw.lines() {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();
            if lower.starts_with("ensure dfive_loadingscreen")
                || lower.starts_with("start dfive_loadingscreen")
            {
                has_dfive_ls = true;
                out_lines.push(line.to_string());
            } else if !trimmed.starts_with('#')
                && (lower == "ensure qb-loading" || lower == "start qb-loading")
            {
                out_lines.push(format!("# {trimmed} # replaced by dfive_loadingscreen"));
                changed = true;
            } else {
                out_lines.push(line.to_string());
            }
        }
        if !has_dfive_ls {
            out_lines.push("ensure dfive_loadingscreen".to_string());
            changed = true;
        }
        if changed {
            let _ = fs::write(&cfg_path, out_lines.join("\n") + "\n");
        }
    }
}

fn ensure_dfive_bridge_resource(base_dir: &Path) -> Result<(), String> {
    let bridge_dir = base_dir.join("resources").join("[dfive]").join("dfive_bridge");
    fs::create_dir_all(&bridge_dir)
        .map_err(|e| format!("Không thể tạo thư mục dfive_bridge: {e}"))?;
    fs::write(bridge_dir.join("fxmanifest.lua"), DFIVE_BRIDGE_MANIFEST)
        .map_err(|e| format!("Không thể ghi dfive_bridge/fxmanifest.lua: {e}"))?;
    fs::write(bridge_dir.join("server.lua"), DFIVE_BRIDGE_SERVER_LUA)
        .map_err(|e| format!("Không thể ghi dfive_bridge/server.lua: {e}"))?;
    ensure_qbcore_dfive_license_patch(base_dir);
    ensure_dfive_loadingscreen_resource(base_dir);
    Ok(())
}

fn detect_port_from_server_cfg(cfg_path: &Path) -> Option<u16> {
    let raw = fs::read_to_string(cfg_path).ok()?;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') || trimmed.starts_with("//") {
            continue;
        }
        if trimmed.to_lowercase().starts_with("endpoint_add_tcp") {
            if let Some(colon_idx) = trimmed.rfind(':') {
                let port_part: String = trimmed[colon_idx + 1..]
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect();
                if let Ok(p) = port_part.parse::<u16>() {
                    return Some(p);
                }
            }
        }
    }
    None
}

pub fn spawn_fxserver_internal(
    app: Option<AppHandle>,
    state: &FxServerState,
    runtime_dir: &str,
    base_dir: &str,
    onesync: &str,
    port: u16,
) -> Result<String, String> {
    let exe = PathBuf::from(runtime_dir).join("bin").join("FXServer.exe");
    let work_dir = PathBuf::from(base_dir);
    let cfg = work_dir.join("server.cfg");

    if !exe.exists() {
        return Err("Chưa cài đặt FXServer.exe. Hãy bấm 'Tải FXServer (server.7z)' hoặc 'Nhập .7z / .zip' trước.".to_string());
    }
    if !cfg.exists() {
        return Err(format!(
            "Chưa có file server.cfg trong {}. Hãy chạy Recipe Deployer (5 bước) trước.",
            work_dir.display()
        ));
    }

    let mut guard = state.child.lock().map_err(|e| e.to_string())?;
    if let Some(ref mut existing) = *guard {
        if existing.try_wait().ok().flatten().is_none() {
            return Err("FXServer đang chạy rồi.".to_string());
        }
    }

    // Install internal dfive_bridge Lua helper so Start/Stop/Restart/Refresh works 100% natively
    let _ = ensure_dfive_bridge_resource(&work_dir);

    let effective_port = detect_port_from_server_cfg(&cfg).unwrap_or(port);

    let now_nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(123456);
    let rcon_secret = format!("dfive_rcon_{now_nanos}");
    let bridge_secret = format!("dfive_bridge_{now_nanos:x}");

    if let Ok(mut pass_guard) = state.rcon_password.lock() {
        *pass_guard = rcon_secret.clone();
    }
    if let Ok(mut tok_guard) = state.bridge_token.lock() {
        *tok_guard = bridge_secret.clone();
    }
    if let Ok(mut port_guard) = state.server_port.lock() {
        *port_guard = effective_port;
    }
    if let Ok(mut map) = state.resource_states.lock() {
        map.clear();
    }

    let onesync_val = match onesync.trim().to_lowercase().as_str() {
        "on" | "legacy" | "off" => onesync.trim().to_lowercase(),
        _ => "on".to_string(),
    };

    let mut child = Command::new(&exe)
        .current_dir(&work_dir)
        .arg("+add_ace")
        .arg("resource.dfive_bridge")
        .arg("command")
        .arg("allow")
        .arg("+set")
        .arg("dfive_bridge_token")
        .arg(&bridge_secret)
        .arg("+ensure")
        .arg("dfive_bridge")
        .arg("+exec")
        .arg("server.cfg")
        .arg("+set")
        .arg("sv_master1")
        .arg("")
        .arg("+set")
        .arg("onesync")
        .arg(&onesync_val)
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
        &format!(
            "[DFive Admin] ▶ Khởi chạy FXServer độc lập tại {} (port {}, onesync {})",
            work_dir.display(),
            effective_port,
            onesync_val
        ),
    );
    Ok(format!(
        "Đã khởi động FXServer từ {} (port {}, onesync: {}).",
        work_dir.display(),
        effective_port,
        onesync_val
    ))
}

pub async fn execute_resource_action_internal(
    state: &FxServerState,
    action: &str,
    resource: &str,
) -> Result<String, String> {
    let act = action.trim().to_lowercase();
    let res = resource.trim();

    if act == "refresh" {
        let reply = state.send_command_async("refresh").await?;
        state.push_log("[DFive Admin] ♻ Đã làm mới danh sách script (refresh).".to_string());
        return Ok(reply);
    }

    if res.is_empty() {
        return Err("Thiếu tên resource.".to_string());
    }

    let (cmd, label) = match act.as_str() {
        "start" | "ensure" => (
            format!("ensure {res}"),
            format!("[DFive Admin] ▶ Đã Start script: {res}"),
        ),
        "stop" => (
            format!("stop {res}"),
            format!("[DFive Admin] ⏹ Đã Stop script: {res}"),
        ),
        "restart" => (
            format!("restart {res}"),
            format!("[DFive Admin] 🔄 Đã Restart script: {res}"),
        ),
        _ => return Err(format!("Hành động không hợp lệ: {act}")),
    };

    let reply = state.send_command_async(&cmd).await?;
    state.push_log(label);
    Ok(reply)
}

#[tauri::command]
pub fn start_fxserver(
    app: AppHandle,
    state: tauri::State<'_, FxServerState>,
    server_dir: String,
    base_dir: Option<String>,
    onesync: Option<String>,
    port: Option<u16>,
) -> Result<String, String> {
    let effective_base = base_dir
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| server_dir.clone());
    let onesync_str = onesync.unwrap_or_else(|| "on".to_string());
    spawn_fxserver_internal(
        Some(app),
        &state,
        &server_dir,
        &effective_base,
        &onesync_str,
        port.unwrap_or(30120),
    )
}

#[tauri::command]
pub fn stop_fxserver(
    state: tauri::State<'_, FxServerState>,
) -> Result<String, String> {
    Ok(state.stop_process())
}

#[tauri::command]
pub async fn send_fxserver_command(
    state: tauri::State<'_, FxServerState>,
    command: String,
) -> Result<String, String> {
    state.send_command_async(&command).await
}

#[tauri::command]
pub async fn resource_action(
    state: tauri::State<'_, FxServerState>,
    action: String,
    resource: String,
) -> Result<String, String> {
    execute_resource_action_internal(&state, &action, &resource).await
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

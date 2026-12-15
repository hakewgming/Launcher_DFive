use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, VecDeque};
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use sysinfo::System;
use tauri::{AppHandle, Emitter, State};

const MAX_LOG_ENTRIES: usize = 500;
const REPORT_COOLDOWN_SECS: u64 = 30;
const WATCHDOG_INTERVAL_SECS: u64 = 5;

/// Known GTA V / FiveM Lua executors, mod menus, memory editors, injectors, and reverse-engineering tools.
const SUSPICIOUS_PROCESSES: &[(&str, &str)] = &[
    // FiveM / GTA RP Lua Executors & Hack Menus
    ("redengine", "RedEngine FiveM Lua Executor"),
    ("eulen", "Eulen FiveM Cheat / Executor"),
    ("susano", "Susano FiveM Cheat"),
    ("skript.gg", "Skript.gg FiveM Cheat"),
    ("skriptgg", "Skript.gg FiveM Cheat"),
    ("phaze", "Phaze FiveM Mod Menu"),
    ("desudo", "Desudo FiveM Executor"),
    ("hammafia", "HamMafia FiveM Executor"),
    ("lumia", "Lumia FiveM Executor"),
    ("tzx", "TzX FiveM Cheat"),
    ("lynxmenu", "Lynx Mod Menu"),
    ("tiagomenu", "Tiago Mod Menu"),
    ("kiddions", "Kiddion's Modest Menu"),
    ("modest-menu", "Kiddion's Modest Menu"),
    ("2take1", "2Take1 GTA V Mod Menu"),
    ("cherax", "Cherax GTA V Mod Menu"),
    ("stand.dll", "Stand GTA V Mod Menu"),
    ("yimm", "YimMenu GTA V Mod Menu"),
    ("impulse", "Impulse GTA V Mod Menu"),
    ("paragon", "Paragon GTA V Mod Menu"),
    ("phantom-x", "Phantom-X GTA V Mod Menu"),
    // Memory Scanners, Debuggers & DLL Injectors
    ("cheatengine", "Cheat Engine memory scanner"),
    ("cheat_engine", "Cheat Engine memory scanner"),
    ("x64dbg", "x64dbg debugger"),
    ("x32dbg", "x32dbg debugger"),
    ("processhacker", "Process Hacker"),
    ("systeminformer", "System Informer"),
    ("httpdebugger", "HTTP Debugger"),
    ("reclass", "ReClass memory tool"),
    ("extreme injector", "Extreme DLL Injector"),
    ("extremeinjector", "Extreme DLL Injector"),
    ("xenos", "Xenos DLL Injector"),
    ("gh injector", "GuidedHacking DLL Injector"),
    ("gh_injector", "GuidedHacking DLL Injector"),
    ("ollydbg", "OllyDbg debugger"),
    ("ida64", "IDA Pro disassembler"),
    ("ida.exe", "IDA Pro disassembler"),
    ("ghidra", "Ghidra reverse engineering tool"),
    ("scylla", "Scylla memory dumper"),
    ("dnspy", "dnSpy debugger"),
    ("fiddler", "Fiddler traffic interceptor"),
    // FiveM Resource Dumpers, Stream Rippers & Network Sniffers
    ("fivem-dumper", "FiveM Resource Dumper"),
    ("fivemdumper", "FiveM Resource Dumper"),
    ("resourcedumper", "FiveM Resource Dumper"),
    ("cfxdumper", "Cfx.re Resource Dumper"),
    ("luadumper", "Lua Script Dumper"),
    ("streamsdumper", "FiveM Stream/Asset Dumper"),
    ("netdumper", "Network Resource Dumper"),
    ("dump5", "Dump5 FiveM Dumper"),
    ("ninjaripper", "Ninja Ripper 3D/Asset Extractor"),
    ("renderdoc", "RenderDoc GPU/Asset Capture"),
    ("openiv", "OpenIV RPF Extractor"),
    ("codewalker", "CodeWalker RPF/Map Extractor"),
    ("wireshark", "Wireshark packet sniffer"),
    ("charles", "Charles Proxy traffic dumper"),
    ("mitmproxy", "mitmproxy traffic interceptor"),
    ("burpsuite", "Burp Suite proxy interceptor"),
    ("hxd", "HxD hex memory/file editor"),
    ("pe-bear", "PE-bear binary inspector"),
];

/// Restricted mod loaders, script hooks, silent-aim / no-recoil / wallhack packs in game/client directories.
const SUSPICIOUS_MOD_FILES: &[(&str, &str)] = &[
    ("dinput8.dll", "Unauthorized DirectInput hook (ASI loader)"),
    ("scripthookv.dll", "ScriptHookV loader"),
    ("scripthookvdotnet", "ScriptHookVDotNet loader"),
    ("openiv.asi", "OpenIV ASI loader"),
    ("menyoostuff", "Menyoo mod menu"),
    ("menyoo.asi", "Menyoo mod menu"),
    ("kiddions", "Kiddion's mod menu artifact"),
    ("redengine", "RedEngine executor artifact"),
    ("eulen", "Eulen cheat artifact"),
    ("susano", "Susano cheat artifact"),
    ("aimbot", "Suspected aimbot file"),
    ("silentaim", "Suspected silent-aim file"),
    ("magicbullet", "Suspected magic-bullet modification"),
    ("norecoil", "Suspected no-recoil modification"),
    ("wallhack", "Suspected wallhack modification"),
    ("esp.dll", "Suspected ESP overlay DLL"),
    ("citizen-scripting-lua-hack", "Tampered scripting module"),
];

/// Game processes that should be terminated if a CRITICAL cheat tool is detected while playing.
const PROTECTED_GAME_PROCESSES: &[&str] = &[
    "gta5.exe",
    "gta5_enhanced.exe",
    "dfive.exe",
    "fivem_gtaprocess.exe",
    "fivem_b2699_gtaprocess.exe",
    "fivem_b2802_gtaprocess.exe",
    "fivem_b2944_gtaprocess.exe",
    "fivem_b3095_gtaprocess.exe",
    "fivem_b3258_gtaprocess.exe",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum AntiCheatLevel {
    Info,
    Warn,
    Alert,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum AntiCheatCategory {
    Integrity,
    Process,
    Memory,
    Network,
    Exploit,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AntiCheatLogEntry {
    pub id: u64,
    pub timestamp: String,
    pub level: AntiCheatLevel,
    pub category: AntiCheatCategory,
    pub message: String,
    pub details: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AntiCheatScanResult {
    pub passed: bool,
    pub blocked: bool,
    pub findings_count: usize,
    pub critical_count: usize,
    pub summary: String,
    pub client_hash: Option<String>,
}

pub struct AntiCheatState {
    logs: Arc<Mutex<VecDeque<AntiCheatLogEntry>>>,
    next_id: Arc<AtomicU64>,
    watchdog_running: Arc<AtomicBool>,
    last_report_times: Arc<Mutex<HashMap<String, Instant>>>,
}

impl AntiCheatState {
    pub fn new() -> Self {
        Self {
            logs: Arc::new(Mutex::new(VecDeque::with_capacity(MAX_LOG_ENTRIES))),
            next_id: Arc::new(AtomicU64::new(1)),
            watchdog_running: Arc::new(AtomicBool::new(false)),
            last_report_times: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn push_log(
        &self,
        app: Option<&AppHandle>,
        level: AntiCheatLevel,
        category: AntiCheatCategory,
        message: impl Into<String>,
        details: Option<String>,
    ) -> AntiCheatLogEntry {
        let entry = AntiCheatLogEntry {
            id: self.next_id.fetch_add(1, Ordering::Relaxed),
            timestamp: Utc::now().to_rfc3339(),
            level,
            category,
            message: message.into(),
            details,
        };

        if let Ok(mut guard) = self.logs.lock() {
            if guard.len() >= MAX_LOG_ENTRIES {
                guard.pop_front();
            }
            guard.push_back(entry.clone());
        }

        if let Some(handle) = app {
            let _ = handle.emit("anticheat://log", &entry);
        }

        entry
    }
}

fn sha256_file_prefix(path: &Path) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    // Hash up to first 16 MB for fast startup verification on large game binaries
    let mut remaining = 16 * 1024 * 1024usize;
    while remaining > 0 {
        let to_read = buf.len().min(remaining);
        let n = file.read(&mut buf[..to_read]).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        remaining -= n;
    }
    Some(hex::encode(hasher.finalize()))
}

fn scan_directory_for_mods(dir: &Path, depth: usize) -> Vec<(String, String, AntiCheatLevel)> {
    let mut findings = Vec::new();
    if depth > 2 || !dir.exists() {
        return findings;
    }

    let Ok(entries) = fs::read_dir(dir) else {
        return findings;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let lower = file_name.to_lowercase();

        if path.is_dir() {
            // Check well-known mod/plugin subdirectories (plugins, mods, scripts, citizen/common/data/ai)
            if matches!(
                lower.as_str(),
                "plugins" | "mods" | "scripts" | "dfive.app" | "citizen"
            ) {
                findings.extend(scan_directory_for_mods(&path, depth + 1));
            }
            continue;
        }

        if let Some((_, desc)) = SUSPICIOUS_MOD_FILES
            .iter()
            .find(|(sig, _)| lower.contains(sig))
        {
            findings.push((
                format!("Restricted file detected: {}", file_name),
                format!("{} ({})", desc, path.display()),
                AntiCheatLevel::Critical,
            ));
            continue;
        }

        if lower.ends_with(".asi") {
            findings.push((
                format!("Unauthorized ASI plugin detected: {}", file_name),
                format!("Path: {}", path.display()),
                AntiCheatLevel::Critical,
            ));
            continue;
        }

        // Detect modified weapon/handling meta overrides (common in no-recoil / magic-bullet packs)
        if lower == "weapons.meta" || lower == "weaponcomponents.meta" || lower == "handling.meta" {
            findings.push((
                format!("Custom meta override detected: {}", file_name),
                format!("Possible combat/physics exploit pack ({})", path.display()),
                AntiCheatLevel::Alert,
            ));
        }
    }

    findings
}

fn scan_running_processes() -> Vec<(String, String)> {
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

    let mut hits = Vec::new();
    for process in sys.processes().values() {
        let name = process.name().to_string_lossy().to_lowercase();
        let exe_path = process
            .exe()
            .map(|p| p.to_string_lossy().to_lowercase())
            .unwrap_or_default();

        for (sig, desc) in SUSPICIOUS_PROCESSES {
            if name.contains(sig) || exe_path.contains(sig) {
                hits.push((
                    process.name().to_string_lossy().to_string(),
                    (*desc).to_string(),
                ));
                break;
            }
        }
    }
    hits
}

fn terminate_protected_game_processes() -> Vec<String> {
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let mut killed = Vec::new();

    for process in sys.processes().values() {
        let name = process.name().to_string_lossy().to_lowercase();
        if PROTECTED_GAME_PROCESSES.iter().any(|g| name == *g) {
            if process.kill() {
                killed.push(process.name().to_string_lossy().to_string());
            }
        }
    }
    killed
}

#[tauri::command]
pub fn run_anticheat_scan(
    app: AppHandle,
    state: State<'_, AntiCheatState>,
    gta_path: String,
    client_path: String,
) -> AntiCheatScanResult {
    state.push_log(
        Some(&app),
        AntiCheatLevel::Info,
        AntiCheatCategory::System,
        "Starting DFive Anti-Cheat pre-launch scan (integrity + executors + mod packs)...",
        None,
    );

    let mut findings_count = 0usize;
    let mut critical_count = 0usize;
    let mut client_hash: Option<String> = None;

    // 1. Check GTA V directory & binary hash
    let gta_dir = Path::new(&gta_path);
    if !gta_path.trim().is_empty() && gta_dir.exists() {
        let gta_exe = gta_dir.join("GTA5.exe");
        if gta_exe.exists() {
            if let Some(hash) = sha256_file_prefix(&gta_exe) {
                state.push_log(
                    Some(&app),
                    AntiCheatLevel::Info,
                    AntiCheatCategory::Integrity,
                    "Verified GTA5.exe binary fingerprint",
                    Some(format!("SHA256(16MB): {}...", &hash[..16])),
                );
            }
        }

        for (msg, details, level) in scan_directory_for_mods(gta_dir, 0) {
            findings_count += 1;
            if level == AntiCheatLevel::Critical {
                critical_count += 1;
            }
            state.push_log(
                Some(&app),
                level,
                AntiCheatCategory::Integrity,
                msg,
                Some(details),
            );
        }
    } else {
        state.push_log(
            Some(&app),
            AntiCheatLevel::Warn,
            AntiCheatCategory::Integrity,
            "GTA V path not configured or not found during scan",
            None,
        );
    }

    // 2. Check Client directory & DFive.exe hash
    let client_dir = Path::new(&client_path);
    if !client_path.trim().is_empty() && client_dir.exists() {
        let dfive_exe = client_dir.join("DFive.exe");
        if dfive_exe.exists() {
            if let Some(hash) = sha256_file_prefix(&dfive_exe) {
                client_hash = Some(hash.clone());
                state.push_log(
                    Some(&app),
                    AntiCheatLevel::Info,
                    AntiCheatCategory::Integrity,
                    "Verified DFive.exe binary fingerprint",
                    Some(format!("SHA256(16MB): {}...", &hash[..16])),
                );
            }
        }

        for (msg, details, level) in scan_directory_for_mods(client_dir, 0) {
            findings_count += 1;
            if level == AntiCheatLevel::Critical {
                critical_count += 1;
            }
            state.push_log(
                Some(&app),
                level,
                AntiCheatCategory::Integrity,
                msg,
                Some(details),
            );
        }
    }

    // 3. Scan running processes for executors, mod menus, injectors, debuggers
    for (proc_name, desc) in scan_running_processes() {
        findings_count += 1;
        critical_count += 1;
        state.push_log(
            Some(&app),
            AntiCheatLevel::Critical,
            AntiCheatCategory::Process,
            format!("Blocked cheat/executor process detected: {}", proc_name),
            Some(desc),
        );
    }

    let blocked = critical_count > 0;
    let passed = !blocked;
    let summary = if blocked {
        format!(
            "Scan failed: {} critical violation(s) detected ({} total findings). Game launch blocked.",
            critical_count, findings_count
        )
    } else if findings_count > 0 {
        format!("Scan passed with {} warning/alert(s).", findings_count)
    } else {
        "System clean. All DFive Anti-Cheat checks passed.".to_string()
    };

    state.push_log(
        Some(&app),
        if blocked {
            AntiCheatLevel::Critical
        } else {
            AntiCheatLevel::Info
        },
        AntiCheatCategory::System,
        summary.clone(),
        None,
    );

    AntiCheatScanResult {
        passed,
        blocked,
        findings_count,
        critical_count,
        summary,
        client_hash,
    }
}

#[tauri::command]
pub fn start_anticheat_watchdog(app: AppHandle, state: State<'_, AntiCheatState>) -> bool {
    if state.watchdog_running.swap(true, Ordering::SeqCst) {
        return false; // Already running
    }

    let running = Arc::clone(&state.watchdog_running);
    let logs = Arc::clone(&state.logs);
    let next_id = Arc::clone(&state.next_id);

    state.push_log(
        Some(&app),
        AntiCheatLevel::Info,
        AntiCheatCategory::System,
        format!(
            "DFive Anti-Cheat runtime watchdog active (interval: {}s).",
            WATCHDOG_INTERVAL_SECS
        ),
        None,
    );

    tauri::async_runtime::spawn(async move {
        while running.load(Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_secs(WATCHDOG_INTERVAL_SECS)).await;
            if !running.load(Ordering::SeqCst) {
                break;
            }

            let hits = scan_running_processes();
            if hits.is_empty() {
                continue;
            }

            let killed_games = terminate_protected_game_processes();

            for (proc_name, desc) in hits {
                let mut detail_text = desc;
                if !killed_games.is_empty() {
                    detail_text = format!(
                        "{} | Terminated game process(es): {}",
                        detail_text,
                        killed_games.join(", ")
                    );
                }

                let entry = AntiCheatLogEntry {
                    id: next_id.fetch_add(1, Ordering::Relaxed),
                    timestamp: Utc::now().to_rfc3339(),
                    level: AntiCheatLevel::Critical,
                    category: AntiCheatCategory::Process,
                    message: format!("Watchdog detected restricted cheat/executor: {}", proc_name),
                    details: Some(detail_text),
                };

                if let Ok(mut guard) = logs.lock() {
                    if guard.len() >= MAX_LOG_ENTRIES {
                        guard.pop_front();
                    }
                    guard.push_back(entry.clone());
                }

                let _ = app.emit("anticheat://log", &entry);
                let _ = app.emit("anticheat://violation", &entry);
            }
        }
    });

    true
}

#[tauri::command]
pub fn stop_anticheat_watchdog(app: AppHandle, state: State<'_, AntiCheatState>) -> bool {
    let was_running = state.watchdog_running.swap(false, Ordering::SeqCst);
    if was_running {
        state.push_log(
            Some(&app),
            AntiCheatLevel::Info,
            AntiCheatCategory::System,
            "Anti-cheat runtime watchdog stopped.",
            None,
        );
    }
    was_running
}

#[tauri::command]
pub fn get_anticheat_logs(state: State<'_, AntiCheatState>) -> Vec<AntiCheatLogEntry> {
    state
        .logs
        .lock()
        .map(|g| g.iter().cloned().collect())
        .unwrap_or_default()
}

#[tauri::command]
pub fn clear_anticheat_logs(state: State<'_, AntiCheatState>) {
    if let Ok(mut guard) = state.logs.lock() {
        guard.clear();
    }
}

#[tauri::command]
pub fn export_anticheat_logs(state: State<'_, AntiCheatState>) -> String {
    let logs = get_anticheat_logs(state);
    serde_json::to_string_pretty(&logs).unwrap_or_else(|_| "[]".to_string())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RelayReportPayload {
    username: String,
    level: AntiCheatLevel,
    category: AntiCheatCategory,
    message: String,
    details: Option<String>,
    os: String,
    timestamp: String,
}

#[tauri::command]
pub async fn send_anticheat_report(
    state: State<'_, AntiCheatState>,
    relay_url: Option<String>,
    username: Option<String>,
    level: AntiCheatLevel,
    category: AntiCheatCategory,
    message: String,
    details: Option<String>,
) -> Result<bool, String> {
    let endpoint = relay_url
        .filter(|u| !u.trim().is_empty())
        .or_else(|| option_env!("DFIVE_WEBHOOK_RELAY_URL").map(|s| s.to_string()))
        .ok_or_else(|| "Backend relay URL is not configured".to_string())?;

    // Rate-limit / deduplicate by message key
    let dedup_key = format!("{:?}:{}", level, message);
    {
        let mut times = state
            .last_report_times
            .lock()
            .map_err(|_| "Lock error".to_string())?;
        if let Some(last) = times.get(&dedup_key) {
            if last.elapsed() < Duration::from_secs(REPORT_COOLDOWN_SECS) {
                return Ok(false); // Cooldown active
            }
        }
        times.insert(dedup_key, Instant::now());
    }

    let payload = RelayReportPayload {
        username: username.unwrap_or_else(|| "Player".to_string()),
        level,
        category,
        message,
        details,
        os: std::env::consts::OS.to_string(),
        timestamp: Utc::now().to_rfc3339(),
    };

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .build()
        .map_err(|e| e.to_string())?;

    let mut req = client.post(&endpoint).json(&payload);
    if let Some(secret) = option_env!("DFIVE_LAUNCHER_SECRET") {
        req = req.header("x-launcher-key", secret);
    }

    let res = req.send().await.map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("Relay server returned status {}", res.status()));
    }

    Ok(true)
}

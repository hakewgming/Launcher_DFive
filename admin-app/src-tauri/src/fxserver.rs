use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter};
use zip::ZipArchive;

pub struct FxServerState {
    pub child: Arc<Mutex<Option<Child>>>,
}

impl FxServerState {
    pub fn new() -> Self {
        Self {
            child: Arc::new(Mutex::new(None)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FxServerStatusInfo {
    pub server_dir: String,
    pub runtime_installed: bool,
    pub config_exists: bool,
    pub running: bool,
    pub installed_resources: Vec<String>,
    pub detected_framework: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FxInstallProgress {
    pub stage: String,
    pub progress: f64,
    pub message: String,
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

fn emit_fx_log(app: &AppHandle, line: &str) {
    let _ = app.emit("fxserver-log", line.to_string());
}

fn detect_framework(resources_dir: &Path) -> Option<String> {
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

fn list_top_resources(resources_dir: &Path) -> Vec<String> {
    let mut items = Vec::new();
    if let Ok(entries) = fs::read_dir(resources_dir) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with('[') {
                    if let Ok(sub_entries) = fs::read_dir(entry.path()) {
                        for sub in sub_entries.flatten() {
                            if sub.path().is_dir() {
                                items.push(format!(
                                    "{}/{}",
                                    name,
                                    sub.file_name().to_string_lossy()
                                ));
                            }
                        }
                    }
                } else {
                    items.push(name);
                }
            }
        }
    }
    items.sort();
    items
}

#[tauri::command]
pub fn get_fxserver_status(
    state: tauri::State<'_, FxServerState>,
    server_dir: String,
) -> FxServerStatusInfo {
    let root = PathBuf::from(&server_dir);
    let bin_exe = root.join("bin").join("FXServer.exe");
    let cfg_path = root.join("server.cfg");
    let res_dir = root.join("resources");

    let mut running = false;
    if let Ok(mut guard) = state.child.lock() {
        if let Some(ref mut child) = *guard {
            match child.try_wait() {
                Ok(None) => running = true,
                _ => {
                    *guard = None;
                }
            }
        }
    }

    FxServerStatusInfo {
        server_dir,
        runtime_installed: bin_exe.exists(),
        config_exists: cfg_path.exists(),
        running,
        installed_resources: list_top_resources(&res_dir),
        detected_framework: detect_framework(&res_dir),
    }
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
        .header("User-Agent", "DFive-Launcher/1.0")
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
            comps.next(); // drop GitHub top-level folder like "qb-core-main/"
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

#[tauri::command]
pub async fn install_fxserver_runtime(
    app: AppHandle,
    server_dir: String,
) -> Result<String, String> {
    emit_fx_progress(
        &app,
        "checking",
        5.0,
        "Đang tìm phiên bản FXServer Windows mới nhất...",
    );

    let client = reqwest::Client::builder()
        .user_agent("DFive-Launcher/1.0")
        .build()
        .map_err(|e| e.to_string())?;

    let index_url = "https://runtime.fivem.net/artifacts/fivem/build_server_windows/master/";
    let html = client
        .get(index_url)
        .send()
        .await
        .map_err(|e| format!("Không thể kết nối máy chủ FXServer artifacts: {e}"))?
        .text()
        .await
        .map_err(|e| e.to_string())?;

    // Find first recommended or latest artifact href like "./12345-abcdef/server.zip" or "./12345-abcdef/server.7z"
    let zip_rel = html
        .split("href=\"")
        .skip(1)
        .filter_map(|part| part.split('"').next())
        .find(|href| href.ends_with("server.zip"))
        .ok_or_else(|| {
            "Không tìm thấy gói server.zip trong danh sách artifact Windows. Bạn có thể tải thủ công và giải nén vào thư mục bin/.".to_string()
        })?;

    let clean_rel = zip_rel.trim_start_matches("./");
    let download_url = format!("{index_url}{clean_rel}");

    let root = PathBuf::from(&server_dir);
    let bin_dir = root.join("bin");
    let tmp_zip = root.join(".tmp_fxserver.zip");

    download_bytes_to_file(&client, &download_url, &tmp_zip, &app, "FXServer Runtime", 15.0, 65.0)
        .await?;

    emit_fx_progress(&app, "extracting", 85.0, "Đang giải nén FXServer.exe...");
    extract_zip_file(&tmp_zip, &bin_dir, false)?;
    let _ = fs::remove_file(&tmp_zip);

    emit_fx_progress(&app, "done", 100.0, "Đã cài đặt FXServer Windows thành công!");
    Ok(format!("Đã cài đặt FXServer vào {}", bin_dir.display()))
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
        _ => "# Thêm các resource tùy chỉnh của bạn bên dưới\n# ensure my_custom_resource",
    };

    format!(
        r#"# =====================================================
# DFive Server Configuration — Dual Fate Roleplay
# Generated automatically by DFive Launcher
# =====================================================

endpoint_add_tcp "0.0.0.0:30120"
endpoint_add_udp "0.0.0.0:30120"

sv_hostname "{server_name}"
sets sv_projectName "{server_name}"
sets sv_projectDesc "Dedicated Dual Fate Roleplay Server powered by DFive Launcher"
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

# Installed Framework ({framework})
{framework_ensures}
"#
    )
}

#[tauri::command]
pub async fn install_framework(
    app: AppHandle,
    server_dir: String,
    framework: String, // "qbcore" | "qbx" | "esx" | "custom"
    custom_repo_url: Option<String>,
    server_name: String,
    max_players: u32,
    license_key: String,
    mysql_connection_string: String,
) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .user_agent("DFive-Launcher/1.0")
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
            // Fallback to master branch if main branch fails for custom repos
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

    // Write or update server.cfg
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

#[tauri::command]
pub fn start_fxserver(
    app: AppHandle,
    state: tauri::State<'_, FxServerState>,
    server_dir: String,
) -> Result<String, String> {
    let root = PathBuf::from(&server_dir);
    let exe = root.join("bin").join("FXServer.exe");
    let cfg = root.join("server.cfg");

    if !exe.exists() {
        return Err("Chưa cài đặt FXServer.exe. Hãy bấm 'Cài FXServer' trước.".to_string());
    }
    if !cfg.exists() {
        return Err("Chưa có file server.cfg. Hãy cài một Framework (QBCore / QBX / ESX) trước.".to_string());
    }

    let mut guard = state.child.lock().map_err(|e| e.to_string())?;
    if let Some(ref mut existing) = *guard {
        if existing.try_wait().ok().flatten().is_none() {
            return Err("FXServer đang chạy rồi.".to_string());
        }
    }

    let mut child = Command::new(&exe)
        .current_dir(&root)
        .arg("+exec")
        .arg("server.cfg")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Không thể khởi động FXServer.exe: {e}"))?;

    if let Some(stdout) = child.stdout.take() {
        let app_clone = app.clone();
        std::thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines().map_while(Result::ok) {
                emit_fx_log(&app_clone, &line);
            }
        });
    }

    if let Some(stderr) = child.stderr.take() {
        let app_clone = app.clone();
        std::thread::spawn(move || {
            let reader = BufReader::new(stderr);
            for line in reader.lines().map_while(Result::ok) {
                emit_fx_log(&app_clone, &format!("[ERR] {line}"));
            }
        });
    }

    *guard = Some(child);
    emit_fx_log(&app, "[DFive] Đã khởi động FXServer Local (Dual Fate Roleplay)...");
    Ok("Đã khởi động FXServer Local thành công.".to_string())
}

#[tauri::command]
pub fn stop_fxserver(
    app: AppHandle,
    state: tauri::State<'_, FxServerState>,
) -> Result<String, String> {
    let mut guard = state.child.lock().map_err(|e| e.to_string())?;
    if let Some(mut child) = guard.take() {
        let _ = child.kill();
        let _ = child.wait();
        emit_fx_log(&app, "[DFive] Đã dừng FXServer Local.");
        Ok("Đã dừng FXServer Local.".to_string())
    } else {
        Ok("FXServer hiện không chạy.".to_string())
    }
}

#[tauri::command]
pub fn send_fxserver_command(
    state: tauri::State<'_, FxServerState>,
    command: String,
) -> Result<(), String> {
    let mut guard = state.child.lock().map_err(|e| e.to_string())?;
    if let Some(ref mut child) = *guard {
        if let Some(ref mut stdin) = child.stdin {
            writeln!(stdin, "{}", command.trim()).map_err(|e| e.to_string())?;
            stdin.flush().map_err(|e| e.to_string())?;
            return Ok(());
        }
    }
    Err("FXServer chưa chạy.".to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TxAdminReadyPayload {
    pub url: String,
    pub pin: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerFileEntry {
    pub name: String,
    pub rel_path: String,
    pub is_dir: bool,
    pub size: u64,
}

fn extract_pin_from_line(line: &str) -> Option<String> {
    // txAdmin prints lines containing PIN like "PIN: 1234" or "│ 1234 │"
    let upper = line.to_uppercase();
    if upper.contains("PIN") {
        let digits: String = line.chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.len() == 4 {
            return Some(digits);
        }
    }
    None
}

#[tauri::command]
pub async fn import_fxserver_zip(
    app: AppHandle,
    zip_path: String,
    server_dir: String,
) -> Result<String, String> {
    let src = PathBuf::from(&zip_path);
    if !src.exists() {
        return Err("Không tìm thấy file server.zip đã chọn.".to_string());
    }

    emit_fx_progress(&app, "extracting", 20.0, "Đang giải nén server.zip vào thư mục bin/...");
    let bin_dir = PathBuf::from(&server_dir).join("bin");
    fs::create_dir_all(&bin_dir).map_err(|e| e.to_string())?;

    // Inspect whether FXServer.exe is at root or nested 1 level deep
    let file = File::open(&src).map_err(|e| format!("Không thể mở file zip: {e}"))?;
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

    extract_zip_file(&src, &bin_dir, strip_top)?;
    emit_fx_progress(&app, "done", 100.0, "Đã cài FXServer.exe từ server.zip!");

    if bin_dir.join("FXServer.exe").exists() {
        Ok(format!("Đã giải nén FXServer.exe thành công vào {}", bin_dir.display()))
    } else {
        Ok(format!(
            "Đã giải nén vào {}. Hãy kiểm tra lại xem FXServer.exe đã nằm trong bin/ chưa.",
            bin_dir.display()
        ))
    }
}

/// Starts FXServer in native txAdmin Web Dashboard mode (http://localhost:40120)
/// allowing recipe/framework setup (QBCore, Qbox, ESX) or existing server import via browser.
#[tauri::command]
pub fn start_fxserver_txadmin(
    app: AppHandle,
    state: tauri::State<'_, FxServerState>,
    server_dir: String,
    tx_port: Option<u16>,
) -> Result<String, String> {
    let port = tx_port.unwrap_or(40120);
    let root = PathBuf::from(&server_dir);
    let exe = root.join("bin").join("FXServer.exe");

    if !exe.exists() {
        return Err(
            "Chưa có FXServer.exe trong bin/. Hãy chọn 'Nhập server.zip có sẵn' hoặc 'Cài FXServer Windows' trước."
                .to_string(),
        );
    }

    let tx_data = root.join("txData");
    fs::create_dir_all(&tx_data).map_err(|e| e.to_string())?;

    let mut guard = state.child.lock().map_err(|e| e.to_string())?;
    if let Some(ref mut existing) = *guard {
        if existing.try_wait().ok().flatten().is_none() {
            return Err("FXServer đang chạy rồi.".to_string());
        }
    }

    let mut child = Command::new(&exe)
        .current_dir(&root)
        .arg("+set")
        .arg("txAdminPort")
        .arg(port.to_string())
        .arg("+set")
        .arg("txDataPath")
        .arg(tx_data.to_string_lossy().to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Không thể khởi chạy FXServer txAdmin: {e}"))?;

    let url = format!("http://localhost:{port}");

    if let Some(stdout) = child.stdout.take() {
        let app_clone = app.clone();
        let url_clone = url.clone();
        std::thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines().map_while(Result::ok) {
                if let Some(pin) = extract_pin_from_line(&line) {
                    let _ = app_clone.emit(
                        "txadmin-ready",
                        TxAdminReadyPayload {
                            url: url_clone.clone(),
                            pin: Some(pin),
                        },
                    );
                }
                emit_fx_log(&app_clone, &line);
            }
        });
    }

    if let Some(stderr) = child.stderr.take() {
        let app_clone = app.clone();
        std::thread::spawn(move || {
            let reader = BufReader::new(stderr);
            for line in reader.lines().map_while(Result::ok) {
                emit_fx_log(&app_clone, &format!("[ERR] {line}"));
            }
        });
    }

    *guard = Some(child);
    let _ = app.emit(
        "txadmin-ready",
        TxAdminReadyPayload {
            url: url.clone(),
            pin: None,
        },
    );
    emit_fx_log(
        &app,
        &format!("[DFive] Đã khởi động FXServer Web Dashboard (txAdmin) tại {url}"),
    );

    Ok(format!("FXServer Web Dashboard đang chạy tại {url}"))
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

    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    Ok(entries)
}

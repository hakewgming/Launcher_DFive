use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherSettings {
    #[serde(default)]
    pub gta_path: String,
    #[serde(default = "default_client_dir")]
    pub client_path: String,
    #[serde(default = "default_fxserver_dir")]
    pub fx_server_path: String,
    #[serde(default = "default_server_host")]
    pub server_host: String,
    #[serde(default = "default_server_port")]
    pub server_port: u16,
    #[serde(default)]
    pub auth_api_url: String,
    #[serde(default = "default_launch_args")]
    pub launch_args: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_true")]
    pub discord_rpc_enabled: bool,
    #[serde(default = "default_updater_mode")]
    pub updater_mode: String, // "github" | "cdn"
    #[serde(default = "default_updater_url")]
    pub updater_url: String,
    #[serde(default = "default_true")]
    pub auto_update_on_play: bool,
    #[serde(default)]
    pub server_license_key: String,
    #[serde(default = "default_mysql_string")]
    pub mysql_connection_string: String,
}

fn default_server_host() -> String {
    String::from("127.0.0.1")
}
fn default_server_port() -> u16 {
    30120
}
fn default_launch_args() -> String {
    String::from("-windowed")
}
fn default_language() -> String {
    String::from("vi")
}
fn default_true() -> bool {
    true
}
fn default_updater_mode() -> String {
    String::from("github")
}
fn default_updater_url() -> String {
    String::from("https://api.github.com/repos/hakewgming/Launcher_DFive/releases/latest")
}
fn default_mysql_string() -> String {
    String::from("mysql://root@localhost/dfive?charset=utf8mb4")
}

pub fn default_client_dir() -> String {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("DFive")
        .to_string_lossy()
        .to_string()
}

pub fn default_fxserver_dir() -> String {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("DFive")
        .join("DFive.server")
        .to_string_lossy()
        .to_string()
}

impl Default for LauncherSettings {
    fn default() -> Self {
        Self {
            gta_path: String::new(),
            client_path: default_client_dir(),
            fx_server_path: default_fxserver_dir(),
            server_host: default_server_host(),
            server_port: default_server_port(),
            auth_api_url: String::new(),
            launch_args: default_launch_args(),
            language: default_language(),
            discord_rpc_enabled: true,
            updater_mode: default_updater_mode(),
            updater_url: default_updater_url(),
            auto_update_on_play: true,
            server_license_key: String::new(),
            mysql_connection_string: default_mysql_string(),
        }
    }
}

pub fn settings_file_path() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("DFiveLauncher").join("settings.json")
}

#[tauri::command]
pub fn bootstrap_workspace() -> Result<String, String> {
    let root = PathBuf::from(default_client_dir());
    let dirs_to_create = [
        root.join("DFive.app").join("data"),
        root.join("DFive.server").join("bin"),
        root.join("DFive.server").join("resources"),
    ];
    for dir in dirs_to_create {
        fs::create_dir_all(&dir)
            .map_err(|e| format!("Không thể khởi tạo thư mục {}: {e}", dir.display()))?;
    }
    Ok(root.to_string_lossy().to_string())
}

#[tauri::command]
pub fn load_settings() -> Result<LauncherSettings, String> {
    let path = settings_file_path();
    if !path.exists() {
        return Ok(LauncherSettings::default());
    }
    let raw = fs::read_to_string(&path).map_err(|e| format!("Failed to read settings: {e}"))?;
    let parsed: LauncherSettings =
        serde_json::from_str(&raw).unwrap_or_else(|_| LauncherSettings::default());
    Ok(parsed)
}

#[tauri::command]
pub fn save_settings(settings: LauncherSettings) -> Result<(), String> {
    let path = settings_file_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create config dir: {e}"))?;
    }
    let serialized = serde_json::to_string_pretty(&settings)
        .map_err(|e| format!("Failed to serialize settings: {e}"))?;
    fs::write(&path, serialized).map_err(|e| format!("Failed to write settings: {e}"))?;
    Ok(())
}

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Private Admin & Security configuration stored strictly inside DFiveFXServerAdmin
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminConfig {
    #[serde(default = "default_fxserver_dir")]
    pub fx_server_path: String,
    #[serde(default = "default_server_host")]
    pub server_host: String,
    #[serde(default = "default_server_port")]
    pub server_port: u16,
    #[serde(default)]
    pub auth_api_url: String,
    #[serde(default = "default_updater_mode")]
    pub updater_mode: String,
    #[serde(default)]
    pub updater_url: String,
    #[serde(default)]
    pub git_source_repo: String,
    #[serde(default)]
    pub server_license_key: String,
    #[serde(default = "default_mysql_string")]
    pub mysql_connection_string: String,
    #[serde(default = "default_language")]
    pub language: String,
}

fn default_fxserver_dir() -> String {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("DFive")
        .join("DFive.server")
        .to_string_lossy()
        .to_string()
}
fn default_server_host() -> String {
    String::from("127.0.0.1")
}
fn default_server_port() -> u16 {
    30120
}
fn default_updater_mode() -> String {
    String::from("github")
}
fn default_mysql_string() -> String {
    String::from("mysql://root@localhost/dfive?charset=utf8mb4")
}
fn default_language() -> String {
    String::from("vi")
}

impl Default for AdminConfig {
    fn default() -> Self {
        Self {
            fx_server_path: default_fxserver_dir(),
            server_host: default_server_host(),
            server_port: default_server_port(),
            auth_api_url: String::new(),
            updater_mode: default_updater_mode(),
            updater_url: String::new(),
            git_source_repo: String::new(),
            server_license_key: String::new(),
            mysql_connection_string: default_mysql_string(),
            language: default_language(),
        }
    }
}

fn admin_config_path() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("DFiveFXServerAdmin").join("admin-config.json")
}

#[tauri::command]
pub fn load_admin_config() -> Result<AdminConfig, String> {
    let path = admin_config_path();
    if !path.exists() {
        return Ok(AdminConfig::default());
    }
    let raw = fs::read_to_string(&path).map_err(|e| format!("Failed to read admin config: {e}"))?;
    let parsed: AdminConfig =
        serde_json::from_str(&raw).unwrap_or_else(|_| AdminConfig::default());
    Ok(parsed)
}

#[tauri::command]
pub fn save_admin_config(config: AdminConfig) -> Result<(), String> {
    let path = admin_config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create admin config dir: {e}"))?;
    }
    let json = serde_json::to_string_pretty(&config)
        .map_err(|e| format!("Failed to serialize admin config: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("Failed to write admin config: {e}"))?;
    Ok(())
}

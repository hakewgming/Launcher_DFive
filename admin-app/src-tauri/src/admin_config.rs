use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;

pub const DEFAULT_FXSERVER_7Z_URL: &str =
    "https://cfx-downloads.akamaized.net/prod/01a23105-9ad4-74c6-a1bf-97e6515e5948/server.7z";

/// Private Admin, DFive Admin, Recipe Deployer, and Security configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminConfig {
    /// Root DFive server directory containing `bin/FXServer.exe` and `txData/`
    #[serde(default = "default_fxserver_dir")]
    pub fx_server_path: String,
    /// Active deployed `*.base` folder (or existing server data folder) containing `server.cfg` & `resources/`
    #[serde(default)]
    pub active_base_path: String,
    /// OneSync mode from deployed recipe: "on" | "legacy" | "off"
    #[serde(default = "default_onesync")]
    pub onesync: String,
    #[serde(default = "default_server_name")]
    pub server_name: String,
    #[serde(default = "default_server_host")]
    pub server_host: String,
    #[serde(default = "default_server_port")]
    pub server_port: u16,
    #[serde(default = "default_web_port")]
    pub web_port: u16,
    #[serde(default = "default_artifact_url")]
    pub fxserver_artifact_url: String,
    #[serde(default)]
    pub auth_api_url: String,
    #[serde(default = "default_updater_mode")]
    pub updater_mode: String,
    #[serde(default)]
    pub updater_url: String,
    #[serde(default)]
    pub git_source_repo: String,
    #[serde(default)]
    pub github_token: String,
    #[serde(default)]
    pub server_license_key: String,
    #[serde(default = "default_mysql_string")]
    pub mysql_connection_string: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub setup_completed: bool,
    #[serde(default = "default_admin_user")]
    pub admin_username: String,
    #[serde(default)]
    pub admin_password_hash: String,
}

fn default_fxserver_dir() -> String {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("DFive")
        .join("DFive.server")
        .to_string_lossy()
        .to_string()
}
fn default_onesync() -> String {
    String::from("on")
}
fn default_server_name() -> String {
    String::from("Dual Fate Roleplay • DFive")
}
fn default_server_host() -> String {
    String::from("127.0.0.1")
}
fn default_server_port() -> u16 {
    30120
}
fn default_web_port() -> u16 {
    40120
}
fn default_artifact_url() -> String {
    String::from(DEFAULT_FXSERVER_7Z_URL)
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
fn default_admin_user() -> String {
    String::from("admin")
}

impl Default for AdminConfig {
    fn default() -> Self {
        Self {
            fx_server_path: default_fxserver_dir(),
            active_base_path: String::new(),
            onesync: default_onesync(),
            server_name: default_server_name(),
            server_host: default_server_host(),
            server_port: default_server_port(),
            web_port: default_web_port(),
            fxserver_artifact_url: default_artifact_url(),
            auth_api_url: String::new(),
            updater_mode: default_updater_mode(),
            updater_url: String::new(),
            git_source_repo: String::new(),
            github_token: String::new(),
            server_license_key: String::new(),
            mysql_connection_string: default_mysql_string(),
            language: default_language(),
            setup_completed: false,
            admin_username: default_admin_user(),
            admin_password_hash: String::new(),
        }
    }
}

impl AdminConfig {
    /// Returns the active server data directory (`*.base` if set, otherwise `fx_server_path`)
    pub fn effective_data_dir(&self) -> String {
        if !self.active_base_path.trim().is_empty() {
            self.active_base_path.clone()
        } else {
            self.fx_server_path.clone()
        }
    }
}

pub fn hash_admin_password(username: &str, password: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(format!("dfive_admin_v1:{}:{}", username.trim().to_lowercase(), password));
    hex::encode(hasher.finalize())
}

fn admin_config_path() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("DFiveFXServerAdmin").join("admin-config.json")
}

pub fn read_admin_config_sync() -> AdminConfig {
    let path = admin_config_path();
    if !path.exists() {
        return AdminConfig::default();
    }
    fs::read_to_string(&path)
        .ok()
        .and_then(|raw| serde_json::from_str::<AdminConfig>(&raw).ok())
        .unwrap_or_default()
}

pub fn write_admin_config_sync(config: &AdminConfig) -> Result<(), String> {
    let path = admin_config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create admin config dir: {e}"))?;
    }
    let json = serde_json::to_string_pretty(config)
        .map_err(|e| format!("Failed to serialize admin config: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("Failed to write admin config: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn load_admin_config() -> Result<AdminConfig, String> {
    Ok(read_admin_config_sync())
}

#[tauri::command]
pub fn save_admin_config(config: AdminConfig) -> Result<(), String> {
    write_admin_config_sync(&config)?;

    // Keep Launcher CMS in sync with VPS IP / Port / Server Name from Admin Settings
    let mut cms = crate::launcher_cms::read_launcher_cms_sync();
    if !config.server_host.trim().is_empty() {
        cms.server_host = config.server_host.trim().to_string();
    }
    if config.server_port > 0 {
        cms.server_port = config.server_port;
    }
    if !config.server_name.trim().is_empty() {
        cms.server_name = config.server_name.trim().to_string();
    }
    if let Ok(saved_cms) = crate::launcher_cms::save_launcher_cms_sync(cms) {
        let tok = config.github_token.trim().to_string();
        if !tok.is_empty() {
            tauri::async_runtime::spawn(async move {
                let _ = crate::launcher_cms::publish_cms_to_github(
                    &saved_cms,
                    "hakewgming/Launcher_DFive",
                    &tok,
                )
                .await;
            });
        }
    }

    Ok(())
}

#[tauri::command]
pub fn complete_admin_setup(
    admin_username: String,
    admin_password: String,
    server_name: String,
) -> Result<AdminConfig, String> {
    let mut cfg = read_admin_config_sync();
    if admin_username.trim().len() < 3 {
        return Err("Tên tài khoản Admin phải có ít nhất 3 ký tự.".to_string());
    }
    if admin_password.len() < 4 {
        return Err("Mật khẩu Admin phải có ít nhất 4 ký tự.".to_string());
    }
    cfg.admin_username = admin_username.trim().to_string();
    cfg.admin_password_hash = hash_admin_password(&cfg.admin_username, &admin_password);
    if !server_name.trim().is_empty() {
        cfg.server_name = server_name.trim().to_string();
    }
    cfg.setup_completed = true;
    write_admin_config_sync(&cfg)?;
    Ok(cfg)
}

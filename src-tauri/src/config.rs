use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Player-only settings for the public DFive Launcher (no admin/server secrets)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherSettings {
    #[serde(default)]
    pub gta_path: String,
    #[serde(default = "default_client_dir")]
    pub client_path: String,
    #[serde(default = "default_launch_args")]
    pub launch_args: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_true")]
    pub discord_rpc_enabled: bool,
    #[serde(default = "default_true")]
    pub auto_update_on_play: bool,
    #[serde(default = "default_window_mode")]
    pub window_mode: String, // "fullscreen" | "windowed"
    #[serde(default = "default_bgm_volume")]
    pub bgm_volume: u8, // 0..=100 (default 35%)
    #[serde(default)]
    pub bgm_muted: bool,
    #[serde(default)]
    pub skip_intro: bool,
    #[serde(default = "default_true")]
    pub minimize_to_tray_on_play: bool,
}

fn default_launch_args() -> String {
    String::new()
}
fn default_language() -> String {
    String::from("vi")
}
fn default_true() -> bool {
    true
}
fn default_window_mode() -> String {
    String::from("fullscreen")
}
fn default_bgm_volume() -> u8 {
    35
}

pub fn default_client_dir() -> String {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("DFive")
        .to_string_lossy()
        .to_string()
}

impl Default for LauncherSettings {
    fn default() -> Self {
        Self {
            gta_path: String::new(),
            client_path: default_client_dir(),
            launch_args: default_launch_args(),
            language: default_language(),
            discord_rpc_enabled: true,
            auto_update_on_play: true,
            window_mode: default_window_mode(),
            bgm_volume: default_bgm_volume(),
            bgm_muted: false,
            skip_intro: false,
            minimize_to_tray_on_play: true,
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
    fs::create_dir_all(root.join("DFive.app").join("data"))
        .map_err(|e| format!("Không thể khởi tạo thư mục {}: {e}", root.display()))?;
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

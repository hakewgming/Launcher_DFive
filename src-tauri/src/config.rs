use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherSettings {
    pub gta_path: String,
    pub client_path: String,
    pub launch_args: String,
    pub language: String,
    pub discord_rpc_enabled: bool,
    pub updater_mode: String, // "github" | "cdn"
    pub updater_url: String,
    pub auto_update_on_play: bool,
}

impl Default for LauncherSettings {
    fn default() -> Self {
        Self {
            gta_path: String::new(),
            client_path: default_client_dir(),
            launch_args: String::from("-windowed"),
            language: String::from("vi"),
            discord_rpc_enabled: true,
            updater_mode: String::from("github"),
            updater_url: String::from("https://api.github.com/repos/hakewgming/Launcher_DFive/releases/latest"),
            auto_update_on_play: true,
        }
    }
}

pub fn default_client_dir() -> String {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("DFive")
        .to_string_lossy()
        .to_string()
}

pub fn settings_file_path() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("DFiveLauncher").join("settings.json")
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

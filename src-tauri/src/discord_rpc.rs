use discord_rich_presence::{activity, DiscordIpc, DiscordIpcClient};
use std::sync::Mutex;

pub struct DiscordRpcState {
    client: Mutex<Option<DiscordIpcClient>>,
    app_id: Mutex<String>,
}

impl DiscordRpcState {
    pub fn new() -> Self {
        Self {
            client: Mutex::new(None),
            app_id: Mutex::new(String::new()),
        }
    }
}

#[tauri::command]
pub fn update_discord_presence(
    state: tauri::State<'_, DiscordRpcState>,
    app_id: String,
    details: String,
    presence_state: String,
    enabled: bool,
) -> Result<(), String> {
    let mut client_guard = state.client.lock().map_err(|e| e.to_string())?;
    let mut id_guard = state.app_id.lock().map_err(|e| e.to_string())?;

    if !enabled || app_id.trim().is_empty() || app_id.contains("YOUR_DISCORD_APP_ID") {
        if let Some(mut c) = client_guard.take() {
            let _ = c.close();
        }
        return Ok(());
    }

    if *id_guard != app_id || client_guard.is_none() {
        if let Some(mut old) = client_guard.take() {
            let _ = old.close();
        }
        if let Ok(mut new_client) = DiscordIpcClient::new(&app_id) {
            if new_client.connect().is_ok() {
                *id_guard = app_id;
                *client_guard = Some(new_client);
            }
        }
    }

    if let Some(ref mut client) = *client_guard {
        let payload = activity::Activity::new()
            .details(&details)
            .state(&presence_state)
            .assets(
                activity::Assets::new()
                    .large_image("dfive_logo")
                    .large_text("DFive Launcher"),
            );
        let _ = client.set_activity(payload);
    }

    Ok(())
}

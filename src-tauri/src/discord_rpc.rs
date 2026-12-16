use discord_rich_presence::{activity, DiscordIpc, DiscordIpcClient};
use serde::Deserialize;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct DiscordRpcState {
    client: Mutex<Option<DiscordIpcClient>>,
    app_id: Mutex<String>,
    started_at: i64,
}

impl DiscordRpcState {
    pub fn new() -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        Self {
            client: Mutex::new(None),
            app_id: Mutex::new(String::new()),
            started_at: now,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscordPresencePayload {
    pub enabled: bool,
    pub app_id: String,
    #[serde(default)]
    pub details: String,
    #[serde(default)]
    pub presence_state: String,
    #[serde(default)]
    pub large_image_key: String,
    #[serde(default)]
    pub large_image_text: String,
    #[serde(default)]
    pub small_image_key: String,
    #[serde(default)]
    pub small_image_text: String,
    #[serde(default)]
    pub button1_label: String,
    #[serde(default)]
    pub button1_url: String,
    #[serde(default)]
    pub button2_label: String,
    #[serde(default)]
    pub button2_url: String,
}

fn build_activity<'a>(
    req: &'a DiscordPresencePayload,
    started_at: i64,
) -> activity::Activity<'a> {
    let mut act = activity::Activity::new();

    if !req.details.trim().is_empty() {
        act = act.details(req.details.trim());
    }
    if !req.presence_state.trim().is_empty() {
        act = act.state(req.presence_state.trim());
    }
    if started_at > 0 {
        act = act.timestamps(activity::Timestamps::new().start(started_at));
    }

    let has_large = !req.large_image_key.trim().is_empty();
    let has_small = !req.small_image_key.trim().is_empty();
    if has_large || has_small {
        let mut assets = activity::Assets::new();
        if has_large {
            assets = assets.large_image(req.large_image_key.trim());
            if !req.large_image_text.trim().is_empty() {
                assets = assets.large_text(req.large_image_text.trim());
            }
        }
        if has_small {
            assets = assets.small_image(req.small_image_key.trim());
            if !req.small_image_text.trim().is_empty() {
                assets = assets.small_text(req.small_image_text.trim());
            }
        }
        act = act.assets(assets);
    }

    let mut buttons: Vec<activity::Button<'a>> = Vec::new();
    let b1_label = req.button1_label.trim();
    let b1_url = req.button1_url.trim();
    if !b1_label.is_empty() && (b1_url.starts_with("https://") || b1_url.starts_with("http://")) {
        buttons.push(activity::Button::new(b1_label, b1_url));
    }
    let b2_label = req.button2_label.trim();
    let b2_url = req.button2_url.trim();
    if !b2_label.is_empty() && (b2_url.starts_with("https://") || b2_url.starts_with("http://")) {
        buttons.push(activity::Button::new(b2_label, b2_url));
    }
    if !buttons.is_empty() {
        act = act.buttons(buttons);
    }

    act
}

#[tauri::command]
pub fn update_discord_presence(
    state: tauri::State<'_, DiscordRpcState>,
    req: DiscordPresencePayload,
) -> Result<bool, String> {
    let mut client_guard = state.client.lock().map_err(|e| e.to_string())?;
    let mut id_guard = state.app_id.lock().map_err(|e| e.to_string())?;

    let clean_app_id = req.app_id.trim().to_string();
    if !req.enabled
        || clean_app_id.is_empty()
        || clean_app_id.contains("YOUR_DISCORD_APP_ID")
        || !clean_app_id.chars().all(|c| c.is_ascii_digit())
    {
        if let Some(mut c) = client_guard.take() {
            let _ = c.close();
        }
        id_guard.clear();
        return Ok(false);
    }

    if *id_guard != clean_app_id || client_guard.is_none() {
        if let Some(mut old) = client_guard.take() {
            let _ = old.close();
        }
        if let Ok(mut new_client) = DiscordIpcClient::new(&clean_app_id) {
            if new_client.connect().is_ok() {
                *id_guard = clean_app_id.clone();
                *client_guard = Some(new_client);
            }
        }
    }

    if let Some(ref mut client) = *client_guard {
        let payload = build_activity(&req, state.started_at);
        if client.set_activity(payload).is_ok() {
            return Ok(true);
        }

        // Auto-reconnect once if Discord Desktop was restarted after Launcher opened
        let _ = client.close();
        *client_guard = None;
        if let Ok(mut reconnected) = DiscordIpcClient::new(&clean_app_id) {
            if reconnected.connect().is_ok() {
                let retry_payload = build_activity(&req, state.started_at);
                let ok = reconnected.set_activity(retry_payload).is_ok();
                *id_guard = clean_app_id;
                *client_guard = Some(reconnected);
                return Ok(ok);
            }
        }
    }

    Ok(false)
}

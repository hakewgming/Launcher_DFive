use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerStatus {
    pub online: bool,
    pub players: u32,
    pub max_players: u32,
    pub ping: u64,
    pub hostname: String,
    pub mapname: String,
}

#[derive(Debug, Deserialize)]
struct FxDynamicJson {
    clients: Option<u32>,
    sv_maxclients: Option<String>,
    hostname: Option<String>,
    mapname: Option<String>,
}

#[tauri::command]
pub async fn fetch_server_status(host: String, port: u16) -> Result<ServerStatus, String> {
    let url = format!("http://{}:{}/dynamic.json", host, port);
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(4))
        .build()
        .map_err(|e| e.to_string())?;

    let start = Instant::now();
    match client.get(&url).send().await {
        Ok(resp) if resp.status().is_success() => {
            let ping = start.elapsed().as_millis() as u64;
            let data: FxDynamicJson = resp.json().await.map_err(|e| e.to_string())?;
            let max_players = data
                .sv_maxclients
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(200);

            Ok(ServerStatus {
                online: true,
                players: data.clients.unwrap_or(0),
                max_players,
                ping,
                hostname: data.hostname.unwrap_or_else(|| "DFive Roleplay".to_string()),
                mapname: data.mapname.unwrap_or_else(|| "Los Santos".to_string()),
            })
        }
        _ => Ok(ServerStatus {
            online: false,
            players: 0,
            max_players: 200,
            ping: 0,
            hostname: "DFive Roleplay".to_string(),
            mapname: "Los Santos".to_string(),
        }),
    }
}

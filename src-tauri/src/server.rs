use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::net::{TcpStream, ToSocketAddrs};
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

fn parse_u32_val(val: Option<&Value>, default_val: u32) -> u32 {
    match val {
        Some(Value::Number(n)) => n.as_u64().map(|v| v as u32).unwrap_or(default_val),
        Some(Value::String(s)) => s.trim().parse::<u32>().unwrap_or(default_val),
        _ => default_val,
    }
}

fn parse_str_val(val: Option<&Value>, default_val: &str) -> String {
    val.and_then(|v| v.as_str())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or(default_val)
        .to_string()
}

fn check_tcp_reachable(host: &str, port: u16) -> Option<u64> {
    let addr_str = format!("{host}:{port}");
    let start = Instant::now();
    let addrs = addr_str.to_socket_addrs().ok()?;
    for addr in addrs {
        if TcpStream::connect_timeout(&addr, Duration::from_millis(2500)).is_ok() {
            return Some(start.elapsed().as_millis().max(1) as u64);
        }
    }
    None
}

#[tauri::command]
pub async fn fetch_server_status(host: String, port: u16) -> Result<ServerStatus, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .no_proxy()
        .build()
        .map_err(|e| e.to_string())?;

    // 1. Primary: /dynamic.json (flexible JSON parsing — accepts string or number sv_maxclients)
    let dynamic_url = format!("http://{}:{}/dynamic.json", host, port);
    let start = Instant::now();
    if let Ok(resp) = client
        .get(&dynamic_url)
        .header("Cache-Control", "no-cache")
        .send()
        .await
    {
        if resp.status().is_success() {
            let ping = start.elapsed().as_millis().max(1) as u64;
            if let Ok(val) = resp.json::<Value>().await {
                return Ok(ServerStatus {
                    online: true,
                    players: parse_u32_val(val.get("clients"), 0),
                    max_players: parse_u32_val(val.get("sv_maxclients"), 200),
                    ping,
                    hostname: parse_str_val(val.get("hostname"), "Dual Fate Roleplay"),
                    mapname: parse_str_val(val.get("mapname"), "Los Santos"),
                });
            }
            return Ok(ServerStatus {
                online: true,
                players: 0,
                max_players: 200,
                ping,
                hostname: "Dual Fate Roleplay".to_string(),
                mapname: "Los Santos".to_string(),
            });
        }
    }

    // 2. Fallback: /info.json (always served by FXServer even if /dynamic.json is throttled)
    let info_url = format!("http://{}:{}/info.json", host, port);
    let info_start = Instant::now();
    if let Ok(resp) = client
        .get(&info_url)
        .header("Cache-Control", "no-cache")
        .send()
        .await
    {
        if resp.status().is_success() {
            let ping = info_start.elapsed().as_millis().max(1) as u64;
            let val = resp.json::<Value>().await.ok();
            let vars = val.as_ref().and_then(|v| v.get("vars"));
            let max_players = parse_u32_val(vars.and_then(|v| v.get("sv_maxClients")), 200);
            let hostname = parse_str_val(
                vars.and_then(|v| v.get("sv_projectName")),
                "Dual Fate Roleplay",
            );
            return Ok(ServerStatus {
                online: true,
                players: 0,
                max_players,
                ping,
                hostname,
                mapname: "Los Santos".to_string(),
            });
        }
    }

    // 3. Final fallback: direct TCP port check (if port 30120 accepts connections, FXServer is online)
    let host_clone = host.clone();
    if let Ok(Some(tcp_ping)) =
        tokio::task::spawn_blocking(move || check_tcp_reachable(&host_clone, port)).await
    {
        return Ok(ServerStatus {
            online: true,
            players: 0,
            max_players: 200,
            ping: tcp_ping,
            hostname: "Dual Fate Roleplay".to_string(),
            mapname: "Los Santos".to_string(),
        });
    }

    Ok(ServerStatus {
        online: false,
        players: 0,
        max_players: 200,
        ping: 0,
        hostname: "Dual Fate Roleplay".to_string(),
        mapname: "Los Santos".to_string(),
    })
}

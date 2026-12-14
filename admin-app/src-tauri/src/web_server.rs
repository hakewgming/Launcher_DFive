use crate::admin_config::read_admin_config_sync;
use crate::fxserver::{
    build_status_info, collect_system_metrics, execute_resource_action_internal,
    fetch_live_players_internal, spawn_fxserver_internal, FxServerState,
};
use axum::{
    extract::State,
    response::Html,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use tower_http::cors::CorsLayer;

#[derive(Clone)]
struct WebAppState {
    fx: FxServerState,
}

#[derive(Deserialize)]
struct ConsoleCmdBody {
    command: String,
}

#[derive(Deserialize)]
struct CfgBody {
    content: String,
}

#[derive(Deserialize)]
struct ResourceActionBody {
    action: String, // "ensure" | "start" | "stop" | "restart" | "refresh"
    resource: String,
}

#[derive(Serialize)]
struct ApiMsg {
    ok: bool,
    message: String,
}

async fn index_html() -> Html<&'static str> {
    Html(DFIVE_ADMIN_WEB_HTML)
}

#[derive(Deserialize)]
struct HitchFilterBody {
    hide_hitch: bool,
}

async fn api_status(State(st): State<WebAppState>) -> Json<serde_json::Value> {
    let cfg = read_admin_config_sync();
    let data_dir = cfg.effective_data_dir();
    if st.fx.is_running() {
        let _ = st.fx.fetch_live_resources(false).await;
    }
    let status = build_status_info(&st.fx, &cfg.fx_server_path, &data_dir);
    let metrics = collect_system_metrics(&st.fx);
    let active_port = st.fx.server_port.lock().map(|g| *g).unwrap_or(cfg.server_port);
    let players = fetch_live_players_internal(&st.fx, active_port).await;
    let hide_hitch = st.fx.suppress_hitch.lock().map(|g| *g).unwrap_or(true);
    Json(serde_json::json!({
        "serverName": cfg.server_name,
        "serverPort": active_port,
        "webPort": cfg.web_port,
        "onesync": cfg.onesync,
        "activeBasePath": data_dir,
        "hideHitch": hide_hitch,
        "status": status,
        "metrics": metrics,
        "playersCount": players.len(),
        "players": players,
    }))
}

async fn api_logs(State(st): State<WebAppState>) -> Json<Vec<String>> {
    let logs = st.fx.logs.lock().map(|g| g.clone()).unwrap_or_default();
    Json(logs)
}

async fn api_clear_logs(State(st): State<WebAppState>) -> Json<ApiMsg> {
    st.fx.clear_logs();
    Json(ApiMsg {
        ok: true,
        message: "Đã xóa sạch Console log.".to_string(),
    })
}

async fn api_hitch_filter(
    State(st): State<WebAppState>,
    Json(body): Json<HitchFilterBody>,
) -> Json<ApiMsg> {
    if let Ok(mut g) = st.fx.suppress_hitch.lock() {
        *g = body.hide_hitch;
    }
    Json(ApiMsg {
        ok: true,
        message: if body.hide_hitch {
            "Đã bật ẩn spam Hitch Warning.".to_string()
        } else {
            "Đã hiện lại Hitch Warning.".to_string()
        },
    })
}

async fn api_console(
    State(st): State<WebAppState>,
    Json(body): Json<ConsoleCmdBody>,
) -> Json<ApiMsg> {
    match st.fx.send_command_async(&body.command).await {
        Ok(msg) => Json(ApiMsg {
            ok: true,
            message: msg,
        }),
        Err(e) => Json(ApiMsg {
            ok: false,
            message: e,
        }),
    }
}

async fn api_server_start(State(st): State<WebAppState>) -> Json<ApiMsg> {
    let cfg = read_admin_config_sync();
    let data_dir = cfg.effective_data_dir();
    match spawn_fxserver_internal(
        None,
        &st.fx,
        &cfg.fx_server_path,
        &data_dir,
        &cfg.onesync,
        cfg.server_port,
    ) {
        Ok(msg) => Json(ApiMsg { ok: true, message: msg }),
        Err(e) => Json(ApiMsg { ok: false, message: e }),
    }
}

async fn api_server_stop(State(st): State<WebAppState>) -> Json<ApiMsg> {
    let msg = st.fx.stop_process();
    Json(ApiMsg { ok: true, message: msg })
}

async fn api_server_restart(State(st): State<WebAppState>) -> Json<ApiMsg> {
    let _ = st.fx.stop_process();
    let cfg = read_admin_config_sync();
    let data_dir = cfg.effective_data_dir();
    match spawn_fxserver_internal(
        None,
        &st.fx,
        &cfg.fx_server_path,
        &data_dir,
        &cfg.onesync,
        cfg.server_port,
    ) {
        Ok(msg) => Json(ApiMsg { ok: true, message: msg }),
        Err(e) => Json(ApiMsg { ok: false, message: e }),
    }
}

async fn api_resource_action(
    State(st): State<WebAppState>,
    Json(body): Json<ResourceActionBody>,
) -> Json<ApiMsg> {
    match execute_resource_action_internal(&st.fx, &body.action, &body.resource).await {
        Ok(reply) => Json(ApiMsg {
            ok: true,
            message: reply,
        }),
        Err(e) => Json(ApiMsg { ok: false, message: e }),
    }
}

async fn api_get_cfg() -> Json<serde_json::Value> {
    let cfg = read_admin_config_sync();
    let path = PathBuf::from(cfg.effective_data_dir()).join("server.cfg");
    let content = fs::read_to_string(&path).unwrap_or_default();
    Json(serde_json::json!({ "content": content }))
}

async fn api_save_cfg(Json(body): Json<CfgBody>) -> Json<ApiMsg> {
    let cfg = read_admin_config_sync();
    let root = PathBuf::from(cfg.effective_data_dir());
    let _ = fs::create_dir_all(&root);
    match fs::write(root.join("server.cfg"), body.content) {
        Ok(_) => Json(ApiMsg {
            ok: true,
            message: "Đã lưu server.cfg thành công!".to_string(),
        }),
        Err(e) => Json(ApiMsg {
            ok: false,
            message: e.to_string(),
        }),
    }
}

/// Spawns the built-in DFive Admin (txAdmin-style) Web Dashboard on http://0.0.0.0:40120
pub fn spawn_web_dashboard(fx_state: FxServerState, port: u16) {
    let state = WebAppState { fx: fx_state };
    tauri::async_runtime::spawn(async move {
        let app = Router::new()
            .route("/", get(index_html))
            .route("/api/status", get(api_status))
            .route("/api/logs", get(api_logs))
            .route("/api/logs/clear", post(api_clear_logs))
            .route("/api/logs/hitch-filter", post(api_hitch_filter))
            .route("/api/console", post(api_console))
            .route("/api/server/start", post(api_server_start))
            .route("/api/server/stop", post(api_server_stop))
            .route("/api/server/restart", post(api_server_restart))
            .route("/api/resources/action", post(api_resource_action))
            .route("/api/cfg", get(api_get_cfg).post(api_save_cfg))
            .layer(CorsLayer::permissive())
            .with_state(state);

        let addr = SocketAddr::from(([0, 0, 0, 0], port));
        if let Ok(listener) = tokio::net::TcpListener::bind(addr).await {
            let _ = axum::serve(listener, app).await;
        }
    });
}

const DFIVE_ADMIN_WEB_HTML: &str = r##"<!doctype html>
<html lang="vi">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width,initial-scale=1" />
<title>DFive Admin — FXServer Control Panel</title>
<style>
  :root{
    --bg:#060911;
    --surface:rgba(15,20,34,.82);
    --surface-solid:#0f1422;
    --surface-2:rgba(22,29,48,.75);
    --border:rgba(255,255,255,.08);
    --border-hi:rgba(255,255,255,.15);
    --accent:#ff7a18;
    --accent-2:#ffb347;
    --green:#22c55e;
    --red:#ef4444;
    --yellow:#f59e0b;
    --blue:#38bdf8;
    --purple:#a855f7;
    --text:#f8fafc;
    --muted:#94a3b8;
    --dim:#64748b;
  }
  *{box-sizing:border-box;margin:0;padding:0}
  html,body{height:100%}
  body{
    font-family:Inter,system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;
    background:
      radial-gradient(900px 500px at 12% -10%, rgba(255,122,24,.12), transparent 60%),
      radial-gradient(700px 500px at 92% 110%, rgba(56,189,248,.09), transparent 60%),
      var(--bg);
    color:var(--text);
    display:flex;
    min-height:100vh;
    overflow-x:hidden;
  }
  ::-webkit-scrollbar{width:7px;height:7px}
  ::-webkit-scrollbar-track{background:transparent}
  ::-webkit-scrollbar-thumb{background:rgba(148,163,184,.25);border-radius:99px}
  ::-webkit-scrollbar-thumb:hover{background:rgba(148,163,184,.45)}

  /* Sidebar */
  aside{
    width:256px;
    flex-shrink:0;
    background:rgba(10,14,25,.92);
    backdrop-filter:blur(18px);
    border-right:1px solid var(--border);
    padding:20px 14px;
    display:flex;
    flex-direction:column;
    gap:6px;
    position:sticky;
    top:0;
    height:100vh;
  }
  .brand{
    display:flex;
    align-items:center;
    gap:12px;
    padding:6px 10px 18px;
    border-bottom:1px solid var(--border);
    margin-bottom:10px;
  }
  .brand-mark{
    width:38px;height:38px;border-radius:12px;
    background:linear-gradient(135deg,#ff7a18,#ffb347);
    display:grid;place-items:center;
    color:#090c14;font-weight:900;font-size:15px;letter-spacing:-.5px;
    box-shadow:0 8px 22px rgba(255,122,24,.32);
    flex-shrink:0;
  }
  .brand-title{font-size:16px;font-weight:800;letter-spacing:-.2px;color:#fff;line-height:1.15}
  .brand-sub{font-size:10.5px;font-weight:700;letter-spacing:.9px;color:var(--accent-2);text-transform:uppercase;margin-top:2px}
  .nav-group-label{font-size:10.5px;font-weight:700;letter-spacing:.8px;color:var(--dim);text-transform:uppercase;padding:8px 12px 4px}
  .nav-btn{
    display:flex;align-items:center;justify-content:space-between;gap:10px;
    padding:10px 12px;border-radius:11px;border:1px solid transparent;
    background:transparent;color:var(--muted);text-align:left;
    font-size:13.5px;font-weight:600;cursor:pointer;
    transition:all .16s ease;
  }
  .nav-btn-left{display:flex;align-items:center;gap:10px}
  .nav-btn svg{width:17px;height:17px;opacity:.85;flex-shrink:0}
  .nav-btn:hover{background:rgba(255,255,255,.04);color:#fff}
  .nav-btn.active{
    background:linear-gradient(135deg,rgba(255,122,24,.2),rgba(255,179,71,.08));
    border-color:rgba(255,122,24,.32);
    color:#fff;
    box-shadow:inset 0 1px 0 rgba(255,255,255,.06);
  }
  .nav-btn.active svg{color:var(--accent-2);opacity:1}
  .nav-pill{
    font-size:11px;font-weight:700;padding:2px 8px;border-radius:999px;
    background:rgba(255,255,255,.07);color:var(--muted);
  }
  .nav-btn.active .nav-pill{background:rgba(255,122,24,.25);color:#ffd29d}

  .side-footer{
    margin-top:auto;
    padding:12px;
    border-radius:13px;
    background:rgba(255,255,255,.03);
    border:1px solid var(--border);
    display:flex;flex-direction:column;gap:8px;
  }
  .side-status-row{display:flex;align-items:center;justify-content:space-between;font-size:12px}
  .dot{width:8px;height:8px;border-radius:50%;display:inline-block;margin-right:6px}
  .dot.on{background:var(--green);box-shadow:0 0 10px rgba(34,197,94,.75);animation:pulse 2s infinite}
  .dot.off{background:var(--red);box-shadow:0 0 8px rgba(239,68,68,.55)}
  @keyframes pulse{0%,100%{opacity:1;transform:scale(1)}50%{opacity:.55;transform:scale(.85)}}

  /* Main Area */
  main{
    flex:1;
    padding:24px 28px 34px;
    display:flex;
    flex-direction:column;
    gap:20px;
    max-width:1360px;
    width:100%;
    margin:0 auto;
  }

  /* Header */
  .topbar{
    display:flex;justify-content:space-between;align-items:center;gap:16px;flex-wrap:wrap;
    padding:16px 20px;
    background:var(--surface);
    backdrop-filter:blur(16px);
    border:1px solid var(--border);
    border-radius:16px;
  }
  .title-block{display:flex;flex-direction:column;gap:6px}
  .title-row{display:flex;align-items:center;gap:10px;flex-wrap:wrap}
  .srv-title{font-size:21px;font-weight:800;letter-spacing:-.3px}
  .meta-chips{display:flex;align-items:center;gap:8px;flex-wrap:wrap}
  .chip{
    display:inline-flex;align-items:center;gap:5px;
    padding:3px 10px;border-radius:999px;font-size:11.5px;font-weight:600;
    background:rgba(255,255,255,.05);border:1px solid var(--border);color:var(--muted);
  }
  .chip strong{color:#e2e8f0}

  .badge{
    display:inline-flex;align-items:center;gap:5px;
    padding:4px 10px;border-radius:999px;font-size:11px;font-weight:800;
    letter-spacing:.5px;text-transform:uppercase;
  }
  .badge.on{background:rgba(34,197,94,.16);border:1px solid rgba(34,197,94,.35);color:#86efac}
  .badge.off{background:rgba(239,68,68,.15);border:1px solid rgba(239,68,68,.35);color:#fca5a5}
  .badge.warn{background:rgba(245,158,11,.16);border:1px solid rgba(245,158,11,.35);color:#fde68a}

  /* Buttons */
  .actions{display:flex;gap:8px;align-items:center;flex-wrap:wrap}
  button.btn{
    display:inline-flex;align-items:center;gap:7px;
    padding:9px 15px;border-radius:11px;border:1px solid var(--border);
    background:rgba(255,255,255,.04);color:#f1f5f9;
    font-weight:600;font-size:13px;cursor:pointer;
    transition:all .15s ease;
  }
  button.btn svg{width:14px;height:14px}
  button.btn:hover:not(:disabled){background:rgba(255,255,255,.09);border-color:var(--border-hi);transform:translateY(-1px)}
  button.btn:active:not(:disabled){transform:translateY(0)}
  button.btn:disabled{opacity:.42;cursor:not-allowed}
  button.btn.primary{
    background:linear-gradient(135deg,#ff7a18,#ffa43b);
    color:#090c14;border:none;font-weight:700;
    box-shadow:0 6px 18px rgba(255,122,24,.28);
  }
  button.btn.primary:hover:not(:disabled){filter:brightness(1.06)}
  button.btn.success{background:rgba(34,197,94,.16);border-color:rgba(34,197,94,.38);color:#86efac}
  button.btn.success:hover:not(:disabled){background:rgba(34,197,94,.24)}
  button.btn.warn{background:rgba(245,158,11,.15);border-color:rgba(245,158,11,.38);color:#fde68a}
  button.btn.warn:hover:not(:disabled){background:rgba(245,158,11,.24)}
  button.btn.danger{background:rgba(239,68,68,.15);border-color:rgba(239,68,68,.38);color:#fecaca}
  button.btn.danger:hover:not(:disabled){background:rgba(239,68,68,.25)}
  button.btn.sm{padding:6px 11px;font-size:12px;border-radius:9px}

  /* KPI Grid */
  .kpi-grid{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:16px}
  .card{
    background:var(--surface);
    backdrop-filter:blur(14px);
    border:1px solid var(--border);
    border-radius:16px;
    padding:18px;
  }
  .kpi-card{display:flex;flex-direction:column;gap:12px;position:relative;overflow:hidden}
  .kpi-top{display:flex;justify-content:space-between;align-items:center}
  .kpi-label{font-size:12.5px;font-weight:600;color:var(--muted)}
  .kpi-icon{
    width:34px;height:34px;border-radius:10px;display:grid;place-items:center;
  }
  .kpi-icon.blue{background:rgba(56,189,248,.14);color:#38bdf8}
  .kpi-icon.amber{background:rgba(255,122,24,.15);color:#ffb347}
  .kpi-icon.purple{background:rgba(168,85,247,.15);color:#c084fc}
  .kpi-icon.green{background:rgba(34,197,94,.15);color:#4ade80}
  .kpi-val{font-size:26px;font-weight:800;letter-spacing:-.5px;line-height:1.1}
  .kpi-sub{font-size:11.5px;color:var(--dim)}
  .bar-track{height:6px;background:rgba(255,255,255,.07);border-radius:99px;overflow:hidden}
  .bar-fill{height:100%;border-radius:99px;transition:width .35s ease}
  .bar-fill.amber{background:linear-gradient(90deg,#ff7a18,#ffb347)}
  .bar-fill.purple{background:linear-gradient(90deg,#8b5cf6,#c084fc)}
  .bar-fill.green{background:linear-gradient(90deg,#16a34a,#4ade80)}

  /* Dashboard 2-column content */
  .dash-grid{display:grid;grid-template-columns:1.1fr .9fr;gap:16px;margin-top:16px}
  .card-head{display:flex;justify-content:space-between;align-items:center;gap:10px;margin-bottom:14px}
  .card-title{font-size:14.5px;font-weight:700;display:flex;align-items:center;gap:8px}
  .card-sub{font-size:12px;color:var(--muted)}

  /* Sparkline Chart */
  .chart-wrap{
    background:rgba(5,8,16,.7);
    border:1px solid var(--border);
    border-radius:12px;
    padding:12px 14px;
    margin-bottom:14px;
  }
  .chart-legend{display:flex;gap:16px;font-size:11.5px;color:var(--muted);margin-bottom:8px}
  .legend-dot{width:8px;height:8px;border-radius:50%;display:inline-block;margin-right:5px}
  svg.spark{width:100%;height:108px;display:block}

  /* Info list */
  .info-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:10px}
  .info-box{
    background:rgba(255,255,255,.025);
    border:1px solid var(--border);
    border-radius:11px;
    padding:10px 12px;
  }
  .info-k{font-size:11px;color:var(--dim);text-transform:uppercase;letter-spacing:.5px}
  .info-v{font-size:12.5px;font-weight:600;color:#e2e8f0;margin-top:4px;word-break:break-all}

  /* Console */
  .console-shell{
    background:#050811;
    border:1px solid var(--border);
    border-radius:14px;
    overflow:hidden;
  }
  .console-chrome{
    display:flex;justify-content:space-between;align-items:center;gap:10px;flex-wrap:wrap;
    padding:10px 14px;
    background:rgba(255,255,255,.03);
    border-bottom:1px solid var(--border);
  }
  .win-dots{display:flex;gap:6px;align-items:center}
  .win-dots span{width:10px;height:10px;border-radius:50%}
  .console{
    height:460px;overflow-y:auto;padding:14px 16px;
    font-family:"Cascadia Code",Consolas,"JetBrains Mono",monospace;
    font-size:12.5px;line-height:1.6;color:#cbd5e1;
  }
  .console.mini{height:276px;font-size:12px}
  .log-line{white-space:pre-wrap;word-break:break-word;padding:1px 0}
  .log-ok{color:#4ade80}
  .log-err{color:#f87171}
  .log-warn{color:#fbbf24}
  .log-cmd{color:#38bdf8;font-weight:700}
  .log-tag{color:#c084fc}

  .row{display:flex;gap:8px;margin-top:12px}
  input,textarea{
    background:#080c17;border:1px solid var(--border);color:#fff;
    border-radius:11px;padding:10px 13px;font-size:13px;width:100%;
    outline:none;transition:border-color .15s;
  }
  input:focus,textarea:focus{border-color:rgba(255,122,24,.55)}
  textarea{height:470px;font-family:"Cascadia Code",Consolas,monospace;line-height:1.55;resize:vertical}

  .quick-cmds{display:flex;gap:6px;margin-top:10px;flex-wrap:wrap}
  .quick-chip{
    padding:4px 10px;border-radius:8px;border:1px solid var(--border);
    background:rgba(255,255,255,.03);color:var(--muted);
    font-family:Consolas,monospace;font-size:11.5px;cursor:pointer;
  }
  .quick-chip:hover{color:#fff;border-color:rgba(255,122,24,.4);background:rgba(255,122,24,.1)}

  /* Resources */
  .res-toolbar{display:flex;justify-content:space-between;align-items:center;gap:12px;margin-bottom:14px;flex-wrap:wrap}
  .filter-tabs{display:inline-flex;background:rgba(255,255,255,.04);border:1px solid var(--border);border-radius:10px;padding:3px;gap:3px}
  .filter-tab{
    padding:5px 11px;border-radius:8px;border:none;background:transparent;
    color:var(--muted);font-size:12px;font-weight:600;cursor:pointer;
  }
  .filter-tab.active{background:rgba(255,122,24,.2);color:#ffd29d}
  .res-list{display:flex;flex-direction:column;gap:6px;max-height:540px;overflow-y:auto;padding-right:4px}
  .res-item{
    display:flex;justify-content:space-between;align-items:center;
    padding:10px 14px;border-radius:12px;
    background:rgba(255,255,255,.025);border:1px solid var(--border);
    gap:12px;transition:background .15s,border-color .15s;
  }
  .res-item:hover{background:rgba(255,255,255,.045);border-color:var(--border-hi)}
  .res-left{display:flex;align-items:center;gap:10px;min-width:0}
  .res-name{font-size:13.5px;font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}

  /* Players table */
  .empty-state{
    padding:42px 20px;text-align:center;color:var(--muted);
    display:flex;flex-direction:column;align-items:center;gap:8px;
  }
  .ping-ok{color:#4ade80;font-weight:700}
  .ping-mid{color:#fbbf24;font-weight:700}
  .ping-bad{color:#f87171;font-weight:700}

  .hidden{display:none!important}

  @media (max-width:1050px){
    .kpi-grid{grid-template-columns:repeat(2,minmax(0,1fr))}
    .dash-grid{grid-template-columns:1fr}
  }
  @media (max-width:760px){
    body{flex-direction:column}
    aside{width:100%;height:auto;position:static;flex-direction:row;flex-wrap:wrap;align-items:center}
    .side-footer,.nav-group-label{display:none}
    .brand{border-bottom:none;margin-bottom:0;padding:4px}
    main{padding:16px}
  }
</style>
</head>
<body>
<aside>
  <div class="brand">
    <div class="brand-mark">DF</div>
    <div>
      <div class="brand-title">DFive Admin</div>
      <div class="brand-sub">FXServer Control</div>
    </div>
  </div>

  <div class="nav-group-label">Điều khiển</div>
  <button class="nav-btn active" data-tab="dash" onclick="showTab('dash',this)">
    <span class="nav-btn-left">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="7" height="9" rx="2"/><rect x="14" y="3" width="7" height="5" rx="2"/><rect x="14" y="12" width="7" height="9" rx="2"/><rect x="3" y="16" width="7" height="5" rx="2"/></svg>
      <span>Dashboard</span>
    </span>
  </button>
  <button class="nav-btn" data-tab="console" onclick="showTab('console',this)">
    <span class="nav-btn-left">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/></svg>
      <span>Live Console</span>
    </span>
  </button>
  <button class="nav-btn" data-tab="players" onclick="showTab('players',this)">
    <span class="nav-btn-left">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M23 21v-2a4 4 0 0 0-3-3.87"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/></svg>
      <span>Players</span>
    </span>
    <span class="nav-pill" id="navPlayers">0</span>
  </button>
  <button class="nav-btn" data-tab="resources" onclick="showTab('resources',this)">
    <span class="nav-btn-left">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16z"/></svg>
      <span>Resources</span>
    </span>
    <span class="nav-pill" id="navRes">0</span>
  </button>
  <button class="nav-btn" data-tab="cfg" onclick="showTab('cfg',this)">
    <span class="nav-btn-left">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="16" y1="13" x2="8" y2="13"/><line x1="16" y1="17" x2="8" y2="17"/></svg>
      <span>CFG Editor</span>
    </span>
  </button>

  <div class="side-footer">
    <div class="side-status-row">
      <span style="color:var(--muted);font-weight:600">Trạng thái</span>
      <span id="sideState"><span class="dot off"></span>Offline</span>
    </div>
    <div class="side-status-row">
      <span style="color:var(--dim)">Uptime</span>
      <span id="sideUptime" style="font-family:Consolas,monospace;font-size:12px;color:#cbd5e1">00:00:00</span>
    </div>
    <div class="side-status-row">
      <span style="color:var(--dim)">Port</span>
      <span id="sidePort" style="font-family:Consolas,monospace;font-size:12px;color:#cbd5e1">:30120</span>
    </div>
  </div>
</aside>

<main>
  <header class="topbar">
    <div class="title-block">
      <div class="title-row">
        <h1 id="srvName" class="srv-title">Dual Fate Roleplay • DFive</h1>
        <span id="srvBadge" class="badge off"><span class="dot off" style="margin:0"></span>OFFLINE</span>
      </div>
      <div class="meta-chips">
        <span class="chip">Port <strong id="chipPort">30120</strong></span>
        <span class="chip">OneSync <strong id="chipOnesync">ON</strong></span>
        <span class="chip">Framework <strong id="chipFw">—</strong></span>
      </div>
    </div>
    <div class="actions">
      <button class="btn primary" id="btnStart" onclick="srvAction('start')">
        <svg viewBox="0 0 24 24" fill="currentColor"><polygon points="6 4 20 12 6 20 6 4"/></svg>
        <span>Start</span>
      </button>
      <button class="btn warn" id="btnRestart" onclick="srvAction('restart')">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2"><polyline points="23 4 23 10 17 10"/><path d="M20.49 15a9 9 0 1 1-2.12-9.36L23 10"/></svg>
        <span>Restart</span>
      </button>
      <button class="btn danger" id="btnStop" onclick="srvAction('stop')">
        <svg viewBox="0 0 24 24" fill="currentColor"><rect x="5" y="5" width="14" height="14" rx="2"/></svg>
        <span>Stop</span>
      </button>
    </div>
  </header>

  <!-- DASHBOARD TAB -->
  <section id="tab-dash">
    <div class="kpi-grid">
      <div class="card kpi-card">
        <div class="kpi-top">
          <span class="kpi-label">Người chơi online</span>
          <div class="kpi-icon blue">
            <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/></svg>
          </div>
        </div>
        <div class="kpi-val" id="mPlayers">0</div>
        <div class="kpi-sub">Đang kết nối vào server</div>
      </div>

      <div class="card kpi-card">
        <div class="kpi-top">
          <span class="kpi-label">CPU Hệ thống</span>
          <div class="kpi-icon amber">
            <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="4" y="4" width="16" height="16" rx="2"/><rect x="9" y="9" width="6" height="6"/></svg>
          </div>
        </div>
        <div class="kpi-val" id="mCpu">0%</div>
        <div class="bar-track"><div id="barCpu" class="bar-fill amber" style="width:0%"></div></div>
      </div>

      <div class="card kpi-card">
        <div class="kpi-top">
          <span class="kpi-label">RAM sử dụng</span>
          <div class="kpi-icon purple">
            <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="2" y="6" width="20" height="12" rx="2"/><line x1="6" y1="10" x2="6" y2="14"/><line x1="10" y1="10" x2="10" y2="14"/><line x1="14" y1="10" x2="14" y2="14"/></svg>
          </div>
        </div>
        <div class="kpi-val" id="mRam" style="font-size:21px">0 / 0 MB</div>
        <div class="bar-track"><div id="barRam" class="bar-fill purple" style="width:0%"></div></div>
      </div>

      <div class="card kpi-card">
        <div class="kpi-top">
          <span class="kpi-label">Framework & Scripts</span>
          <div class="kpi-icon green">
            <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16z"/></svg>
          </div>
        </div>
        <div class="kpi-val" id="mFw" style="font-size:21px">—</div>
        <div class="kpi-sub" id="mResSub">0 / 0 scripts đang chạy</div>
      </div>
    </div>

    <div class="dash-grid">
      <div class="card">
        <div class="card-head">
          <div>
            <div class="card-title">Hiệu năng Thời gian thực</div>
            <div class="card-sub">Theo dõi CPU & RAM máy chủ theo chu kỳ 4 giây</div>
          </div>
          <div class="actions">
            <button class="btn sm warn" onclick="resAct('refresh','',this)">♻ Refresh Scripts</button>
          </div>
        </div>
        <div class="chart-wrap">
          <div class="chart-legend">
            <span><span class="legend-dot" style="background:#ffb347"></span>CPU (%)</span>
            <span><span class="legend-dot" style="background:#c084fc"></span>RAM (%)</span>
          </div>
          <svg id="perfChart" class="spark" viewBox="0 0 400 108" preserveAspectRatio="none"></svg>
        </div>
        <div class="info-grid">
          <div class="info-box">
            <div class="info-k">Thư mục Server (*.base)</div>
            <div class="info-v" id="infoBase">—</div>
          </div>
          <div class="info-box">
            <div class="info-k">Thời gian hoạt động</div>
            <div class="info-v" id="infoUptime">Chưa chạy</div>
          </div>
        </div>
      </div>

      <div class="card">
        <div class="card-head">
          <div>
            <div class="card-title">Nhật ký gần đây</div>
            <div class="card-sub">12 dòng log mới nhất từ FXServer</div>
          </div>
          <button class="btn sm" onclick="jumpTab('console')">Mở Console →</button>
        </div>
        <div class="console-shell">
          <div id="miniConsole" class="console mini"></div>
        </div>
      </div>
    </div>
  </section>

  <!-- LIVE CONSOLE TAB -->
  <section id="tab-console" class="hidden">
    <div class="card">
      <div class="console-shell">
        <div class="console-chrome">
          <div class="win-dots">
            <span style="background:#ef4444"></span>
            <span style="background:#f59e0b"></span>
            <span style="background:#22c55e"></span>
            <strong style="margin-left:8px;font-size:13px">FXServer Live Console</strong>
          </div>
          <div class="actions">
            <label style="display:inline-flex;align-items:center;gap:6px;font-size:12px;color:var(--muted);cursor:pointer;padding:4px 10px;border-radius:8px;background:rgba(255,255,255,.04);border:1px solid var(--border)">
              <input id="chkHideHitch" type="checkbox" checked onchange="toggleHitchFilter(this.checked)" style="width:auto" />
              <span>Ẩn spam Hitch Warning</span>
            </label>
            <button class="btn sm" onclick="clearLogs()">Xóa log</button>
          </div>
        </div>
        <div id="consoleBox" class="console"></div>
      </div>
      <div class="row">
        <input id="cmdInput" placeholder="Nhập lệnh FXServer (refresh, ensure qb-core, stop qb-core, status)..." onkeydown="if(event.key==='Enter')sendCmd()" />
        <button class="btn primary" onclick="sendCmd()">Gửi lệnh</button>
      </div>
      <div class="quick-cmds">
        <button class="quick-chip" onclick="sendRaw('refresh')">refresh</button>
        <button class="quick-chip" onclick="sendRaw('status')">status</button>
        <button class="quick-chip" onclick="sendRaw('ensure qb-core')">ensure qb-core</button>
        <button class="quick-chip" onclick="sendRaw('restart oxmysql')">restart oxmysql</button>
      </div>
    </div>
  </section>

  <!-- PLAYERS TAB -->
  <section id="tab-players" class="hidden">
    <div class="card">
      <div class="card-head">
        <div>
          <div class="card-title">Danh sách Người chơi Online</div>
          <div class="card-sub">Tự động cập nhật từ FXServer /players.json</div>
        </div>
        <button class="btn sm" onclick="refresh()">Làm mới</button>
      </div>
      <div id="playersList"></div>
    </div>
  </section>

  <!-- RESOURCES TAB -->
  <section id="tab-resources" class="hidden">
    <div class="card">
      <div class="res-toolbar">
        <div style="display:flex;align-items:center;gap:12px;flex-wrap:wrap">
          <div class="filter-tabs">
            <button class="filter-tab active" onclick="setResFilter('all',this)">Tất cả (<span id="cntAll">0</span>)</button>
            <button class="filter-tab" onclick="setResFilter('started',this)">Đang chạy (<span id="cntOn">0</span>)</button>
            <button class="filter-tab" onclick="setResFilter('stopped',this)">Đã dừng (<span id="cntOff">0</span>)</button>
          </div>
        </div>
        <div class="actions">
          <input id="resSearch" placeholder="Tìm tên script..." oninput="renderResources()" style="width:230px;padding:7px 11px" />
          <button class="btn warn sm" onclick="resAct('refresh','',this)">♻ Refresh</button>
        </div>
      </div>
      <div id="resList" class="res-list"></div>
    </div>
  </section>

  <!-- CFG EDITOR TAB -->
  <section id="tab-cfg" class="hidden">
    <div class="card">
      <div class="card-head">
        <div>
          <div class="card-title">Trình chỉnh sửa server.cfg</div>
          <div class="card-sub" id="cfgMeta">Chỉnh sửa trực tiếp file cấu hình của thư mục *.base</div>
        </div>
        <div class="actions">
          <button class="btn sm" onclick="loadCfg()">Tải lại</button>
          <button class="btn primary sm" onclick="saveCfg()">Lưu server.cfg</button>
        </div>
      </div>
      <textarea id="cfgText" spellcheck="false" oninput="updateCfgMeta()"></textarea>
    </div>
  </section>
</main>

<script>
let _lastResources = [];
let _serverRunning = false;
let _resFilter = 'all';
const _cpuHist = Array(20).fill(0);
const _ramHist = Array(20).fill(0);

function jumpTab(id){
  const btn = document.querySelector(`.nav-btn[data-tab="${id}"]`);
  if(btn) showTab(id, btn);
}
function showTab(id,el){
  document.querySelectorAll('main section').forEach(s=>s.classList.add('hidden'));
  document.getElementById('tab-'+id).classList.remove('hidden');
  document.querySelectorAll('.nav-btn').forEach(b=>b.classList.remove('active'));
  if(el) el.classList.add('active');
  if(id==='cfg') loadCfg();
  if(id==='resources') refresh();
  if(id==='console') refreshLogs();
}
function setResFilter(mode, el){
  _resFilter = mode;
  document.querySelectorAll('.filter-tab').forEach(b=>b.classList.remove('active'));
  if(el) el.classList.add('active');
  renderResources();
}
function fmtUptime(secs){
  secs = Math.max(0, Math.floor(secs || 0));
  const h = String(Math.floor(secs/3600)).padStart(2,'0');
  const m = String(Math.floor((secs%3600)/60)).padStart(2,'0');
  const s = String(secs%60).padStart(2,'0');
  return `${h}:${m}:${s}`;
}
function toast(msg, isErr){
  let el=document.getElementById('toastBox');
  if(!el){
    el=document.createElement('div');
    el.id='toastBox';
    el.style='position:fixed;bottom:22px;right:22px;background:rgba(15,20,34,.96);backdrop-filter:blur(12px);border:1px solid #22c55e;color:#fff;padding:11px 16px;border-radius:12px;font-size:13px;font-weight:600;z-index:99;max-width:420px;white-space:pre-wrap;box-shadow:0 14px 36px rgba(0,0,0,.55)';
    document.body.appendChild(el);
  }
  el.style.borderColor = isErr ? '#ef4444' : '#22c55e';
  el.textContent=msg; el.style.display='block';
  clearTimeout(window._tt); window._tt=setTimeout(()=>el.style.display='none',3500);
}
function esc(s){return String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;');}
function formatColoredLog(raw){
  const caretColors = {'1':'#f87171','2':'#4ade80','3':'#fbbf24','4':'#60a5fa','5':'#38bdf8','6':'#c084fc','7':'#f8fafc','8':'#ef4444','9':'#f472b6','0':'#cbd5e1'};
  if (/\^[0-9]/.test(raw)) {
    const parts = raw.split(/(\^[0-9])/);
    let color = null, html = '';
    for (const p of parts) {
      if (/^\^[0-9]$/.test(p)) { color = caretColors[p[1]] || null; }
      else if (p) { html += color ? `<span style="color:${color}">${esc(p)}</span>` : esc(p); }
    }
    return `<div class="log-line">${html}</div>`;
  }
  const low = raw.toLowerCase();
  let cls = 'log-line';
  if (raw.startsWith('> ')) cls += ' log-cmd';
  else if (low.includes('started resource') || raw.includes('▶') || low.includes('đã start') || low.includes('successfully') || low.includes('database connected')) cls += ' log-ok';
  else if (low.includes('stopped resource') || raw.includes('⏹') || low.includes('đã stop') || low.includes('script error') || low.includes('[err]') || low.includes('error') || low.includes('failed') || low.includes("couldn't start")) cls += ' log-err';
  else if (low.includes('warn') || raw.includes('🔄') || raw.includes('♻') || low.includes('restarting') || low.includes('refresh')) cls += ' log-warn';
  else if (raw.startsWith('[DFive Admin]') || raw.includes('[citizen-server-impl]')) cls += ' log-cmd';
  else if (raw.includes('[script:') || raw.includes('[c-scripting-core]')) cls += ' log-tag';
  return `<div class="${cls}">${esc(raw)}</div>`;
}
function renderSparkChart(){
  const svg = document.getElementById('perfChart');
  if(!svg) return;
  const w = 400, h = 108, pad = 6;
  const toPts = arr => arr.map((v,i)=>{
    const x = (i/(arr.length-1))*w;
    const y = h - pad - (Math.min(100,Math.max(0,v))/100)*(h-pad*2);
    return `${x.toFixed(1)},${y.toFixed(1)}`;
  }).join(' ');
  const cpuPts = toPts(_cpuHist);
  const ramPts = toPts(_ramHist);
  svg.innerHTML = `
    <defs>
      <linearGradient id="gCpu" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="#ffb347" stop-opacity=".32"/><stop offset="100%" stop-color="#ffb347" stop-opacity="0"/></linearGradient>
      <linearGradient id="gRam" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="#c084fc" stop-opacity=".28"/><stop offset="100%" stop-color="#c084fc" stop-opacity="0"/></linearGradient>
    </defs>
    <line x1="0" y1="${h*0.25}" x2="${w}" y2="${h*0.25}" stroke="rgba(255,255,255,.05)" />
    <line x1="0" y1="${h*0.5}" x2="${w}" y2="${h*0.5}" stroke="rgba(255,255,255,.05)" />
    <line x1="0" y1="${h*0.75}" x2="${w}" y2="${h*0.75}" stroke="rgba(255,255,255,.05)" />
    <polygon points="0,${h} ${ramPts} ${w},${h}" fill="url(#gRam)"/>
    <polyline points="${ramPts}" fill="none" stroke="#c084fc" stroke-width="2" stroke-linejoin="round"/>
    <polygon points="0,${h} ${cpuPts} ${w},${h}" fill="url(#gCpu)"/>
    <polyline points="${cpuPts}" fill="none" stroke="#ffb347" stroke-width="2.2" stroke-linejoin="round"/>
  `;
}
async function srvAction(act){
  const r=await fetch('/api/server/'+act,{method:'POST'}).then(x=>x.json());
  toast(r.message, !r.ok); await refresh(); await refreshLogs();
}
async function sendRaw(cmd){
  const r=await fetch('/api/console',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({command:cmd})}).then(x=>x.json());
  toast(r.message||('Đã gửi: '+cmd), !r.ok); await refreshLogs(); await refresh();
}
async function sendCmd(){
  const inp=document.getElementById('cmdInput');
  if(!inp.value.trim())return;
  await sendRaw(inp.value); inp.value='';
}
async function resAct(action,resource,btn){
  if(btn) btn.disabled = true;
  try{
    const r=await fetch('/api/resources/action',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({action,resource})}).then(x=>x.json());
    toast(r.message||('Đã thực thi: '+action+' '+resource), !r.ok);
    await refresh();
    await refreshLogs();
  }catch(e){
    toast('Lỗi kết nối: '+e, true);
  }finally{
    if(btn) btn.disabled = false;
  }
}
function renderResources(){
  const q = (document.getElementById('resSearch')?.value || '').trim().toLowerCase();
  const rl = document.getElementById('resList');
  const startedCount = _lastResources.filter(x=>x.state==='started'||x.state==='starting').length;
  const stoppedCount = _lastResources.length - startedCount;
  document.getElementById('cntAll').textContent = _lastResources.length;
  document.getElementById('cntOn').textContent = startedCount;
  document.getElementById('cntOff').textContent = stoppedCount;
  document.getElementById('navRes').textContent = _lastResources.length;
  document.getElementById('mResSub').textContent = `${startedCount} / ${_lastResources.length} scripts đang chạy`;

  let list = _lastResources;
  if (_resFilter === 'started') list = list.filter(x=>x.state==='started'||x.state==='starting');
  else if (_resFilter === 'stopped') list = list.filter(x=>x.state!=='started'&&x.state!=='starting');
  if (q) list = list.filter(x=>x.name.toLowerCase().includes(q));

  if(!list.length){
    rl.innerHTML = '<div class="empty-state"><strong>Không có resource nào khớp bộ lọc.</strong></div>';
    return;
  }
  rl.innerHTML = list.map(item => {
    const isStarted = item.state === 'started' || item.state === 'starting';
    const badgeCls = isStarted ? 'on' : (item.state === 'missing' ? 'warn' : 'off');
    const safeName = item.name.replace(/'/g, "\\'");
    const btns = isStarted
      ? `<button class="btn sm warn" ${!_serverRunning?'disabled':''} onclick="resAct('restart','${safeName}',this)">Restart</button>
         <button class="btn sm danger" ${!_serverRunning?'disabled':''} onclick="resAct('stop','${safeName}',this)">Stop</button>`
      : `<button class="btn sm success" ${!_serverRunning?'disabled':''} onclick="resAct('start','${safeName}',this)">Start</button>`;
    return `<div class="res-item">
      <div class="res-left">
        <span class="badge ${badgeCls}">${esc(item.state)}</span>
        <span class="res-name">${esc(item.name)}</span>
      </div>
      <div class="actions">${btns}</div>
    </div>`;
  }).join('');
}
function updateCfgMeta(){
  const txt = document.getElementById('cfgText').value || '';
  const lines = txt ? txt.split('\n').length : 0;
  document.getElementById('cfgMeta').textContent = `server.cfg • ${lines} dòng • ${txt.length} ký tự`;
}
async function loadCfg(){
  const d=await fetch('/api/cfg').then(x=>x.json());
  document.getElementById('cfgText').value=d.content||'';
  updateCfgMeta();
}
async function saveCfg(){
  const content=document.getElementById('cfgText').value;
  const r=await fetch('/api/cfg',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({content})}).then(x=>x.json());
  toast(r.message, !r.ok);
}
async function clearLogs(){
  const r=await fetch('/api/logs/clear',{method:'POST'}).then(x=>x.json());
  toast(r.message, !r.ok); await refreshLogs();
}
async function toggleHitchFilter(hide){
  const r=await fetch('/api/logs/hitch-filter',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({hide_hitch:hide})}).then(x=>x.json());
  toast(r.message, !r.ok);
}
async function refreshLogs(){
  try{
    const logs=await fetch('/api/logs').then(x=>x.json());
    const box=document.getElementById('consoleBox');
    const nearBottom = box.scrollHeight - box.scrollTop - box.clientHeight < 60;
    box.innerHTML=logs.length ? logs.map(formatColoredLog).join('') : '<div style="color:var(--dim)">Chưa có dòng log nào — bấm Start để khởi chạy FXServer.</div>';
    if(nearBottom) box.scrollTop=box.scrollHeight;

    const mini=document.getElementById('miniConsole');
    if(mini){
      const recent = logs.slice(-12);
      mini.innerHTML = recent.length ? recent.map(formatColoredLog).join('') : '<div style="color:var(--dim)">Chưa có hoạt động gần đây.</div>';
      mini.scrollTop = mini.scrollHeight;
    }
  }catch(e){}
}
async function refresh(){
  try{
    const d=await fetch('/api/status').then(x=>x.json());
    _serverRunning = !!d.status.running;
    const chk = document.getElementById('chkHideHitch');
    if (chk && typeof d.hideHitch === 'boolean') chk.checked = d.hideHitch;

    document.getElementById('srvName').textContent=d.serverName || 'Dual Fate Roleplay • DFive';
    const badge=document.getElementById('srvBadge');
    badge.className='badge '+(_serverRunning?'on':'off');
    badge.innerHTML=`<span class="dot ${_serverRunning?'on':'off'}" style="margin:0"></span>${_serverRunning?'ONLINE':'OFFLINE'}`;

    document.getElementById('sideState').innerHTML=`<span class="dot ${_serverRunning?'on':'off'}"></span>${_serverRunning?'Online':'Offline'}`;
    const up = _serverRunning ? fmtUptime(d.metrics.uptimeSecs) : '00:00:00';
    document.getElementById('sideUptime').textContent = up;
    document.getElementById('infoUptime').textContent = _serverRunning ? up : 'Chưa chạy';
    document.getElementById('sidePort').textContent = ':' + (d.serverPort || 30120);
    document.getElementById('chipPort').textContent = d.serverPort || 30120;
    document.getElementById('chipOnesync').textContent = (d.onesync || 'on').toUpperCase();
    document.getElementById('chipFw').textContent = d.status.detectedFramework || 'Chưa cài';
    document.getElementById('infoBase').textContent = d.activeBasePath || '—';

    document.getElementById('btnStart').disabled = _serverRunning;
    document.getElementById('btnStop').disabled = !_serverRunning;

    const cpu = Number(d.metrics.cpuPercent || 0);
    const ramUsed = Number(d.metrics.ramUsedMb || 0);
    const ramTotal = Math.max(1, Number(d.metrics.ramTotalMb || 1));
    const ramPct = Math.min(100, (ramUsed / ramTotal) * 100);

    document.getElementById('mPlayers').textContent=d.playersCount || 0;
    document.getElementById('navPlayers').textContent=d.playersCount || 0;
    document.getElementById('mCpu').textContent=cpu.toFixed(1)+'%';
    document.getElementById('barCpu').style.width=Math.min(100,cpu).toFixed(1)+'%';
    document.getElementById('mRam').textContent=`${ramUsed} / ${ramTotal} MB`;
    document.getElementById('barRam').style.width=ramPct.toFixed(1)+'%';
    document.getElementById('mFw').textContent=d.status.detectedFramework||'Chưa cài';

    _cpuHist.push(cpu); if(_cpuHist.length>20) _cpuHist.shift();
    _ramHist.push(ramPct); if(_ramHist.length>20) _ramHist.shift();
    renderSparkChart();

    const pl=document.getElementById('playersList');
    if (d.players && d.players.length) {
      pl.innerHTML = d.players.map(p=>{
        const pCls = p.ping < 80 ? 'ping-ok' : (p.ping < 160 ? 'ping-mid' : 'ping-bad');
        return `<div class="res-item">
          <div class="res-left">
            <span class="badge on">#${p.id}</span>
            <span class="res-name">${esc(p.name)}</span>
          </div>
          <div class="actions">
            <span class="${pCls}">${p.ping} ms</span>
            <button class="btn sm danger" onclick="sendRaw('clientkick ${p.id} Kicked by DFive Admin')">Kick</button>
          </div>
        </div>`;
      }).join('');
    } else {
      pl.innerHTML = '<div class="empty-state"><strong>Chưa có người chơi online</strong><span>Khi người chơi vào server, danh sách và ping sẽ hiển thị tại đây.</span></div>';
    }

    _lastResources = d.status.resources || (d.status.installedResources||[]).map(n=>({name:n,state:'stopped'}));
    renderResources();
  }catch(e){}
}
renderSparkChart();
refresh(); refreshLogs();
setInterval(()=>{refresh();refreshLogs();},4000);
</script>
</body>
</html>
"##;

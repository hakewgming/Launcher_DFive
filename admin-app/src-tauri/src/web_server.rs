use crate::admin_config::read_admin_config_sync;
use crate::fxserver::{
    build_status_info, collect_system_metrics, fetch_live_players_internal,
    spawn_fxserver_internal, FxServerState,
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
    action: String, // "ensure" | "stop" | "restart"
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

async fn api_status(State(st): State<WebAppState>) -> Json<serde_json::Value> {
    let cfg = read_admin_config_sync();
    let data_dir = cfg.effective_data_dir();
    let status = build_status_info(&st.fx, &cfg.fx_server_path, &data_dir);
    let metrics = collect_system_metrics(&st.fx);
    let players = fetch_live_players_internal(cfg.server_port).await;
    Json(serde_json::json!({
        "serverName": cfg.server_name,
        "serverPort": cfg.server_port,
        "webPort": cfg.web_port,
        "onesync": cfg.onesync,
        "activeBasePath": data_dir,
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

async fn api_console(
    State(st): State<WebAppState>,
    Json(body): Json<ConsoleCmdBody>,
) -> Json<ApiMsg> {
    match st.fx.send_command(&body.command) {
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
    let cmd = format!("{} {}", body.action.trim(), body.resource.trim());
    match st.fx.send_command(&cmd) {
        Ok(reply) => Json(ApiMsg {
            ok: true,
            message: if reply.is_empty() {
                format!("Đã thực thi: {cmd}")
            } else {
                reply
            },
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

const DFIVE_ADMIN_WEB_HTML: &str = r#"<!doctype html>
<html lang="vi">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width,initial-scale=1" />
<title>DFive Admin — FXServer Web Dashboard</title>
<style>
  :root{--bg:#090c14;--card:#111624;--border:rgba(255,255,255,.1);--accent:#ff7a18;--green:#22c55e;--red:#ef4444;--text:#f8fafc;--muted:#94a3b8}
  *{box-sizing:border-box;margin:0;padding:0}
  body{font-family:system-ui,-apple-system,Segoe UI,sans-serif;background:var(--bg);color:var(--text);display:flex;min-height:100vh}
  aside{width:230px;background:#0d111d;border-right:1px solid var(--border);padding:20px 14px;display:flex;flex-direction:column;gap:6px}
  .brand{font-size:18px;font-weight:800;padding:8px 10px 18px;border-bottom:1px solid var(--border);margin-bottom:8px;color:#ffb347}
  .nav-btn{padding:10px 12px;border-radius:10px;border:none;background:transparent;color:var(--muted);text-align:left;font-size:14px;font-weight:600;cursor:pointer}
  .nav-btn:hover,.nav-btn.active{background:rgba(255,122,24,.16);color:#fff}
  main{flex:1;padding:24px;display:flex;flex-direction:column;gap:18px;max-width:1200px}
  .top{display:flex;justify-content:space-between;align-items:center;gap:12px;flex-wrap:wrap}
  .actions{display:flex;gap:8px}
  button.btn{padding:9px 16px;border-radius:10px;border:1px solid var(--border);background:var(--card);color:#fff;font-weight:600;cursor:pointer}
  button.btn.primary{background:linear-gradient(135deg,#ff7a18,#ff9924);color:#0b0d13;border:none}
  button.btn.danger{background:rgba(239,68,68,.2);border-color:rgba(239,68,68,.4);color:#fecaca}
  .grid{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:14px}
  .card{background:var(--card);border:1px solid var(--border);border-radius:14px;padding:16px}
  .metric-label{font-size:12px;color:var(--muted)}
  .metric-val{font-size:24px;font-weight:800;margin-top:6px}
  .console{height:380px;overflow-y:auto;background:#05070d;border:1px solid var(--border);border-radius:12px;padding:14px;font-family:Consolas,monospace;font-size:12.5px;line-height:1.5;color:#cbd5e1}
  .row{display:flex;gap:8px;margin-top:10px}
  input,textarea{background:#0b0f1b;border:1px solid var(--border);color:#fff;border-radius:10px;padding:10px 12px;font-size:13px;width:100%}
  textarea{height:420px;font-family:Consolas,monospace}
  .res-item{display:flex;justify-content:space-between;align-items:center;padding:10px 12px;border-bottom:1px solid var(--border)}
  .badge{padding:3px 9px;border-radius:999px;font-size:11px;font-weight:700}
  .badge.on{background:rgba(34,197,94,.2);color:#86efac}
  .badge.off{background:rgba(239,68,68,.2);color:#fca5a5}
  .hidden{display:none}
</style>
</head>
<body>
<aside>
  <div class="brand">DFive Admin</div>
  <button class="nav-btn active" onclick="showTab('dash',this)">Dashboard</button>
  <button class="nav-btn" onclick="showTab('console',this)">Live Console</button>
  <button class="nav-btn" onclick="showTab('players',this)">Players</button>
  <button class="nav-btn" onclick="showTab('resources',this)">Resources</button>
  <button class="nav-btn" onclick="showTab('cfg',this)">CFG Editor</button>
</aside>
<main>
  <div class="top">
    <div>
      <h1 id="srvName" style="font-size:22px">Dual Fate Roleplay • DFive</h1>
      <span id="srvBadge" class="badge off">OFFLINE</span>
    </div>
    <div class="actions">
      <button class="btn primary" onclick="srvAction('start')">Start</button>
      <button class="btn" onclick="srvAction('restart')">Restart</button>
      <button class="btn danger" onclick="srvAction('stop')">Stop</button>
    </div>
  </div>

  <section id="tab-dash">
    <div class="grid">
      <div class="card"><div class="metric-label">Người chơi online</div><div class="metric-val" id="mPlayers">0</div></div>
      <div class="card"><div class="metric-label">CPU Hệ thống</div><div class="metric-val" id="mCpu">0%</div></div>
      <div class="card"><div class="metric-label">RAM sử dụng</div><div class="metric-val" id="mRam">0 MB</div></div>
      <div class="card"><div class="metric-label">Framework</div><div class="metric-val" id="mFw" style="font-size:18px">—</div></div>
    </div>
  </section>

  <section id="tab-console" class="hidden">
    <div class="card">
      <div id="consoleBox" class="console"></div>
      <div class="row">
        <input id="cmdInput" placeholder="Nhập lệnh FXServer (refresh, ensure qb-core, status)..." onkeydown="if(event.key==='Enter')sendCmd()" />
        <button class="btn primary" onclick="sendCmd()">Gửi</button>
      </div>
    </div>
  </section>

  <section id="tab-players" class="hidden">
    <div class="card" id="playersList">Chưa có người chơi online.</div>
  </section>

  <section id="tab-resources" class="hidden">
    <div class="card">
      <div style="display:flex;justify-content:space-between;margin-bottom:10px">
        <strong>Danh sách Resources</strong>
        <button class="btn" onclick="sendRaw('refresh')">Refresh</button>
      </div>
      <div id="resList"></div>
    </div>
  </section>

  <section id="tab-cfg" class="hidden">
    <div class="card">
      <textarea id="cfgText"></textarea>
      <div class="row" style="justify-content:flex-end">
        <button class="btn primary" onclick="saveCfg()">Lưu server.cfg</button>
      </div>
    </div>
  </section>
</main>
<script>
function showTab(id,el){
  document.querySelectorAll('main section').forEach(s=>s.classList.add('hidden'));
  document.getElementById('tab-'+id).classList.remove('hidden');
  document.querySelectorAll('.nav-btn').forEach(b=>b.classList.remove('active'));
  el.classList.add('active');
  if(id==='cfg') loadCfg();
}
function toast(msg){
  let el=document.getElementById('toastBox');
  if(!el){el=document.createElement('div');el.id='toastBox';el.style='position:fixed;bottom:20px;right:20px;background:#161d2f;border:1px solid #ff7a18;color:#fff;padding:10px 16px;border-radius:10px;font-size:13px;z-index:99;max-width:420px;white-space:pre-wrap;box-shadow:0 10px 30px rgba(0,0,0,.5)';document.body.appendChild(el);}
  el.textContent=msg; el.style.display='block';
  clearTimeout(window._tt); window._tt=setTimeout(()=>el.style.display='none',3500);
}
async function srvAction(act){
  const r=await fetch('/api/server/'+act,{method:'POST'}).then(x=>x.json());
  toast(r.message); refresh();
}
async function sendRaw(cmd){
  const r=await fetch('/api/console',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({command:cmd})}).then(x=>x.json());
  toast(r.message||('Đã gửi: '+cmd)); refreshLogs(); refresh();
}
async function sendCmd(){
  const inp=document.getElementById('cmdInput');
  if(!inp.value.trim())return;
  await sendRaw(inp.value); inp.value='';
}
async function resAct(action,resource){
  const r=await fetch('/api/resources/action',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({action,resource})}).then(x=>x.json());
  toast(r.message||('Đã thực thi: '+action+' '+resource)); refreshLogs();
}
async function loadCfg(){
  const d=await fetch('/api/cfg').then(x=>x.json());
  document.getElementById('cfgText').value=d.content||'';
}
async function saveCfg(){
  const content=document.getElementById('cfgText').value;
  const r=await fetch('/api/cfg',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({content})}).then(x=>x.json());
  alert(r.message);
}
async function refreshLogs(){
  const logs=await fetch('/api/logs').then(x=>x.json());
  const box=document.getElementById('consoleBox');
  box.innerHTML=logs.map(l=>`<div>${l.replace(/</g,'&lt;')}</div>`).join('');
  box.scrollTop=box.scrollHeight;
}
async function refresh(){
  try{
    const d=await fetch('/api/status').then(x=>x.json());
    document.getElementById('srvName').textContent=d.serverName;
    const badge=document.getElementById('srvBadge');
    badge.textContent=d.status.running?'ONLINE':'OFFLINE';
    badge.className='badge '+(d.status.running?'on':'off');
    document.getElementById('mPlayers').textContent=d.playersCount;
    document.getElementById('mCpu').textContent=d.metrics.cpuPercent.toFixed(1)+'%';
    document.getElementById('mRam').textContent=d.metrics.ramUsedMb+' / '+d.metrics.ramTotalMb+' MB';
    document.getElementById('mFw').textContent=d.status.detectedFramework||'Chưa cài';
    const pl=document.getElementById('playersList');
    pl.innerHTML=d.players.length?d.players.map(p=>`<div class="res-item"><span>#${p.id} ${p.name}</span><span>${p.ping}ms</span></div>`).join(''):'Chưa có người chơi online.';
    const rl=document.getElementById('resList');
    rl.innerHTML=(d.status.installedResources||[]).map(r=>`<div class="res-item"><span>${r}</span><div class="actions"><button class="btn" onclick="resAct('ensure','${r.split('/').pop()}')">Start</button><button class="btn" onclick="resAct('restart','${r.split('/').pop()}')">Restart</button><button class="btn danger" onclick="resAct('stop','${r.split('/').pop()}')">Stop</button></div></div>`).join('');
  }catch(e){}
}
refresh(); refreshLogs();
setInterval(()=>{refresh();refreshLogs();},2500);
</script>
</body>
</html>
"#;

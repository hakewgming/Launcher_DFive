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

const DFIVE_ADMIN_WEB_HTML: &str = r#"<!doctype html>
<html lang="vi">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width,initial-scale=1" />
<title>DFive Admin — FXServer Web Dashboard</title>
<style>
  :root{--bg:#090c14;--card:#111624;--border:rgba(255,255,255,.1);--accent:#ff7a18;--green:#22c55e;--red:#ef4444;--yellow:#f59e0b;--text:#f8fafc;--muted:#94a3b8}
  *{box-sizing:border-box;margin:0;padding:0}
  body{font-family:system-ui,-apple-system,Segoe UI,sans-serif;background:var(--bg);color:var(--text);display:flex;min-height:100vh}
  aside{width:230px;background:#0d111d;border-right:1px solid var(--border);padding:20px 14px;display:flex;flex-direction:column;gap:6px}
  .brand{font-size:18px;font-weight:800;padding:8px 10px 18px;border-bottom:1px solid var(--border);margin-bottom:8px;color:#ffb347}
  .nav-btn{padding:10px 12px;border-radius:10px;border:none;background:transparent;color:var(--muted);text-align:left;font-size:14px;font-weight:600;cursor:pointer}
  .nav-btn:hover,.nav-btn.active{background:rgba(255,122,24,.16);color:#fff}
  main{flex:1;padding:24px;display:flex;flex-direction:column;gap:18px;max-width:1200px}
  .top{display:flex;justify-content:space-between;align-items:center;gap:12px;flex-wrap:wrap}
  .actions{display:flex;gap:8px;align-items:center}
  button.btn{padding:8px 14px;border-radius:10px;border:1px solid var(--border);background:var(--card);color:#fff;font-weight:600;font-size:13px;cursor:pointer;transition:opacity .15s}
  button.btn:disabled{opacity:.45;cursor:not-allowed}
  button.btn.primary{background:linear-gradient(135deg,#ff7a18,#ff9924);color:#0b0d13;border:none}
  button.btn.success{background:rgba(34,197,94,.2);border-color:rgba(34,197,94,.45);color:#86efac}
  button.btn.warn{background:rgba(245,158,11,.2);border-color:rgba(245,158,11,.45);color:#fde68a}
  button.btn.danger{background:rgba(239,68,68,.2);border-color:rgba(239,68,68,.45);color:#fecaca}
  .grid{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:14px}
  .card{background:var(--card);border:1px solid var(--border);border-radius:14px;padding:16px}
  .metric-label{font-size:12px;color:var(--muted)}
  .metric-val{font-size:24px;font-weight:800;margin-top:6px}
  .console{height:420px;overflow-y:auto;background:#05070d;border:1px solid var(--border);border-radius:12px;padding:14px;font-family:Consolas,monospace;font-size:12.5px;line-height:1.55;color:#cbd5e1}
  .log-line{white-space:pre-wrap;word-break:break-word;padding:1px 0}
  .log-ok{color:#4ade80}
  .log-err{color:#f87171}
  .log-warn{color:#fbbf24}
  .log-cmd{color:#38bdf8;font-weight:700}
  .log-tag{color:#c084fc}
  .row{display:flex;gap:8px;margin-top:10px}
  input,textarea{background:#0b0f1b;border:1px solid var(--border);color:#fff;border-radius:10px;padding:10px 12px;font-size:13px;width:100%}
  textarea{height:420px;font-family:Consolas,monospace}
  .res-toolbar{display:flex;justify-content:space-between;align-items:center;gap:10px;margin-bottom:12px;flex-wrap:wrap}
  .res-item{display:flex;justify-content:space-between;align-items:center;padding:10px 12px;border-bottom:1px solid var(--border);gap:12px}
  .res-left{display:flex;align-items:center;gap:10px}
  .badge{padding:3px 9px;border-radius:999px;font-size:11px;font-weight:700;text-transform:uppercase}
  .badge.on{background:rgba(34,197,94,.2);color:#86efac}
  .badge.off{background:rgba(239,68,68,.2);color:#fca5a5}
  .badge.warn{background:rgba(245,158,11,.2);color:#fde68a}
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
      <div class="res-toolbar">
        <strong>Live Console</strong>
        <div class="actions">
          <label style="display:inline-flex;align-items:center;gap:6px;font-size:12.5px;color:var(--muted);cursor:pointer">
            <input id="chkHideHitch" type="checkbox" checked onchange="toggleHitchFilter(this.checked)" style="width:auto" />
            <span>Ẩn spam Hitch Warning</span>
          </label>
          <button class="btn" onclick="clearLogs()">Xóa log</button>
        </div>
      </div>
      <div id="consoleBox" class="console"></div>
      <div class="row">
        <input id="cmdInput" placeholder="Nhập lệnh FXServer (refresh, ensure qb-core, stop qb-core, status)..." onkeydown="if(event.key==='Enter')sendCmd()" />
        <button class="btn primary" onclick="sendCmd()">Gửi</button>
      </div>
    </div>
  </section>

  <section id="tab-players" class="hidden">
    <div class="card" id="playersList">Chưa có người chơi online.</div>
  </section>

  <section id="tab-resources" class="hidden">
    <div class="card">
      <div class="res-toolbar">
        <div>
          <strong>Danh sách Resources / Scripts</strong>
          <span id="resSummary" style="margin-left:10px;font-size:12px;color:var(--muted)"></span>
        </div>
        <div class="actions">
          <input id="resSearch" placeholder="Tìm tên script..." oninput="renderResources()" style="width:220px;padding:7px 10px" />
          <button class="btn warn" onclick="resAct('refresh','',this)">♻ Refresh</button>
        </div>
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
let _lastResources = [];
let _serverRunning = false;

function showTab(id,el){
  document.querySelectorAll('main section').forEach(s=>s.classList.add('hidden'));
  document.getElementById('tab-'+id).classList.remove('hidden');
  document.querySelectorAll('.nav-btn').forEach(b=>b.classList.remove('active'));
  el.classList.add('active');
  if(id==='cfg') loadCfg();
  if(id==='resources') refresh();
  if(id==='console') refreshLogs();
}
function toast(msg, isErr){
  let el=document.getElementById('toastBox');
  if(!el){el=document.createElement('div');el.id='toastBox';el.style='position:fixed;bottom:20px;right:20px;background:#161d2f;border:1px solid #ff7a18;color:#fff;padding:10px 16px;border-radius:10px;font-size:13px;z-index:99;max-width:420px;white-space:pre-wrap;box-shadow:0 10px 30px rgba(0,0,0,.5)';document.body.appendChild(el);}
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
  const sum = document.getElementById('resSummary');
  const startedCount = _lastResources.filter(x=>x.state==='started').length;
  const stoppedCount = _lastResources.length - startedCount;
  if(sum) sum.textContent = `Tổng: ${_lastResources.length} • Đang chạy: ${startedCount} • Đã dừng: ${stoppedCount}`;
  const filtered = q ? _lastResources.filter(x=>x.name.toLowerCase().includes(q)) : _lastResources;
  if(!filtered.length){
    rl.innerHTML = '<div style="padding:14px;color:var(--muted)">Không có resource nào khớp.</div>';
    return;
  }
  rl.innerHTML = filtered.map(item => {
    const isStarted = item.state === 'started' || item.state === 'starting';
    const badgeCls = isStarted ? 'on' : (item.state === 'missing' ? 'warn' : 'off');
    const safeName = item.name.replace(/'/g, "\\'");
    const btns = isStarted
      ? `<button class="btn warn" ${!_serverRunning?'disabled':''} onclick="resAct('restart','${safeName}',this)">Restart</button>
         <button class="btn danger" ${!_serverRunning?'disabled':''} onclick="resAct('stop','${safeName}',this)">Stop</button>`
      : `<button class="btn success" ${!_serverRunning?'disabled':''} onclick="resAct('start','${safeName}',this)">Start</button>`;
    return `<div class="res-item">
      <div class="res-left">
        <span class="badge ${badgeCls}">${esc(item.state)}</span>
        <strong>${esc(item.name)}</strong>
      </div>
      <div class="actions">${btns}</div>
    </div>`;
  }).join('');
}
async function loadCfg(){
  const d=await fetch('/api/cfg').then(x=>x.json());
  document.getElementById('cfgText').value=d.content||'';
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
  const logs=await fetch('/api/logs').then(x=>x.json());
  const box=document.getElementById('consoleBox');
  const nearBottom = box.scrollHeight - box.scrollTop - box.clientHeight < 60;
  box.innerHTML=logs.map(formatColoredLog).join('');
  if(nearBottom) box.scrollTop=box.scrollHeight;
}
async function refresh(){
  try{
    const d=await fetch('/api/status').then(x=>x.json());
    _serverRunning = !!d.status.running;
    const chk = document.getElementById('chkHideHitch');
    if (chk && typeof d.hideHitch === 'boolean') chk.checked = d.hideHitch;
    document.getElementById('srvName').textContent=d.serverName;
    const badge=document.getElementById('srvBadge');
    badge.textContent=_serverRunning?'ONLINE':'OFFLINE';
    badge.className='badge '+(_serverRunning?'on':'off');
    document.getElementById('mPlayers').textContent=d.playersCount;
    document.getElementById('mCpu').textContent=d.metrics.cpuPercent.toFixed(1)+'%';
    document.getElementById('mRam').textContent=d.metrics.ramUsedMb+' / '+d.metrics.ramTotalMb+' MB';
    document.getElementById('mFw').textContent=d.status.detectedFramework||'Chưa cài';
    const pl=document.getElementById('playersList');
    pl.innerHTML=d.players.length?d.players.map(p=>`<div class="res-item"><span>#${p.id} ${esc(p.name)}</span><span>${p.ping}ms</span></div>`).join(''):'Chưa có người chơi online.';
    _lastResources = d.status.resources || (d.status.installedResources||[]).map(n=>({name:n,state:'stopped'}));
    renderResources();
  }catch(e){}
}
refresh(); refreshLogs();
setInterval(()=>{refresh();refreshLogs();},4000);
</script>
</body>
</html>
"#;

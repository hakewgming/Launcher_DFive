use crate::admin_config::read_admin_config_sync;
use crate::auth_db;
use crate::fxserver::{
    build_status_info, collect_system_metrics, execute_resource_action_internal,
    fetch_live_players_internal, spawn_fxserver_internal, FxServerState,
};
use crate::launcher_cms::{
    publish_cms_to_github, read_launcher_cms_sync, read_media_file, reset_launcher_cms_sync,
    save_launcher_cms_sync, save_media_base64, LauncherCmsConfig,
};
use axum::{
    extract::{ConnectInfo, DefaultBodyLimit, Path as AxumPath, Query, Request, State},
    http::{header, HeaderMap, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use tower_http::cors::CorsLayer;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AntiCheatReportItem {
    id: u64,
    timestamp: u64,
    username: String,
    ip: String,
    level: String,
    category: String,
    message: String,
}

#[derive(Clone)]
struct WebAppState {
    fx: FxServerState,
    ac_reports: Arc<Mutex<Vec<AntiCheatReportItem>>>,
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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MediaUploadBody {
    filename: String,
    data_base64: String,
}

async fn api_public_launcher_content() -> Json<LauncherCmsConfig> {
    Json(read_launcher_cms_sync())
}

async fn api_public_media(AxumPath(filename): AxumPath<String>) -> impl IntoResponse {
    match read_media_file(&filename) {
        Some((bytes, mime)) => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, mime),
                (header::CACHE_CONTROL, "public, max-age=86400"),
            ],
            bytes,
        )
            .into_response(),
        None => (StatusCode::NOT_FOUND, "Not found").into_response(),
    }
}

async fn api_save_launcher_cms(Json(body): Json<LauncherCmsConfig>) -> Json<serde_json::Value> {
    let saved = match save_launcher_cms_sync(body) {
        Ok(s) => s,
        Err(e) => {
            return Json(serde_json::json!({
                "ok": false,
                "message": e,
            }))
        }
    };

    // Automatically push to GitHub public/launcher-cms.json if GitHub Token is configured
    let admin_cfg = read_admin_config_sync();
    let tok = admin_cfg.github_token.trim().to_string();
    if !tok.is_empty() {
        match publish_cms_to_github(&saved, "hakewgming/Launcher_DFive", &tok).await {
            Ok(published) => Json(serde_json::json!({
                "ok": true,
                "publishedToGithub": true,
                "message": "Đã lưu & đồng bộ ra toàn bộ Public DFive Launcher (GitHub) thành công!",
                "cms": published,
            })),
            Err(e) => Json(serde_json::json!({
                "ok": true,
                "publishedToGithub": false,
                "message": format!("Đã lưu trên VPS, nhưng đồng bộ GitHub thất bại: {e}"),
                "cms": saved,
            })),
        }
    } else {
        Json(serde_json::json!({
            "ok": true,
            "publishedToGithub": false,
            "message": "Đã lưu trên VPS! (Nhập GitHub Token vào tab 'Bảo mật' của DFive FXServer Manager để tự đẩy IP & ảnh ra mọi máy người chơi).",
            "cms": saved,
        }))
    }
}

async fn api_reset_launcher_cms() -> Json<serde_json::Value> {
    match reset_launcher_cms_sync() {
        Ok(saved) => Json(serde_json::json!({
            "ok": true,
            "message": "Đã khôi phục mặc định Launcher CMS!",
            "cms": saved,
        })),
        Err(e) => Json(serde_json::json!({
            "ok": false,
            "message": e,
        })),
    }
}

async fn api_upload_launcher_media(Json(body): Json<MediaUploadBody>) -> Json<serde_json::Value> {
    match save_media_base64(&body.filename, &body.data_base64) {
        Ok(url) => Json(serde_json::json!({
            "ok": true,
            "url": url,
            "message": "Đã tải ảnh lên DFive Admin thành công!",
        })),
        Err(e) => Json(serde_json::json!({
            "ok": false,
            "message": e,
        })),
    }
}

fn extract_bearer(headers: &HeaderMap) -> String {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer ").or_else(|| s.strip_prefix("bearer ")))
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

fn extract_client_ip(addr: SocketAddr, headers: &HeaderMap) -> String {
    if let Some(xff) = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
    {
        return xff.to_string();
    }
    addr.ip().to_string()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuthRegisterBody {
    username: String,
    password: String,
    #[serde(default)]
    email: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuthLoginBody {
    username: String,
    password: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuthChangePasswordBody {
    old_password: String,
    new_password: String,
}

#[derive(Deserialize)]
struct AdminAccountsQuery {
    q: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AdminBanBody {
    account_id: u64,
    banned: bool,
    #[serde(default)]
    reason: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AdminResetPwBody {
    account_id: u64,
    new_password: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AdminDeleteAccountBody {
    account_id: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AdminRequireLauncherBody {
    enabled: bool,
}

async fn api_public_auth_register(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(body): Json<AuthRegisterBody>,
) -> Json<serde_json::Value> {
    let ip = extract_client_ip(addr, &headers);
    let res = tokio::task::spawn_blocking(move || {
        auth_db::register_account(
            &body.username,
            &body.password,
            body.email.as_deref(),
            &ip,
        )
    })
    .await
    .unwrap_or_else(|e| Err(format!("Lỗi xử lý đăng ký: {e}")));

    match res {
        Ok(auth) => Json(serde_json::json!({
            "ok": true,
            "token": auth.token,
            "user": auth.user,
            "message": "Đăng ký tài khoản DFive thành công!",
        })),
        Err(e) => Json(serde_json::json!({
            "ok": false,
            "message": e,
        })),
    }
}

async fn api_public_auth_login(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(body): Json<AuthLoginBody>,
) -> Json<serde_json::Value> {
    let ip = extract_client_ip(addr, &headers);
    let res = tokio::task::spawn_blocking(move || {
        auth_db::login_account(&body.username, &body.password, &ip)
    })
    .await
    .unwrap_or_else(|e| Err(format!("Lỗi xử lý đăng nhập: {e}")));

    match res {
        Ok(auth) => Json(serde_json::json!({
            "ok": true,
            "token": auth.token,
            "user": auth.user,
            "message": "Đăng nhập thành công!",
        })),
        Err(e) => Json(serde_json::json!({
            "ok": false,
            "message": e,
        })),
    }
}

async fn api_public_auth_me(headers: HeaderMap) -> Json<serde_json::Value> {
    let token = extract_bearer(&headers);
    let res = tokio::task::spawn_blocking(move || auth_db::validate_session(&token))
        .await
        .unwrap_or_else(|e| Err(format!("Lỗi kiểm tra phiên: {e}")));

    match res {
        Ok(user) => Json(serde_json::json!({
            "ok": true,
            "user": user,
        })),
        Err(e) => Json(serde_json::json!({
            "ok": false,
            "message": e,
        })),
    }
}

async fn api_public_auth_logout(headers: HeaderMap) -> Json<ApiMsg> {
    let token = extract_bearer(&headers);
    let _ = tokio::task::spawn_blocking(move || auth_db::logout_session(&token)).await;
    Json(ApiMsg {
        ok: true,
        message: "Đã đăng xuất tài khoản.".to_string(),
    })
}

async fn api_public_auth_change_password(
    headers: HeaderMap,
    Json(body): Json<AuthChangePasswordBody>,
) -> Json<ApiMsg> {
    let token = extract_bearer(&headers);
    let res = tokio::task::spawn_blocking(move || {
        auth_db::change_own_password(&token, &body.old_password, &body.new_password)
    })
    .await
    .unwrap_or_else(|e| Err(format!("Lỗi đổi mật khẩu: {e}")));

    match res {
        Ok(()) => Json(ApiMsg {
            ok: true,
            message: "Đổi mật khẩu thành công!".to_string(),
        }),
        Err(e) => Json(ApiMsg {
            ok: false,
            message: e,
        }),
    }
}

async fn api_public_auth_play_ticket(
    State(st): State<WebAppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Json<serde_json::Value> {
    let token = extract_bearer(&headers);
    let ip = extract_client_ip(addr, &headers);
    let res = tokio::task::spawn_blocking(move || auth_db::create_play_ticket(&token, &ip))
        .await
        .unwrap_or_else(|e| Err(format!("Lỗi cấp vé vào game: {e}")));

    match res {
        Ok(ticket) => {
            let bridge_ok = st
                .fx
                .bridge_allow_ip(&ticket.ip, ticket.account_id, &ticket.username, 300)
                .await;
            Json(serde_json::json!({
                "ok": true,
                "ticket": ticket,
                "bridgeSynced": bridge_ok,
                "message": "Đã xác thực tài khoản DFive — sẵn sàng vào máy chủ!",
            }))
        }
        Err(e) => Json(serde_json::json!({
            "ok": false,
            "message": e,
        })),
    }
}

async fn api_admin_list_accounts(
    State(st): State<WebAppState>,
    Query(q): Query<AdminAccountsQuery>,
) -> Json<serde_json::Value> {
    let require_launcher_auth = st
        .fx
        .require_launcher_auth
        .lock()
        .map(|g| *g)
        .unwrap_or(true);
    let search = q.q;
    let res = tokio::task::spawn_blocking(move || {
        auth_db::admin_list_accounts(search.as_deref())
    })
    .await
    .unwrap_or_else(|e| Err(format!("Lỗi tải danh sách tài khoản: {e}")));

    match res {
        Ok(accounts) => Json(serde_json::json!({
            "ok": true,
            "accounts": accounts,
            "requireLauncherAuth": require_launcher_auth,
        })),
        Err(e) => Json(serde_json::json!({
            "ok": false,
            "accounts": [],
            "requireLauncherAuth": require_launcher_auth,
            "message": e,
        })),
    }
}

async fn api_admin_ban_account(
    State(st): State<WebAppState>,
    Json(body): Json<AdminBanBody>,
) -> Json<ApiMsg> {
    let banned = body.banned;
    let res = tokio::task::spawn_blocking(move || {
        auth_db::admin_set_ban(body.account_id, body.banned, &body.reason)
    })
    .await
    .unwrap_or_else(|e| Err(format!("Lỗi cập nhật trạng thái khóa: {e}")));

    match res {
        Ok(last_ip) => {
            if banned && !last_ip.trim().is_empty() {
                let _ = st.fx.bridge_revoke_ip(&last_ip).await;
            }
            Json(ApiMsg {
                ok: true,
                message: if banned {
                    "Đã khóa tài khoản & thu hồi quyền vào FXServer.".to_string()
                } else {
                    "Đã mở khóa tài khoản thành công.".to_string()
                },
            })
        }
        Err(e) => Json(ApiMsg {
            ok: false,
            message: e,
        }),
    }
}

async fn api_admin_reset_password(Json(body): Json<AdminResetPwBody>) -> Json<ApiMsg> {
    let res = tokio::task::spawn_blocking(move || {
        auth_db::admin_reset_password(body.account_id, &body.new_password)
    })
    .await
    .unwrap_or_else(|e| Err(format!("Lỗi đặt lại mật khẩu: {e}")));

    match res {
        Ok(()) => Json(ApiMsg {
            ok: true,
            message: "Đã đặt lại mật khẩu tài khoản thành công!".to_string(),
        }),
        Err(e) => Json(ApiMsg {
            ok: false,
            message: e,
        }),
    }
}

async fn api_admin_delete_account(Json(body): Json<AdminDeleteAccountBody>) -> Json<ApiMsg> {
    let res = tokio::task::spawn_blocking(move || auth_db::admin_delete_account(body.account_id))
        .await
        .unwrap_or_else(|e| Err(format!("Lỗi xóa tài khoản: {e}")));

    match res {
        Ok(()) => Json(ApiMsg {
            ok: true,
            message: "Đã xóa tài khoản khỏi dfive_auth.".to_string(),
        }),
        Err(e) => Json(ApiMsg {
            ok: false,
            message: e,
        }),
    }
}

async fn api_admin_require_launcher(
    State(st): State<WebAppState>,
    Json(body): Json<AdminRequireLauncherBody>,
) -> Json<ApiMsg> {
    let _ = st.fx.bridge_set_require_launcher_auth(body.enabled).await;
    Json(ApiMsg {
        ok: true,
        message: if body.enabled {
            "Đã BẬT chế độ bắt buộc đăng nhập DFive Launcher mới được vào FXServer.".to_string()
        } else {
            "Đã TẮT chế độ bắt buộc DFive Launcher (cho phép kết nối tự do).".to_string()
        },
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AntiCheatReportBody {
    #[serde(default)]
    username: String,
    #[serde(default)]
    level: String,
    #[serde(default)]
    category: String,
    message: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AntiCheatKickIpBody {
    ip: String,
}

async fn api_public_anticheat_report(
    State(st): State<WebAppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(body): Json<AntiCheatReportBody>,
) -> Json<ApiMsg> {
    let ip = extract_client_ip(addr, &headers);
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let username = if body.username.trim().is_empty() {
        "unknown".to_string()
    } else {
        body.username.trim().chars().take(64).collect()
    };
    let level = if body.level.trim().is_empty() {
        "ALERT".to_string()
    } else {
        body.level.trim().to_uppercase().chars().take(16).collect()
    };
    let category = if body.category.trim().is_empty() {
        "SYSTEM".to_string()
    } else {
        body.category.trim().to_uppercase().chars().take(24).collect()
    };
    let message: String = body.message.trim().chars().take(400).collect();

    if let Ok(mut list) = st.ac_reports.lock() {
        let next_id = list.last().map(|x| x.id + 1).unwrap_or(1);
        list.push(AntiCheatReportItem {
            id: next_id,
            timestamp: ts,
            username: username.clone(),
            ip: ip.clone(),
            level: level.clone(),
            category: category.clone(),
            message: message.clone(),
        });
        if list.len() > 500 {
            let drain = list.len() - 500;
            list.drain(0..drain);
        }
    }

    if let Ok(mut logs) = st.fx.logs.lock() {
        logs.push(format!(
            "[ERR] [DFive Anti-Cheat] [{level}][{category}] user={username} ip={ip}: {message}"
        ));
    }

    Json(ApiMsg {
        ok: true,
        message: "Đã ghi nhận báo cáo Anti-Cheat.".to_string(),
    })
}

async fn api_admin_anticheat_logs(State(st): State<WebAppState>) -> Json<serde_json::Value> {
    let items = st
        .ac_reports
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();
    Json(serde_json::json!({
        "ok": true,
        "logs": items,
    }))
}

async fn api_admin_anticheat_clear(State(st): State<WebAppState>) -> Json<ApiMsg> {
    if let Ok(mut g) = st.ac_reports.lock() {
        g.clear();
    }
    Json(ApiMsg {
        ok: true,
        message: "Đã xóa sạch nhật ký DFive Anti-Cheat.".to_string(),
    })
}

async fn api_admin_anticheat_kick_ip(
    State(st): State<WebAppState>,
    Json(body): Json<AntiCheatKickIpBody>,
) -> Json<ApiMsg> {
    let ip = body.ip.trim().to_string();
    if ip.is_empty() {
        return Json(ApiMsg {
            ok: false,
            message: "IP không hợp lệ.".to_string(),
        });
    }
    st.fx.bridge_revoke_ip(&ip).await;
    Json(ApiMsg {
        ok: true,
        message: format!("Đã thu hồi quyền & ngắt kết nối IP {ip} khỏi FXServer."),
    })
}

/// Security guard: blocks all external IPs from accessing DFive Admin control routes.
/// Only `127.0.0.1` / `::1` (local VPS) may control FXServer, console, CFG, or edit CMS.
async fn localhost_only_guard(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: Request,
    next: Next,
) -> Response {
    if !addr.ip().is_loopback() {
        return (
            StatusCode::FORBIDDEN,
            "403 Forbidden: DFive Admin chỉ cho phép truy cập từ localhost (127.0.0.1) trên VPS.",
        )
            .into_response();
    }
    next.run(req).await
}

async fn api_public_health() -> impl IntoResponse {
    let started = std::time::Instant::now();
    let db_result = tokio::task::spawn_blocking(auth_db::check_db_health).await;
    let latency_ms = started.elapsed().as_millis() as u64;
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    match db_result {
        Ok(Ok(())) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "ok": true,
                "service": "dfive-auth",
                "dbOk": true,
                "latencyMs": latency_ms,
                "timestamp": timestamp,
                "message": "Máy chủ xác thực DFive và cơ sở dữ liệu hoạt động bình thường."
            })),
        ),
        Ok(Err(e)) => {
            eprintln!("[DFive Auth Health] DB check failed ({}ms): {}", latency_ms, e);
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(serde_json::json!({
                    "ok": false,
                    "service": "dfive-auth",
                    "dbOk": false,
                    "latencyMs": latency_ms,
                    "timestamp": timestamp,
                    "message": "Máy chủ xác thực đang chạy nhưng không thể kết nối cơ sở dữ liệu MySQL."
                })),
            )
        }
        Err(e) => {
            eprintln!("[DFive Auth Health] Task join error ({}ms): {}", latency_ms, e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "ok": false,
                    "service": "dfive-auth",
                    "dbOk": false,
                    "latencyMs": latency_ms,
                    "timestamp": timestamp,
                    "message": "Lỗi nội bộ khi kiểm tra máy chủ xác thực."
                })),
            )
        }
    }
}

/// Spawns the built-in DFive Admin (txAdmin-style) Web Dashboard on http://0.0.0.0:40120
/// with strict localhost-only protection on Admin routes and public read-only CMS + Auth Relay endpoints.
pub fn spawn_web_dashboard(fx_state: FxServerState, port: u16) {
    let state = WebAppState {
        fx: fx_state,
        ac_reports: Arc::new(Mutex::new(Vec::new())),
    };
    tauri::async_runtime::spawn(async move {
        let public_routes = Router::new()
            .route("/api/public/health", get(api_public_health))
            .route(
                "/api/public/launcher-content",
                get(api_public_launcher_content),
            )
            .route("/api/public/media/:filename", get(api_public_media))
            .route("/api/public/auth/register", post(api_public_auth_register))
            .route("/api/public/auth/login", post(api_public_auth_login))
            .route("/api/public/auth/me", get(api_public_auth_me))
            .route("/api/public/auth/logout", post(api_public_auth_logout))
            .route(
                "/api/public/auth/change-password",
                post(api_public_auth_change_password),
            )
            .route(
                "/api/public/auth/play-ticket",
                post(api_public_auth_play_ticket),
            )
            .route(
                "/api/public/anticheat/report",
                post(api_public_anticheat_report),
            );

        let admin_routes = Router::new()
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
            .route(
                "/api/admin/launcher-cms",
                get(api_public_launcher_content).post(api_save_launcher_cms),
            )
            .route(
                "/api/admin/launcher-cms/upload",
                post(api_upload_launcher_media),
            )
            .route(
                "/api/admin/launcher-cms/reset",
                post(api_reset_launcher_cms),
            )
            .route("/api/admin/accounts", get(api_admin_list_accounts))
            .route("/api/admin/accounts/ban", post(api_admin_ban_account))
            .route(
                "/api/admin/accounts/reset-password",
                post(api_admin_reset_password),
            )
            .route("/api/admin/accounts/delete", post(api_admin_delete_account))
            .route(
                "/api/admin/accounts/require-launcher",
                post(api_admin_require_launcher),
            )
            .route("/api/admin/anticheat/logs", get(api_admin_anticheat_logs))
            .route(
                "/api/admin/anticheat/clear",
                post(api_admin_anticheat_clear),
            )
            .route(
                "/api/admin/anticheat/kick-ip",
                post(api_admin_anticheat_kick_ip),
            )
            .layer(middleware::from_fn(localhost_only_guard));

        let app = public_routes
            .merge(admin_routes)
            .layer(DefaultBodyLimit::max(20 * 1024 * 1024))
            .layer(CorsLayer::permissive())
            .with_state(state);

        let addr = SocketAddr::from(([0, 0, 0, 0], port));
        if let Ok(listener) = tokio::net::TcpListener::bind(addr).await {
            let _ = axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await;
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

  /* Launcher CMS */
  .cms-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:14px}
  .cms-field{display:flex;flex-direction:column;gap:6px}
  .cms-label{font-size:12px;font-weight:600;color:var(--muted)}
  .cms-row{display:flex;gap:8px;align-items:center}
  .cms-preview{
    width:100%;height:110px;border-radius:11px;object-fit:cover;
    background:#050811;border:1px solid var(--border);margin-top:4px;
  }
  .cms-preview.logo{object-fit:contain;padding:8px;height:74px}
  .cms-card{
    background:rgba(255,255,255,.025);border:1px solid var(--border);
    border-radius:14px;padding:16px;display:flex;flex-direction:column;gap:12px;
  }
  .cms-textarea{height:76px!important;font-family:inherit!important;font-size:12.5px!important}
  select{
    background:#080c17;border:1px solid var(--border);color:#fff;
    border-radius:11px;padding:10px 12px;font-size:13px;width:100%;outline:none;
  }
  .cms-section-title{font-size:14px;font-weight:700;color:#ffd29d;margin:4px 0}

  .hidden{display:none!important}

  @media (max-width:1050px){
    .kpi-grid{grid-template-columns:repeat(2,minmax(0,1fr))}
    .dash-grid,.cms-grid{grid-template-columns:1fr}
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

  <div class="nav-group-label">Launcher Chính</div>
  <button class="nav-btn" data-tab="cms" onclick="showTab('cms',this)">
    <span class="nav-btn-left">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="8.5" cy="8.5" r="1.5"/><polyline points="21 15 16 10 5 21"/></svg>
      <span>Cài đặt Launcher</span>
    </span>
    <span class="nav-pill" style="background:rgba(255,122,24,.22);color:#ffd29d">CMS</span>
  </button>
  <button class="nav-btn" data-tab="accounts" onclick="showTab('accounts',this)">
    <span class="nav-btn-left">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M16 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2"/><circle cx="8.5" cy="7" r="4"/><path d="M20 8v6"/><path d="M23 11h-6"/></svg>
      <span>Tài khoản</span>
    </span>
    <span class="nav-pill" id="navAccounts">SQL</span>
  </button>
  <button class="nav-btn" data-tab="anticheat" onclick="showTab('anticheat',this)">
    <span class="nav-btn-left">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>
      <span>Anti-Cheat</span>
    </span>
    <span class="nav-pill" id="navAc" style="background:rgba(34,197,94,.18);color:#86efac">0</span>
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

  <!-- LAUNCHER CMS TAB -->
  <section id="tab-cms" class="hidden">
    <div class="card" style="display:flex;flex-direction:column;gap:18px">
      <div class="card-head" style="margin-bottom:0">
        <div>
          <div class="card-title">Quản lý Toàn Bộ Giao Diện DFive Launcher Chính (CMS)</div>
          <div class="card-sub">Thay đổi Logo, Ảnh nền, Text, Server kết nối, Tin tức cập nhật & Thông báo — DFive Launcher của người chơi tự đồng bộ trực tiếp từ đây.</div>
        </div>
        <div class="actions">
          <button class="btn sm danger" onclick="resetCms()">Khôi phục mặc định</button>
          <button class="btn primary" onclick="saveCms()">Lưu & Áp dụng ngay</button>
        </div>
      </div>

      <!-- 1. Logos & Branding -->
      <div class="cms-card">
        <div class="cms-section-title">1. Logo & Hình ảnh thương hiệu (dán link hoặc tải ảnh từ máy)</div>
        <div class="cms-grid" style="grid-template-columns:repeat(3,minmax(0,1fr))">
          <div class="cms-field">
            <label class="cms-label">Logo tròn (Sidebar & Splash)</label>
            <div class="cms-row">
              <input id="cmsIconLogo" placeholder="/brand/dfive-icon.png hoặc https://..." oninput="syncCmsPreviews()" />
              <button class="btn sm" onclick="pickCmsUpload('cmsIconLogo')">Tải ảnh</button>
            </div>
            <img id="prevIconLogo" class="cms-preview logo" alt="Icon preview" />
          </div>
          <div class="cms-field">
            <label class="cms-label">Logo chữ chính (Wordmark Hero)</label>
            <div class="cms-row">
              <input id="cmsWordmarkLogo" placeholder="/brand/dfive-wordmark.png hoặc https://..." oninput="syncCmsPreviews()" />
              <button class="btn sm" onclick="pickCmsUpload('cmsWordmarkLogo')">Tải ảnh</button>
            </div>
            <img id="prevWordmarkLogo" class="cms-preview logo" alt="Wordmark preview" />
          </div>
          <div class="cms-field">
            <label class="cms-label">Ảnh nền màn hình Loading (Splash)</label>
            <div class="cms-row">
              <input id="cmsSplashBg" placeholder="/artworks/hero-main.jpg hoặc https://..." oninput="syncCmsPreviews()" />
              <button class="btn sm" onclick="pickCmsUpload('cmsSplashBg')">Tải ảnh</button>
            </div>
            <img id="prevSplashBg" class="cms-preview" alt="Splash preview" />
          </div>
        </div>
      </div>

      <!-- 2. Server, Text & Maintenance -->
      <div class="cms-card">
        <div class="cms-section-title">2. Thông tin Server, Nút Chơi Ngay & Bảo trì</div>
        <div class="cms-grid">
          <div class="cms-field"><label class="cms-label">Tên thương hiệu ngắn</label><input id="cmsBrandName" /></div>
          <div class="cms-field"><label class="cms-label">Tên Server hiển thị</label><input id="cmsServerName" /></div>
          <div class="cms-field"><label class="cms-label">IP / Domain kết nối game (Host)</label><input id="cmsServerHost" placeholder="VD: 103.x.x.x hoặc play.dfive.vn (KHÔNG để 127.0.0.1 khi mở cho người chơi)" /></div>
          <div class="cms-field"><label class="cms-label">Public Auth API URL (tùy chọn, ưu tiên dùng cho đăng nhập/đăng ký)</label><input id="cmsAuthApiUrl" placeholder="VD: https://auth.dfive.vn hoặc http://103.x.x.x:40120 (để trống sẽ tự dùng http://Host:40120)" /></div>
          <div class="cms-grid" style="gap:10px">
            <div class="cms-field"><label class="cms-label">Port FXServer</label><input id="cmsServerPort" type="number" /></div>
            <div class="cms-field"><label class="cms-label">Số slot tối đa</label><input id="cmsMaxPlayers" type="number" /></div>
          </div>
          <div class="cms-field"><label class="cms-label">Chữ nút Chơi Ngay (Tiếng Việt)</label><input id="cmsPlayVi" /></div>
          <div class="cms-field"><label class="cms-label">Chữ nút Chơi Ngay (English)</label><input id="cmsPlayEn" /></div>
          <div class="cms-field"><label class="cms-label">Link Discord</label><input id="cmsDiscord" /></div>
          <div class="cms-field"><label class="cms-label">Link Website</label><input id="cmsWebsite" /></div>
        </div>
        <div class="cms-grid" style="margin-top:4px;align-items:center">
          <label style="display:inline-flex;align-items:center;gap:8px;font-size:13px;font-weight:600;color:#fde68a;cursor:pointer">
            <input id="cmsMaint" type="checkbox" style="width:auto" />
            <span>Bật chế độ Bảo trì (Khóa nút Chơi Ngay trên Launcher chính)</span>
          </label>
          <div class="cms-field"><label class="cms-label">Thông báo bảo trì</label><input id="cmsMaintMsg" /></div>
        </div>
      </div>

      <!-- 3. Hero Feed & News / Updates -->
      <div class="cms-card">
        <div class="card-head" style="margin-bottom:4px">
          <div>
            <div class="cms-section-title" style="margin:0">3. Tin tức, Bản cập nhật & Ảnh nền Hero</div>
            <div class="card-sub">Thẻ đầu tiên (category: server) hiển thị làm màn hình chính mặc định trên DFive Launcher.</div>
          </div>
          <button class="btn sm success" onclick="addCmsFeedItem()">+ Thêm bài viết / sự kiện</button>
        </div>
        <div id="cmsFeedList" style="display:flex;flex-direction:column;gap:14px"></div>
      </div>

      <!-- 4. Notifications -->
      <div class="cms-card">
        <div class="card-head" style="margin-bottom:4px">
          <div>
            <div class="cms-section-title" style="margin:0">4. Thông báo chuông (Góc phải trên Launcher)</div>
          </div>
          <button class="btn sm success" onclick="addCmsNotif()">+ Thêm thông báo</button>
        </div>
        <div id="cmsNotifList" style="display:flex;flex-direction:column;gap:10px"></div>
      </div>

      <!-- 5. Discord Rich Presence -->
      <div class="cms-card">
        <div class="card-head" style="margin-bottom:8px">
          <div>
            <div class="cms-section-title" style="margin:0">5. Cấu hình Discord Rich Presence (Hiện trạng thái đang chơi trên Discord)</div>
            <div class="card-sub" style="margin-top:3px">Tạo ứng dụng tại <code style="color:#ffd29d">discord.com/developers/applications</code> → dán <b>Application ID</b> vào đây và bấm <b>Lưu &amp; Đồng bộ</b>. Hỗ trợ biến <code style="color:#93c5fd">{serverName}</code>, <code style="color:#93c5fd">{players}</code>, <code style="color:#93c5fd">{maxPlayers}</code>, <code style="color:#93c5fd">{username}</code>.</div>
          </div>
          <label style="display:flex;align-items:center;gap:8px;cursor:pointer;font-size:13px;font-weight:700;color:#86efac;user-select:none">
            <input id="cmsRpcEnabled" type="checkbox" checked style="width:17px;height:17px;accent-color:#22c55e;cursor:pointer" />
            <span>Bật Discord RPC</span>
          </label>
        </div>

        <div class="grid-2" style="gap:12px">
          <div>
            <label class="lbl">Discord Application ID (chỉ gồm số) *</label>
            <input id="cmsRpcAppId" class="inp" placeholder="vd: 1234567890123456789" />
          </div>
          <div>
            <label class="lbl">Dòng trạng thái 1 (Details)</label>
            <input id="cmsRpcDetails" class="inp" placeholder="{serverName}" />
          </div>
          <div>
            <label class="lbl">Dòng trạng thái 2 (State)</label>
            <input id="cmsRpcState" class="inp" placeholder="{players}/{maxPlayers} đang chơi • DFive Launcher" />
          </div>
          <div>
            <label class="lbl">Ảnh lớn (Asset Key trên Discord hoặc Link ảnh https://)</label>
            <input id="cmsRpcLargeImg" class="inp" placeholder="dfive_logo hoặc https://..." />
          </div>
          <div>
            <label class="lbl">Chữ hover ảnh lớn (Large Image Text)</label>
            <input id="cmsRpcLargeText" class="inp" placeholder="Dual Fate Roleplay • DFive" />
          </div>
          <div>
            <label class="lbl">Ảnh nhỏ (Asset Key hoặc Link ảnh https:// — tùy chọn)</label>
            <input id="cmsRpcSmallImg" class="inp" placeholder="Để trống nếu không dùng" />
          </div>
          <div>
            <label class="lbl">Chữ hover ảnh nhỏ (Small Image Text)</label>
            <input id="cmsRpcSmallText" class="inp" placeholder="DFive Launcher" />
          </div>
          <div>
            <label class="lbl">Nút 1 — Nhãn hiển thị (vd: Tham gia Discord)</label>
            <input id="cmsRpcBtn1Label" class="inp" placeholder="Tham gia Discord" />
          </div>
          <div>
            <label class="lbl">Nút 1 — Đường dẫn (https://...)</label>
            <input id="cmsRpcBtn1Url" class="inp" placeholder="https://discord.gg/dfive" />
          </div>
          <div>
            <label class="lbl">Nút 2 — Nhãn hiển thị (vd: Trang chủ)</label>
            <input id="cmsRpcBtn2Label" class="inp" placeholder="Trang chủ" />
          </div>
          <div>
            <label class="lbl">Nút 2 — Đường dẫn (https://...)</label>
            <input id="cmsRpcBtn2Url" class="inp" placeholder="https://dfive.vn" />
          </div>
        </div>
      </div>

      <input id="cmsHiddenFile" type="file" accept="image/*" class="hidden" />
    </div>
  </section>

  <!-- ACCOUNTS TAB -->
  <section id="tab-accounts" class="hidden">
    <div class="card">
      <div class="card-head">
        <div>
          <div class="card-title">Quản lý Tài khoản DFive Launcher (SQL: dfive_auth)</div>
          <div class="card-sub">Dữ liệu lưu trung gian qua DFive FXServer Manager xuống MySQL chính trên VPS (database riêng <code style="color:#ffd29d">dfive_auth</code>).</div>
        </div>
        <div class="row" style="gap:8px;align-items:center">
          <input id="accSearch" class="inp" placeholder="Tìm username, email, IP..." style="width:230px" onkeydown="if(event.key==='Enter')loadAccounts()" />
          <button class="btn sm" onclick="loadAccounts()">Làm mới</button>
        </div>
      </div>

      <div style="display:flex;align-items:center;justify-content:space-between;flex-wrap:wrap;gap:12px;padding:12px 14px;border-radius:12px;background:rgba(255,122,24,.08);border:1px solid rgba(255,122,24,.22);margin-bottom:16px">
        <div>
          <div style="font-size:13.5px;font-weight:700;color:#fff">Bảo vệ FXServer bằng DFive Launcher (Deep Sync)</div>
          <div style="font-size:12px;color:var(--muted);margin-top:2px">Khi bật, người chơi bắt buộc đăng nhập tài khoản hợp lệ trên DFive Launcher mới được kết nối vào máy chủ FXServer.</div>
        </div>
        <label style="display:flex;align-items:center;gap:8px;cursor:pointer;font-size:13px;font-weight:700;color:#ffd29d;user-select:none">
          <input id="chkRequireLauncher" type="checkbox" checked onchange="toggleRequireLauncherAuth(this.checked)" style="width:17px;height:17px;accent-color:#ff7a18;cursor:pointer" />
          <span>Bắt buộc DFive Launcher</span>
        </label>
      </div>

      <div id="accErrorBox" class="hidden" style="padding:12px 14px;border-radius:10px;background:rgba(239,68,68,.12);border:1px solid rgba(239,68,68,.35);color:#fca5a5;font-size:12.5px;margin-bottom:14px"></div>

      <div style="overflow-x:auto">
        <table style="width:100%;border-collapse:collapse;font-size:13px">
          <thead>
            <tr style="border-bottom:1px solid var(--border);color:var(--muted);text-align:left;font-size:11.5px;text-transform:uppercase;letter-spacing:.5px">
              <th style="padding:10px 8px">ID</th>
              <th style="padding:10px 8px">Tài khoản</th>
              <th style="padding:10px 8px">Email</th>
              <th style="padding:10px 8px">Trạng thái</th>
              <th style="padding:10px 8px">IP gần nhất</th>
              <th style="padding:10px 8px">Đăng nhập cuối</th>
              <th style="padding:10px 8px;text-align:right">Thao tác</th>
            </tr>
          </thead>
          <tbody id="accTableBody">
            <tr><td colspan="7" style="padding:24px;text-align:center;color:var(--muted)">Đang tải danh sách tài khoản...</td></tr>
          </tbody>
        </table>
      </div>
    </div>
  </section>

  <!-- ANTI-CHEAT TAB -->
  <section id="tab-anticheat" class="hidden">
    <div class="card">
      <div class="card-head">
        <div>
          <div class="card-title">DFive Anti-Cheat &amp; Giám sát Vi phạm (Admin Only)</div>
          <div class="card-sub">Launcher người chơi tự chạy quét &amp; Watchdog ngầm (không hiển thị giao diện hay nút tắt trên máy người chơi) và gửi báo cáo vi phạm trực tiếp về đây.</div>
        </div>
        <div class="row" style="gap:8px;align-items:center;flex-wrap:wrap">
          <select id="acLevelFilter" class="inp" style="width:140px" onchange="renderAcLogs()">
            <option value="ALL">Tất cả mức độ</option>
            <option value="CRITICAL">CRITICAL</option>
            <option value="ALERT">ALERT</option>
            <option value="WARN">WARN</option>
            <option value="INFO">INFO</option>
          </select>
          <input id="acSearch" class="inp" placeholder="Tìm user, IP, nội dung..." style="width:210px" oninput="renderAcLogs()" />
          <button class="btn sm" onclick="loadAcLogs()">Làm mới</button>
          <button class="btn sm" onclick="copyAcJson()">Sao chép JSON</button>
          <button class="btn sm danger" onclick="clearAcLogs()">Xóa log</button>
        </div>
      </div>

      <div style="overflow-x:auto">
        <table style="width:100%;border-collapse:collapse;font-size:13px">
          <thead>
            <tr style="border-bottom:1px solid var(--border);color:var(--muted);text-align:left;font-size:11.5px;text-transform:uppercase;letter-spacing:.5px">
              <th style="padding:10px 8px">Thời gian</th>
              <th style="padding:10px 8px">Mức độ</th>
              <th style="padding:10px 8px">Danh mục</th>
              <th style="padding:10px 8px">Tài khoản</th>
              <th style="padding:10px 8px">IP</th>
              <th style="padding:10px 8px">Chi tiết phát hiện</th>
              <th style="padding:10px 8px;text-align:right">Xử lý</th>
            </tr>
          </thead>
          <tbody id="acTableBody">
            <tr><td colspan="7" style="padding:28px;text-align:center;color:var(--muted)">Chưa có cảnh báo Anti-Cheat nào từ người chơi.</td></tr>
          </tbody>
        </table>
      </div>
    </div>
  </section>
</main>

<script>
let _lastResources = [];
let _serverRunning = false;
let _resFilter = 'all';
let _cmsData = null;
let _acLogs = [];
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
  if(id==='cms') loadCms();
  if(id==='accounts') loadAccounts();
  if(id==='anticheat') loadAcLogs();
}
async function loadAcLogs(){
  try{
    const r = await fetch('/api/admin/anticheat/logs').then(x=>x.json());
    _acLogs = Array.isArray(r.logs) ? r.logs.slice().reverse() : [];
    const pill = document.getElementById('navAc');
    if(pill){
      pill.textContent = String(_acLogs.length);
      if(_acLogs.length > 0){
        pill.style.background = 'rgba(239,68,68,.22)';
        pill.style.color = '#fca5a5';
      } else {
        pill.style.background = 'rgba(34,197,94,.18)';
        pill.style.color = '#86efac';
      }
    }
    renderAcLogs();
  }catch(e){
    toast('Lỗi tải nhật ký Anti-Cheat: ' + e, true);
  }
}
function renderAcLogs(){
  const tbody = document.getElementById('acTableBody');
  if(!tbody) return;
  const lvl = (document.getElementById('acLevelFilter')?.value || 'ALL').toUpperCase();
  const q = (document.getElementById('acSearch')?.value || '').trim().toLowerCase();
  const list = _acLogs.filter(it => {
    if(lvl !== 'ALL' && String(it.level || '').toUpperCase() !== lvl) return false;
    if(q){
      const hay = `${it.username} ${it.ip} ${it.category} ${it.message}`.toLowerCase();
      if(!hay.includes(q)) return false;
    }
    return true;
  });
  if(!list.length){
    tbody.innerHTML = '<tr><td colspan="7" style="padding:28px;text-align:center;color:var(--muted)">Không có cảnh báo Anti-Cheat nào phù hợp.</td></tr>';
    return;
  }
  tbody.innerHTML = list.map(it => {
    const lv = String(it.level || 'ALERT').toUpperCase();
    const lvStyle = lv === 'CRITICAL'
      ? 'background:rgba(239,68,68,.2);color:#fca5a5;border:1px solid rgba(239,68,68,.4)'
      : lv === 'ALERT'
        ? 'background:rgba(249,115,22,.2);color:#fdba74;border:1px solid rgba(249,115,22,.4)'
        : lv === 'WARN'
          ? 'background:rgba(234,179,8,.18);color:#fde047;border:1px solid rgba(234,179,8,.35)'
          : 'background:rgba(56,189,248,.16);color:#7dd3fc;border:1px solid rgba(56,189,248,.35)';
    return `<tr style="border-bottom:1px solid var(--border)">
      <td style="padding:10px 8px;color:var(--muted);font-size:12px;white-space:nowrap">${fmtTs(it.timestamp)}</td>
      <td style="padding:10px 8px"><span style="display:inline-block;padding:2px 8px;border-radius:99px;font-size:11px;font-weight:700;${lvStyle}">${esc(lv)}</span></td>
      <td style="padding:10px 8px;font-family:Consolas,monospace;font-size:12px;color:#cbd5e1">${esc(it.category || 'SYSTEM')}</td>
      <td style="padding:10px 8px;font-weight:700;color:#fff">${esc(it.username || 'unknown')}</td>
      <td style="padding:10px 8px;font-family:Consolas,monospace;font-size:12px;color:#cbd5e1">${esc(it.ip || '—')}</td>
      <td style="padding:10px 8px;color:#f1f5f9">${esc(it.message || '')}</td>
      <td style="padding:10px 8px;text-align:right">
        <button class="btn sm danger" onclick="kickAcIp('${esc(it.ip || '')}')">Kick / Thu hồi IP</button>
      </td>
    </tr>`;
  }).join('');
}
async function copyAcJson(){
  try{
    await navigator.clipboard.writeText(JSON.stringify(_acLogs, null, 2));
    toast('Đã sao chép nhật ký Anti-Cheat (JSON)!');
  }catch(e){ toast('Không thể sao chép: ' + e, true); }
}
async function clearAcLogs(){
  if(!confirm('Xóa toàn bộ nhật ký cảnh báo Anti-Cheat?')) return;
  const r = await fetch('/api/admin/anticheat/clear', { method:'POST' }).then(x=>x.json());
  toast(r.message || 'Đã xóa log', !r.ok);
  loadAcLogs();
}
async function kickAcIp(ip){
  if(!ip) return;
  if(!confirm('Thu hồi quyền kết nối & kick IP ' + ip + ' khỏi FXServer?')) return;
  const r = await fetch('/api/admin/anticheat/kick-ip', {
    method:'POST',
    headers:{'Content-Type':'application/json'},
    body: JSON.stringify({ ip })
  }).then(x=>x.json());
  toast(r.message || 'Đã xử lý', !r.ok);
}
function fmtTs(ts){
  if(!ts) return '—';
  try{
    return new Date(ts * 1000).toLocaleString('vi-VN');
  }catch(_){ return String(ts); }
}
async function loadAccounts(){
  const q = (document.getElementById('accSearch')?.value || '').trim();
  const tbody = document.getElementById('accTableBody');
  const errBox = document.getElementById('accErrorBox');
  if(errBox) errBox.classList.add('hidden');
  try{
    const url = '/api/admin/accounts' + (q ? ('?q=' + encodeURIComponent(q)) : '');
    const r = await fetch(url).then(x=>x.json());
    const chk = document.getElementById('chkRequireLauncher');
    if(chk && typeof r.requireLauncherAuth === 'boolean') chk.checked = r.requireLauncherAuth;
    if(!r.ok){
      if(errBox){
        errBox.textContent = r.message || 'Không thể kết nối MySQL dfive_auth.';
        errBox.classList.remove('hidden');
      }
      if(tbody) tbody.innerHTML = '<tr><td colspan="7" style="padding:20px;text-align:center;color:#fca5a5">Chưa kết nối được MySQL (Kiểm tra chuỗi MySQL trong tab Bảo mật của DFive FXServer Manager).</td></tr>';
      return;
    }
    const list = Array.isArray(r.accounts) ? r.accounts : [];
    const pill = document.getElementById('navAccounts');
    if(pill) pill.textContent = String(list.length);
    if(!list.length){
      tbody.innerHTML = '<tr><td colspan="7" style="padding:24px;text-align:center;color:var(--muted)">Chưa có tài khoản nào đăng ký.</td></tr>';
      return;
    }
    tbody.innerHTML = list.map(u => {
      const badge = u.isBanned
        ? `<span style="display:inline-block;padding:3px 9px;border-radius:99px;font-size:11px;font-weight:700;background:rgba(239,68,68,.18);color:#fca5a5;border:1px solid rgba(239,68,68,.35)">BỊ KHÓA</span>${u.banReason ? `<div style="font-size:11px;color:#fca5a5;margin-top:3px">${esc(u.banReason)}</div>` : ''}`
        : `<span style="display:inline-block;padding:3px 9px;border-radius:99px;font-size:11px;font-weight:700;background:rgba(34,197,94,.16);color:#86efac;border:1px solid rgba(34,197,94,.3)">HOẠT ĐỘNG</span>`;
      const banBtn = u.isBanned
        ? `<button class="btn sm success" onclick="adminBanAccount(${u.id}, false, '${esc(u.username)}')">Mở khóa</button>`
        : `<button class="btn sm danger" onclick="adminBanAccount(${u.id}, true, '${esc(u.username)}')">Khóa</button>`;
      return `<tr style="border-bottom:1px solid var(--border)">
        <td style="padding:10px 8px;color:var(--dim);font-family:Consolas,monospace">#${u.id}</td>
        <td style="padding:10px 8px;font-weight:700;color:#fff">${esc(u.username)}</td>
        <td style="padding:10px 8px;color:var(--muted)">${esc(u.email || '—')}</td>
        <td style="padding:10px 8px">${badge}</td>
        <td style="padding:10px 8px;font-family:Consolas,monospace;font-size:12px;color:#cbd5e1">${esc(u.lastIp || '—')}</td>
        <td style="padding:10px 8px;color:var(--muted);font-size:12px">${fmtTs(u.lastLogin)}</td>
        <td style="padding:10px 8px;text-align:right">
          <div style="display:inline-flex;gap:6px">
            ${banBtn}
            <button class="btn sm" onclick="adminResetPw(${u.id}, '${esc(u.username)}')">Đổi MK</button>
            <button class="btn sm danger" onclick="adminDeleteAccount(${u.id}, '${esc(u.username)}')">Xóa</button>
          </div>
        </td>
      </tr>`;
    }).join('');
  }catch(e){
    if(errBox){
      errBox.textContent = 'Lỗi gọi API tài khoản: ' + e;
      errBox.classList.remove('hidden');
    }
  }
}
async function toggleRequireLauncherAuth(enabled){
  try{
    const r = await fetch('/api/admin/accounts/require-launcher', {
      method:'POST',
      headers:{'Content-Type':'application/json'},
      body: JSON.stringify({ enabled: !!enabled })
    }).then(x=>x.json());
    toast(r.message || 'Đã cập nhật cấu hình bảo vệ.', !r.ok);
  }catch(e){ toast('Lỗi cập nhật: ' + e, true); }
}
async function adminBanAccount(accountId, banned, username){
  let reason = '';
  if(banned){
    const inp = prompt('Nhập lý do khóa tài khoản "' + username + '" (để trống nếu mặc định):', 'Vi phạm nội quy máy chủ DFive');
    if(inp === null) return;
    reason = inp.trim();
  }
  const r = await fetch('/api/admin/accounts/ban', {
    method:'POST',
    headers:{'Content-Type':'application/json'},
    body: JSON.stringify({ accountId, banned, reason })
  }).then(x=>x.json());
  toast(r.message || 'Đã cập nhật', !r.ok);
  loadAccounts();
}
async function adminResetPw(accountId, username){
  const newPassword = prompt('Nhập mật khẩu mới cho tài khoản "' + username + '" (tối thiểu 6 ký tự):');
  if(!newPassword) return;
  const r = await fetch('/api/admin/accounts/reset-password', {
    method:'POST',
    headers:{'Content-Type':'application/json'},
    body: JSON.stringify({ accountId, newPassword })
  }).then(x=>x.json());
  toast(r.message || 'Đã đặt lại mật khẩu', !r.ok);
}
async function adminDeleteAccount(accountId, username){
  if(!confirm('Xóa vĩnh viễn tài khoản "' + username + '" khỏi dfive_auth?')) return;
  const r = await fetch('/api/admin/accounts/delete', {
    method:'POST',
    headers:{'Content-Type':'application/json'},
    body: JSON.stringify({ accountId })
  }).then(x=>x.json());
  toast(r.message || 'Đã xóa tài khoản', !r.ok);
  loadAccounts();
}
function syncCmsPreviews(){
  const setPrev = (inpId, imgId) => {
    const val = (document.getElementById(inpId)?.value || '').trim();
    const img = document.getElementById(imgId);
    if (img) img.src = val;
  };
  setPrev('cmsIconLogo', 'prevIconLogo');
  setPrev('cmsWordmarkLogo', 'prevWordmarkLogo');
  setPrev('cmsSplashBg', 'prevSplashBg');
}
function pickCmsUpload(targetInputId, feedIndex){
  const inp = document.getElementById('cmsHiddenFile');
  inp.value = '';
  inp.onchange = async () => {
    const file = inp.files && inp.files[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = async () => {
      try {
        toast('Đang tải ảnh lên DFive Admin...');
        const r = await fetch('/api/admin/launcher-cms/upload', {
          method: 'POST',
          headers: {'Content-Type': 'application/json'},
          body: JSON.stringify({ filename: file.name, dataBase64: String(reader.result || '') })
        }).then(x => x.json());
        if (!r.ok) { toast(r.message || 'Lỗi tải ảnh', true); return; }
        if (typeof feedIndex === 'number' && _cmsData && _cmsData.feedItems[feedIndex]) {
          _cmsData.feedItems[feedIndex].artwork = r.url;
          renderCmsFeedEditor();
        } else if (targetInputId) {
          document.getElementById(targetInputId).value = r.url;
          syncCmsPreviews();
        }
        toast('Đã tải ảnh lên thành công! Nhớ bấm "Lưu & Áp dụng ngay".');
      } catch (e) {
        toast('Lỗi upload ảnh: ' + e, true);
      }
    };
    reader.readAsDataURL(file);
  };
  inp.click();
}
function renderCmsFeedEditor(){
  const wrap = document.getElementById('cmsFeedList');
  if (!wrap || !_cmsData) return;
  wrap.innerHTML = (_cmsData.feedItems || []).map((item, idx) => `
    <div class="cms-card" style="background:rgba(5,8,16,.55)">
      <div class="card-head" style="margin-bottom:0">
        <strong style="font-size:13.5px;color:#fff">#${idx + 1} • ${esc(item.titleVi || 'Bài viết mới')}</strong>
        <div class="actions">
          ${idx > 0 ? `<button class="btn sm" onclick="moveCmsFeed(${idx},-1)">↑</button>` : ''}
          ${idx < _cmsData.feedItems.length - 1 ? `<button class="btn sm" onclick="moveCmsFeed(${idx},1)">↓</button>` : ''}
          <button class="btn sm danger" onclick="removeCmsFeed(${idx})">Xóa</button>
        </div>
      </div>
      <div class="cms-grid">
        <div class="cms-field">
          <label class="cms-label">Loại thẻ</label>
          <select onchange="_cmsData.feedItems[${idx}].category=this.value">
            <option value="server" ${item.category==='server'?'selected':''}>SERVER CHÍNH (Hiện Logo Wordmark)</option>
            <option value="update" ${item.category==='update'?'selected':''}>BẢN CẬP NHẬT MỚI</option>
            <option value="event" ${item.category==='event'?'selected':''}>SỰ KIỆN / TIN TỨC</option>
          </select>
        </div>
        <div class="cms-field">
          <label class="cms-label">Ngày / Nhãn thời gian</label>
          <input value="${esc(item.date || '')}" oninput="_cmsData.feedItems[${idx}].date=this.value" placeholder="LIVE hoặc 14/12/2026" />
        </div>
        <div class="cms-field">
          <label class="cms-label">Nhãn Badge (VI)</label>
          <input value="${esc(item.badgeVi || '')}" oninput="_cmsData.feedItems[${idx}].badgeVi=this.value" />
        </div>
        <div class="cms-field">
          <label class="cms-label">Nhãn Badge (EN)</label>
          <input value="${esc(item.badgeEn || '')}" oninput="_cmsData.feedItems[${idx}].badgeEn=this.value" />
        </div>
        <div class="cms-field">
          <label class="cms-label">Tiêu đề (VI)</label>
          <input value="${esc(item.titleVi || '')}" oninput="_cmsData.feedItems[${idx}].titleVi=this.value" />
        </div>
        <div class="cms-field">
          <label class="cms-label">Tiêu đề (EN)</label>
          <input value="${esc(item.titleEn || '')}" oninput="_cmsData.feedItems[${idx}].titleEn=this.value" />
        </div>
        <div class="cms-field">
          <label class="cms-label">Phụ đề ngắn (VI)</label>
          <input value="${esc(item.subtitleVi || '')}" oninput="_cmsData.feedItems[${idx}].subtitleVi=this.value" />
        </div>
        <div class="cms-field">
          <label class="cms-label">Phụ đề ngắn (EN)</label>
          <input value="${esc(item.subtitleEn || '')}" oninput="_cmsData.feedItems[${idx}].subtitleEn=this.value" />
        </div>
      </div>
      <div class="cms-field">
        <label class="cms-label">Ảnh nền Hero / Thumbnail (URL hoặc tải từ máy)</label>
        <div class="cms-row">
          <input value="${esc(item.artwork || '')}" oninput="_cmsData.feedItems[${idx}].artwork=this.value;document.getElementById('feedPrev_${idx}').src=this.value" />
          <button class="btn sm" onclick="pickCmsUpload(null, ${idx})">Tải ảnh</button>
        </div>
        <img id="feedPrev_${idx}" src="${esc(item.artwork || '')}" class="cms-preview" alt="Preview" />
      </div>
      <div class="cms-grid">
        <div class="cms-field">
          <label class="cms-label">Mô tả chi tiết (VI)</label>
          <textarea class="cms-textarea" oninput="_cmsData.feedItems[${idx}].descriptionVi=this.value">${esc(item.descriptionVi || '')}</textarea>
        </div>
        <div class="cms-field">
          <label class="cms-label">Mô tả chi tiết (EN)</label>
          <textarea class="cms-textarea" oninput="_cmsData.feedItems[${idx}].descriptionEn=this.value">${esc(item.descriptionEn || '')}</textarea>
        </div>
        <div class="cms-field">
          <label class="cms-label">Điểm nổi bật (VI — mỗi dòng 1 ý)</label>
          <textarea class="cms-textarea" oninput="_cmsData.feedItems[${idx}].highlightsVi=this.value.split('\\n').filter(Boolean)">${esc((item.highlightsVi || []).join('\n'))}</textarea>
        </div>
        <div class="cms-field">
          <label class="cms-label">Highlights (EN — 1 per line)</label>
          <textarea class="cms-textarea" oninput="_cmsData.feedItems[${idx}].highlightsEn=this.value.split('\\n').filter(Boolean)">${esc((item.highlightsEn || []).join('\n'))}</textarea>
        </div>
      </div>
    </div>
  `).join('');
}
function renderCmsNotifEditor(){
  const wrap = document.getElementById('cmsNotifList');
  if (!wrap || !_cmsData) return;
  wrap.innerHTML = (_cmsData.notifications || []).map((n, idx) => `
    <div class="cms-row" style="flex-wrap:wrap">
      <input style="flex:2;min-width:200px" value="${esc(n.titleVi || '')}" placeholder="Nội dung thông báo (VI)" oninput="_cmsData.notifications[${idx}].titleVi=this.value" />
      <input style="flex:2;min-width:180px" value="${esc(n.titleEn || '')}" placeholder="Notification (EN)" oninput="_cmsData.notifications[${idx}].titleEn=this.value" />
      <input style="width:90px" value="${esc(n.time || 'Mới')}" placeholder="10m" oninput="_cmsData.notifications[${idx}].time=this.value" />
      <button class="btn sm danger" onclick="removeCmsNotif(${idx})">Xóa</button>
    </div>
  `).join('');
}
function addCmsFeedItem(){
  if(!_cmsData) return;
  _cmsData.feedItems.push({
    id: 'post-' + Date.now(),
    category: 'update',
    badgeVi: 'TIN TỨC MỚI',
    badgeEn: 'NEWS',
    titleVi: 'Tiêu đề bản cập nhật mới',
    titleEn: 'New Update Title',
    subtitleVi: 'Mô tả ngắn gọn',
    subtitleEn: 'Short subtitle',
    descriptionVi: 'Nội dung chi tiết bản cập nhật hoặc sự kiện server.',
    descriptionEn: 'Detailed update or event notes.',
    date: new Date().toLocaleDateString('vi-VN'),
    version: null,
    artwork: '/artworks/hero-update.jpg',
    highlightsVi: ['Thay đổi 1', 'Thay đổi 2'],
    highlightsEn: ['Change 1', 'Change 2'],
  });
  renderCmsFeedEditor();
}
function removeCmsFeed(idx){
  if(!_cmsData) return;
  _cmsData.feedItems.splice(idx, 1);
  renderCmsFeedEditor();
}
function moveCmsFeed(idx, dir){
  if(!_cmsData) return;
  const target = idx + dir;
  if(target < 0 || target >= _cmsData.feedItems.length) return;
  const tmp = _cmsData.feedItems[idx];
  _cmsData.feedItems[idx] = _cmsData.feedItems[target];
  _cmsData.feedItems[target] = tmp;
  renderCmsFeedEditor();
}
function addCmsNotif(){
  if(!_cmsData) return;
  _cmsData.notifications.unshift({
    id: 'n-' + Date.now(),
    titleVi: 'Thông báo mới từ DFive Admin',
    titleEn: 'New announcement from DFive Admin',
    time: 'Vừa xong',
    unread: true,
  });
  renderCmsNotifEditor();
}
function removeCmsNotif(idx){
  if(!_cmsData) return;
  _cmsData.notifications.splice(idx, 1);
  renderCmsNotifEditor();
}
async function loadCms(){
  try{
    _cmsData = await fetch('/api/admin/launcher-cms').then(x=>x.json());
    document.getElementById('cmsIconLogo').value = _cmsData.iconLogoUrl || '';
    document.getElementById('cmsWordmarkLogo').value = _cmsData.wordmarkLogoUrl || '';
    document.getElementById('cmsSplashBg').value = _cmsData.splashBackgroundUrl || '';
    document.getElementById('cmsBrandName').value = _cmsData.brandName || '';
    document.getElementById('cmsServerName').value = _cmsData.serverName || '';
    document.getElementById('cmsServerHost').value = _cmsData.serverHost || '';
    document.getElementById('cmsAuthApiUrl').value = _cmsData.authApiUrl || '';
    document.getElementById('cmsServerPort').value = _cmsData.serverPort || 30120;
    document.getElementById('cmsMaxPlayers').value = _cmsData.maxPlayers || 200;
    document.getElementById('cmsPlayVi').value = _cmsData.playButtonTextVi || 'CHƠI NGAY';
    document.getElementById('cmsPlayEn').value = _cmsData.playButtonTextEn || 'PLAY NOW';
    document.getElementById('cmsDiscord').value = _cmsData.discordUrl || '';
    document.getElementById('cmsWebsite').value = _cmsData.websiteUrl || '';
    document.getElementById('cmsMaint').checked = !!_cmsData.maintenanceMode;
    document.getElementById('cmsMaintMsg').value = _cmsData.maintenanceMessageVi || '';
    const rpc = _cmsData.discordRpc || {};
    document.getElementById('cmsRpcEnabled').checked = rpc.enabled !== false;
    document.getElementById('cmsRpcAppId').value = rpc.appId || '';
    document.getElementById('cmsRpcDetails').value = rpc.details || '{serverName}';
    document.getElementById('cmsRpcState').value = rpc.state || '{players}/{maxPlayers} đang chơi • DFive Launcher';
    document.getElementById('cmsRpcLargeImg').value = rpc.largeImageKey || 'dfive_logo';
    document.getElementById('cmsRpcLargeText').value = rpc.largeImageText || 'Dual Fate Roleplay • DFive';
    document.getElementById('cmsRpcSmallImg').value = rpc.smallImageKey || '';
    document.getElementById('cmsRpcSmallText').value = rpc.smallImageText || 'DFive Launcher';
    document.getElementById('cmsRpcBtn1Label').value = rpc.button1Label || '';
    document.getElementById('cmsRpcBtn1Url').value = rpc.button1Url || '';
    document.getElementById('cmsRpcBtn2Label').value = rpc.button2Label || '';
    document.getElementById('cmsRpcBtn2Url').value = rpc.button2Url || '';
    syncCmsPreviews();
    renderCmsFeedEditor();
    renderCmsNotifEditor();
  }catch(e){
    toast('Không thể tải Launcher CMS: ' + e, true);
  }
}
async function saveCms(){
  if(!_cmsData) return;
  _cmsData.iconLogoUrl = document.getElementById('cmsIconLogo').value.trim();
  _cmsData.wordmarkLogoUrl = document.getElementById('cmsWordmarkLogo').value.trim();
  _cmsData.splashBackgroundUrl = document.getElementById('cmsSplashBg').value.trim();
  _cmsData.brandName = document.getElementById('cmsBrandName').value.trim() || 'DFive';
  _cmsData.serverName = document.getElementById('cmsServerName').value.trim() || 'Dual Fate Roleplay • DFive';
  _cmsData.serverHost = document.getElementById('cmsServerHost').value.trim() || '127.0.0.1';
  _cmsData.authApiUrl = document.getElementById('cmsAuthApiUrl').value.trim().replace(/\/+$/, '');
  _cmsData.serverPort = Number(document.getElementById('cmsServerPort').value) || 30120;
  _cmsData.maxPlayers = Number(document.getElementById('cmsMaxPlayers').value) || 200;
  _cmsData.playButtonTextVi = document.getElementById('cmsPlayVi').value.trim() || 'CHƠI NGAY';
  _cmsData.playButtonTextEn = document.getElementById('cmsPlayEn').value.trim() || 'PLAY NOW';
  _cmsData.discordUrl = document.getElementById('cmsDiscord').value.trim();
  _cmsData.websiteUrl = document.getElementById('cmsWebsite').value.trim();
  _cmsData.maintenanceMode = document.getElementById('cmsMaint').checked;
  _cmsData.maintenanceMessageVi = document.getElementById('cmsMaintMsg').value.trim();
  _cmsData.discordRpc = {
    enabled: document.getElementById('cmsRpcEnabled').checked,
    appId: document.getElementById('cmsRpcAppId').value.trim(),
    details: document.getElementById('cmsRpcDetails').value.trim() || '{serverName}',
    state: document.getElementById('cmsRpcState').value.trim() || '{players}/{maxPlayers} đang chơi • DFive Launcher',
    largeImageKey: document.getElementById('cmsRpcLargeImg').value.trim(),
    largeImageText: document.getElementById('cmsRpcLargeText').value.trim(),
    smallImageKey: document.getElementById('cmsRpcSmallImg').value.trim(),
    smallImageText: document.getElementById('cmsRpcSmallText').value.trim(),
    button1Label: document.getElementById('cmsRpcBtn1Label').value.trim(),
    button1Url: document.getElementById('cmsRpcBtn1Url').value.trim(),
    button2Label: document.getElementById('cmsRpcBtn2Label').value.trim(),
    button2Url: document.getElementById('cmsRpcBtn2Url').value.trim(),
  };
  const r = await fetch('/api/admin/launcher-cms', {
    method: 'POST',
    headers: {'Content-Type': 'application/json'},
    body: JSON.stringify(_cmsData),
  }).then(x=>x.json());
  toast(r.message, !r.ok);
}
async function resetCms(){
  if(!confirm('Khôi phục toàn bộ Logo, Ảnh nền và Tin tức về mặc định?')) return;
  const r = await fetch('/api/admin/launcher-cms/reset', {method:'POST'}).then(x=>x.json());
  toast(r.message, !r.ok);
  await loadCms();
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

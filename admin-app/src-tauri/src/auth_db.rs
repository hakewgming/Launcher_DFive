use crate::admin_config::read_admin_config_sync;
use mysql::prelude::*;
use mysql::{params, Conn, OptsBuilder};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

pub const AUTH_DB_NAME: &str = "dfive_auth";
const SESSION_TTL_SECS: u64 = 30 * 24 * 3600; // 30 days
const PLAY_TICKET_TTL_SECS: u64 = 5 * 60; // 5 minutes

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthUserInfo {
    pub id: u64,
    pub username: String,
    pub email: String,
    pub is_banned: bool,
    pub ban_reason: String,
    pub last_ip: String,
    pub last_login: u64,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthResponse {
    pub token: String,
    pub user: AuthUserInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayTicketInfo {
    pub account_id: u64,
    pub username: String,
    pub ip: String,
    pub expires_at: u64,
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn now_nanos() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

fn random_hex(seed: &str) -> String {
    let mut h = Sha256::new();
    h.update(seed.as_bytes());
    h.update(now_nanos().to_le_bytes());
    h.update(std::process::id().to_le_bytes());
    hex::encode(h.finalize())
}

fn hash_password(salt: &str, password: &str) -> String {
    // Iterative salted SHA-256 stretching
    let mut current = format!("dfive_auth_v1:{salt}:{password}");
    for _ in 0..4096 {
        let mut h = Sha256::new();
        h.update(current.as_bytes());
        current = hex::encode(h.finalize());
    }
    current
}

/// Parses `mysql://user:pass@host:port/db?...` into (host, port, user, pass)
fn parse_mysql_conn_str(raw: &str) -> (String, u16, String, String) {
    let trimmed = raw.trim();
    let without_scheme = trimmed
        .strip_prefix("mysql://")
        .or_else(|| trimmed.strip_prefix("mariadb://"))
        .unwrap_or(trimmed);
    let authority = without_scheme
        .split(['/', '?'])
        .next()
        .unwrap_or("localhost");

    let (creds, host_port) = match authority.rsplit_once('@') {
        Some((c, hp)) => (c, hp),
        None => ("root", authority),
    };

    let (user, pass) = match creds.split_once(':') {
        Some((u, p)) => (u.to_string(), p.to_string()),
        None => (
            if creds.is_empty() {
                "root".to_string()
            } else {
                creds.to_string()
            },
            String::new(),
        ),
    };

    let (host, port) = match host_port.rsplit_once(':') {
        Some((h, p)) => (
            if h.is_empty() {
                "127.0.0.1".to_string()
            } else {
                h.to_string()
            },
            p.parse::<u16>().unwrap_or(3306),
        ),
        None => (
            if host_port.is_empty() {
                "127.0.0.1".to_string()
            } else {
                host_port.to_string()
            },
            3306,
        ),
    };

    (host, port, user, pass)
}

fn open_auth_conn() -> Result<Conn, String> {
    let cfg = read_admin_config_sync();
    let (host, port, user, pass) = parse_mysql_conn_str(&cfg.mysql_connection_string);

    let opts = OptsBuilder::new()
        .ip_or_hostname(Some(host.clone()))
        .tcp_port(port)
        .user(Some(user.clone()))
        .pass(if pass.is_empty() { None } else { Some(pass) });

    let mut conn = Conn::new(opts).map_err(|e| {
        format!(
            "Không thể kết nối MySQL ({user}@{host}:{port}): {e}. Hãy kiểm tra XAMPP/MariaDB đang chạy và chuỗi MySQL trong tab Bảo mật!"
        )
    })?;

    conn.query_drop(format!(
        "CREATE DATABASE IF NOT EXISTS `{AUTH_DB_NAME}` CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci"
    ))
    .map_err(|e| format!("Lỗi tạo database {AUTH_DB_NAME}: {e}"))?;

    conn.query_drop(format!("USE `{AUTH_DB_NAME}`"))
        .map_err(|e| format!("Lỗi chọn database {AUTH_DB_NAME}: {e}"))?;

    conn.query_drop(
        r"CREATE TABLE IF NOT EXISTS `dfive_accounts` (
            `id` BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
            `username` VARCHAR(32) NOT NULL UNIQUE,
            `email` VARCHAR(128) NOT NULL DEFAULT '',
            `password_salt` VARCHAR(64) NOT NULL,
            `password_hash` VARCHAR(128) NOT NULL,
            `is_banned` TINYINT(1) NOT NULL DEFAULT 0,
            `ban_reason` VARCHAR(255) NOT NULL DEFAULT '',
            `last_ip` VARCHAR(64) NOT NULL DEFAULT '',
            `last_login` BIGINT UNSIGNED NOT NULL DEFAULT 0,
            `created_at` BIGINT UNSIGNED NOT NULL DEFAULT 0
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci",
    )
    .map_err(|e| format!("Lỗi tạo bảng dfive_accounts: {e}"))?;

    conn.query_drop(
        r"CREATE TABLE IF NOT EXISTS `dfive_sessions` (
            `token` VARCHAR(128) NOT NULL PRIMARY KEY,
            `account_id` BIGINT UNSIGNED NOT NULL,
            `ip` VARCHAR(64) NOT NULL DEFAULT '',
            `created_at` BIGINT UNSIGNED NOT NULL DEFAULT 0,
            `expires_at` BIGINT UNSIGNED NOT NULL DEFAULT 0,
            INDEX `idx_account_id` (`account_id`)
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci",
    )
    .map_err(|e| format!("Lỗi tạo bảng dfive_sessions: {e}"))?;

    conn.query_drop(
        r"CREATE TABLE IF NOT EXISTS `dfive_play_tickets` (
            `id` BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
            `account_id` BIGINT UNSIGNED NOT NULL,
            `username` VARCHAR(32) NOT NULL,
            `ip` VARCHAR(64) NOT NULL,
            `expires_at` BIGINT UNSIGNED NOT NULL,
            INDEX `idx_ip_exp` (`ip`, `expires_at`)
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci",
    )
    .map_err(|e| format!("Lỗi tạo bảng dfive_play_tickets: {e}"))?;

    Ok(conn)
}

fn validate_username(raw: &str) -> Result<String, String> {
    let u = raw.trim();
    if u.len() < 3 || u.len() > 24 {
        return Err("Tên đăng nhập phải từ 3 đến 24 ký tự.".to_string());
    }
    if !u
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
    {
        return Err("Tên đăng nhập chỉ được chứa chữ cái, số và ký tự _ - .".to_string());
    }
    Ok(u.to_string())
}

fn issue_session(conn: &mut Conn, account_id: u64, ip: &str) -> Result<String, String> {
    let now = now_unix();
    let expires = now + SESSION_TTL_SECS;
    let token = random_hex(&format!("sess:{account_id}:{ip}"));
    conn.exec_drop(
        "INSERT INTO `dfive_sessions` (`token`, `account_id`, `ip`, `created_at`, `expires_at`) VALUES (:token, :aid, :ip, :now, :exp)",
        params! {
            "token" => &token,
            "aid" => account_id,
            "ip" => ip,
            "now" => now,
            "exp" => expires,
        },
    )
    .map_err(|e| format!("Lỗi tạo phiên đăng nhập: {e}"))?;
    Ok(token)
}

pub fn register_account(
    username: &str,
    password: &str,
    email: Option<&str>,
    ip: &str,
) -> Result<AuthResponse, String> {
    let uname = validate_username(username)?;
    if password.len() < 6 {
        return Err("Mật khẩu phải có ít nhất 6 ký tự.".to_string());
    }
    let clean_email = email.unwrap_or("").trim().to_string();
    if !clean_email.is_empty() && (!clean_email.contains('@') || clean_email.len() > 120) {
        return Err("Email không hợp lệ.".to_string());
    }

    let mut conn = open_auth_conn()?;

    let exists: Option<u64> = conn
        .exec_first(
            "SELECT `id` FROM `dfive_accounts` WHERE LOWER(`username`) = LOWER(:u) LIMIT 1",
            params! { "u" => &uname },
        )
        .map_err(|e| format!("Lỗi kiểm tra tài khoản: {e}"))?;

    if exists.is_some() {
        return Err("Tên đăng nhập này đã có người sử dụng.".to_string());
    }

    let now = now_unix();
    let salt = random_hex(&format!("salt:{uname}"));
    let pass_hash = hash_password(&salt, password);

    conn.exec_drop(
        "INSERT INTO `dfive_accounts` (`username`, `email`, `password_salt`, `password_hash`, `is_banned`, `ban_reason`, `last_ip`, `last_login`, `created_at`) VALUES (:u, :em, :salt, :ph, 0, '', :ip, :now, :now)",
        params! {
            "u" => &uname,
            "em" => &clean_email,
            "salt" => &salt,
            "ph" => &pass_hash,
            "ip" => ip,
            "now" => now,
        },
    )
    .map_err(|e| format!("Lỗi tạo tài khoản trong MySQL: {e}"))?;

    let account_id = conn.last_insert_id();
    let token = issue_session(&mut conn, account_id, ip)?;

    Ok(AuthResponse {
        token,
        user: AuthUserInfo {
            id: account_id,
            username: uname,
            email: clean_email,
            is_banned: false,
            ban_reason: String::new(),
            last_ip: ip.to_string(),
            last_login: now,
            created_at: now,
        },
    })
}

pub fn login_account(username: &str, password: &str, ip: &str) -> Result<AuthResponse, String> {
    let uname = username.trim();
    if uname.is_empty() || password.is_empty() {
        return Err("Vui lòng nhập đầy đủ tên đăng nhập và mật khẩu.".to_string());
    }

    let mut conn = open_auth_conn()?;
    let row: Option<(u64, String, String, String, String, u8, String, u64)> = conn
        .exec_first(
            "SELECT `id`, `username`, `email`, `password_salt`, `password_hash`, `is_banned`, `ban_reason`, `created_at` FROM `dfive_accounts` WHERE LOWER(`username`) = LOWER(:u) LIMIT 1",
            params! { "u" => uname },
        )
        .map_err(|e| format!("Lỗi truy vấn tài khoản: {e}"))?;

    let (id, real_uname, email, salt, stored_hash, is_banned_u8, ban_reason, created_at) =
        row.ok_or_else(|| "Sai tên đăng nhập hoặc mật khẩu.".to_string())?;

    let computed = hash_password(&salt, password);
    if computed != stored_hash {
        return Err("Sai tên đăng nhập hoặc mật khẩu.".to_string());
    }

    if is_banned_u8 != 0 {
        let reason_txt = if ban_reason.trim().is_empty() {
            "Tài khoản của bạn đã bị khóa bởi quản trị viên.".to_string()
        } else {
            format!("Tài khoản đã bị khóa: {ban_reason}")
        };
        return Err(reason_txt);
    }

    let now = now_unix();
    let _ = conn.exec_drop(
        "UPDATE `dfive_accounts` SET `last_login` = :now, `last_ip` = :ip WHERE `id` = :id",
        params! { "now" => now, "ip" => ip, "id" => id },
    );

    let token = issue_session(&mut conn, id, ip)?;
    Ok(AuthResponse {
        token,
        user: AuthUserInfo {
            id,
            username: real_uname,
            email,
            is_banned: false,
            ban_reason,
            last_ip: ip.to_string(),
            last_login: now,
            created_at,
        },
    })
}

pub fn validate_session(token: &str) -> Result<AuthUserInfo, String> {
    let tok = token.trim();
    if tok.is_empty() {
        return Err("Thiếu phiên đăng nhập.".to_string());
    }
    let mut conn = open_auth_conn()?;
    let now = now_unix();

    let row: Option<(u64, String, String, u8, String, String, u64, u64, u64)> = conn
        .exec_first(
            r"SELECT a.`id`, a.`username`, a.`email`, a.`is_banned`, a.`ban_reason`, a.`last_ip`, a.`last_login`, a.`created_at`, s.`expires_at`
              FROM `dfive_sessions` s
              INNER JOIN `dfive_accounts` a ON a.`id` = s.`account_id`
              WHERE s.`token` = :tok
              LIMIT 1",
            params! { "tok" => tok },
        )
        .map_err(|e| format!("Lỗi xác thực phiên: {e}"))?;

    let (id, username, email, is_banned_u8, ban_reason, last_ip, last_login, created_at, expires_at) =
        row.ok_or_else(|| "Phiên đăng nhập không hợp lệ hoặc đã hết hạn.".to_string())?;

    if expires_at < now {
        let _ = conn.exec_drop(
            "DELETE FROM `dfive_sessions` WHERE `token` = :tok",
            params! { "tok" => tok },
        );
        return Err("Phiên đăng nhập đã hết hạn. Vui lòng đăng nhập lại.".to_string());
    }

    if is_banned_u8 != 0 {
        let reason_txt = if ban_reason.trim().is_empty() {
            "Tài khoản đã bị khóa bởi quản trị viên.".to_string()
        } else {
            format!("Tài khoản đã bị khóa: {ban_reason}")
        };
        return Err(reason_txt);
    }

    Ok(AuthUserInfo {
        id,
        username,
        email,
        is_banned: false,
        ban_reason,
        last_ip,
        last_login,
        created_at,
    })
}

pub fn logout_session(token: &str) -> Result<(), String> {
    let tok = token.trim();
    if tok.is_empty() {
        return Ok(());
    }
    let mut conn = open_auth_conn()?;
    let _ = conn.exec_drop(
        "DELETE FROM `dfive_sessions` WHERE `token` = :tok",
        params! { "tok" => tok },
    );
    Ok(())
}

pub fn change_own_password(
    token: &str,
    old_password: &str,
    new_password: &str,
) -> Result<(), String> {
    if new_password.len() < 6 {
        return Err("Mật khẩu mới phải có ít nhất 6 ký tự.".to_string());
    }
    let user = validate_session(token)?;
    let mut conn = open_auth_conn()?;

    let row: Option<(String, String)> = conn
        .exec_first(
            "SELECT `password_salt`, `password_hash` FROM `dfive_accounts` WHERE `id` = :id LIMIT 1",
            params! { "id" => user.id },
        )
        .map_err(|e| e.to_string())?;

    let (salt, stored_hash) = row.ok_or_else(|| "Không tìm thấy tài khoản.".to_string())?;
    if hash_password(&salt, old_password) != stored_hash {
        return Err("Mật khẩu hiện tại không đúng.".to_string());
    }

    let new_salt = random_hex(&format!("salt:{}:{}", user.username, now_unix()));
    let new_hash = hash_password(&new_salt, new_password);
    conn.exec_drop(
        "UPDATE `dfive_accounts` SET `password_salt` = :s, `password_hash` = :h WHERE `id` = :id",
        params! { "s" => &new_salt, "h" => &new_hash, "id" => user.id },
    )
    .map_err(|e| format!("Lỗi cập nhật mật khẩu: {e}"))?;

    Ok(())
}

pub fn create_play_ticket(token: &str, ip: &str) -> Result<PlayTicketInfo, String> {
    let user = validate_session(token)?;
    let mut conn = open_auth_conn()?;
    let now = now_unix();
    let expires_at = now + PLAY_TICKET_TTL_SECS;

    // Clean expired tickets
    let _ = conn.exec_drop(
        "DELETE FROM `dfive_play_tickets` WHERE `expires_at` < :now",
        params! { "now" => now },
    );

    conn.exec_drop(
        "INSERT INTO `dfive_play_tickets` (`account_id`, `username`, `ip`, `expires_at`) VALUES (:aid, :u, :ip, :exp)",
        params! {
            "aid" => user.id,
            "u" => &user.username,
            "ip" => ip,
            "exp" => expires_at,
        },
    )
    .map_err(|e| format!("Lỗi tạo vé kết nối FXServer: {e}"))?;

    let _ = conn.exec_drop(
        "UPDATE `dfive_accounts` SET `last_ip` = :ip, `last_login` = :now WHERE `id` = :id",
        params! { "ip" => ip, "now" => now, "id" => user.id },
    );

    Ok(PlayTicketInfo {
        account_id: user.id,
        username: user.username,
        ip: ip.to_string(),
        expires_at,
    })
}

pub fn admin_list_accounts(search: Option<&str>) -> Result<Vec<AuthUserInfo>, String> {
    let mut conn = open_auth_conn()?;
    let rows: Vec<(u64, String, String, u8, String, String, u64, u64)> =
        if let Some(q) = search.map(|s| s.trim()).filter(|s| !s.is_empty()) {
            let like = format!("%{q}%");
            conn.exec(
                "SELECT `id`, `username`, `email`, `is_banned`, `ban_reason`, `last_ip`, `last_login`, `created_at` FROM `dfive_accounts` WHERE `username` LIKE :q OR `email` LIKE :q ORDER BY `id` DESC LIMIT 200",
                params! { "q" => &like },
            )
            .map_err(|e| format!("Lỗi tải danh sách tài khoản: {e}"))?
        } else {
            conn.query(
                "SELECT `id`, `username`, `email`, `is_banned`, `ban_reason`, `last_ip`, `last_login`, `created_at` FROM `dfive_accounts` ORDER BY `id` DESC LIMIT 200",
            )
            .map_err(|e| format!("Lỗi tải danh sách tài khoản: {e}"))?
        };

    Ok(rows
        .into_iter()
        .map(
            |(id, username, email, is_banned, ban_reason, last_ip, last_login, created_at)| {
                AuthUserInfo {
                    id,
                    username,
                    email,
                    is_banned: is_banned != 0,
                    ban_reason,
                    last_ip,
                    last_login,
                    created_at,
                }
            },
        )
        .collect())
}

pub fn admin_set_ban(account_id: u64, banned: bool, reason: &str) -> Result<String, String> {
    let mut conn = open_auth_conn()?;
    let clean_reason = if banned { reason.trim() } else { "" };
    conn.exec_drop(
        "UPDATE `dfive_accounts` SET `is_banned` = :b, `ban_reason` = :r WHERE `id` = :id",
        params! {
            "b" => if banned { 1u8 } else { 0u8 },
            "r" => clean_reason,
            "id" => account_id,
        },
    )
    .map_err(|e| format!("Lỗi cập nhật trạng thái khóa: {e}"))?;

    if banned {
        let _ = conn.exec_drop(
            "DELETE FROM `dfive_sessions` WHERE `account_id` = :id",
            params! { "id" => account_id },
        );
        let _ = conn.exec_drop(
            "DELETE FROM `dfive_play_tickets` WHERE `account_id` = :id",
            params! { "id" => account_id },
        );
    }

    let last_ip: Option<String> = conn
        .exec_first(
            "SELECT `last_ip` FROM `dfive_accounts` WHERE `id` = :id LIMIT 1",
            params! { "id" => account_id },
        )
        .unwrap_or(None);

    Ok(last_ip.unwrap_or_default())
}

pub fn admin_reset_password(account_id: u64, new_password: &str) -> Result<(), String> {
    if new_password.len() < 6 {
        return Err("Mật khẩu mới phải có ít nhất 6 ký tự.".to_string());
    }
    let mut conn = open_auth_conn()?;
    let new_salt = random_hex(&format!("admin_reset:{account_id}"));
    let new_hash = hash_password(&new_salt, new_password);
    conn.exec_drop(
        "UPDATE `dfive_accounts` SET `password_salt` = :s, `password_hash` = :h WHERE `id` = :id",
        params! { "s" => &new_salt, "h" => &new_hash, "id" => account_id },
    )
    .map_err(|e| format!("Lỗi đặt lại mật khẩu: {e}"))?;
    let _ = conn.exec_drop(
        "DELETE FROM `dfive_sessions` WHERE `account_id` = :id",
        params! { "id" => account_id },
    );
    Ok(())
}

pub fn admin_delete_account(account_id: u64) -> Result<(), String> {
    let mut conn = open_auth_conn()?;
    let _ = conn.exec_drop(
        "DELETE FROM `dfive_sessions` WHERE `account_id` = :id",
        params! { "id" => account_id },
    );
    let _ = conn.exec_drop(
        "DELETE FROM `dfive_play_tickets` WHERE `account_id` = :id",
        params! { "id" => account_id },
    );
    conn.exec_drop(
        "DELETE FROM `dfive_accounts` WHERE `id` = :id",
        params! { "id" => account_id },
    )
    .map_err(|e| format!("Lỗi xóa tài khoản: {e}"))?;
    Ok(())
}

/// Lightweight health check for `/api/public/health` (never exposes credentials).
pub fn check_db_health() -> Result<(), String> {
    let mut conn = open_auth_conn()?;
    let _: Option<u8> = conn
        .query_first("SELECT 1")
        .map_err(|e| format!("MySQL query failed: {e}"))?;
    Ok(())
}


use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredAccount {
    id: String,
    username: String,
    display_name: String,
    role: String,
    salt: String,
    password_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalAuthResponse {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub role: String,
    pub token: String,
}

fn accounts_file_path() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("DFiveLauncher").join("accounts.json")
}

fn load_accounts() -> Vec<StoredAccount> {
    let path = accounts_file_path();
    if !path.exists() {
        return Vec::new();
    }
    fs::read_to_string(&path)
        .ok()
        .and_then(|raw| serde_json::from_str::<Vec<StoredAccount>>(&raw).ok())
        .unwrap_or_default()
}

fn save_accounts(accounts: &[StoredAccount]) -> Result<(), String> {
    let path = accounts_file_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(accounts).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| e.to_string())
}

fn hash_password(salt: &str, password: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(format!("dfive_v1:{salt}:{password}"));
    hex::encode(hasher.finalize())
}

fn make_session_token(username: &str) -> String {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut hasher = Sha256::new();
    hasher.update(format!("dfive_session:{username}:{ts}"));
    format!("dfive_{}", &hex::encode(hasher.finalize())[..32])
}

#[tauri::command]
pub fn register_local_account(
    username: String,
    password: String,
    display_name: Option<String>,
) -> Result<LocalAuthResponse, String> {
    let clean_user = username.trim().to_string();
    if clean_user.len() < 3 {
        return Err("Tên đăng nhập phải có ít nhất 3 ký tự.".to_string());
    }
    if password.len() < 6 {
        return Err("Mật khẩu phải có ít nhất 6 ký tự.".to_string());
    }

    let mut accounts = load_accounts();
    if accounts
        .iter()
        .any(|a| a.username.eq_ignore_ascii_case(&clean_user))
    {
        return Err("Tài khoản này đã tồn tại.".to_string());
    }

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let salt = format!("s_{ts}");
    let id = format!("df_{ts}");
    let display = display_name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| clean_user.clone());

    let account = StoredAccount {
        id: id.clone(),
        username: clean_user.clone(),
        display_name: display.clone(),
        role: if accounts.is_empty() {
            "Admin • Server Owner".to_string()
        } else {
            "Citizen".to_string()
        },
        salt: salt.clone(),
        password_hash: hash_password(&salt, &password),
    };

    let role = account.role.clone();
    accounts.push(account);
    save_accounts(&accounts)?;

    Ok(LocalAuthResponse {
        id,
        username: clean_user.clone(),
        display_name: display,
        role,
        token: make_session_token(&clean_user),
    })
}

#[tauri::command]
pub fn login_local_account(
    username: String,
    password: String,
) -> Result<LocalAuthResponse, String> {
    let clean_user = username.trim();
    let accounts = load_accounts();
    let found = accounts
        .into_iter()
        .find(|a| a.username.eq_ignore_ascii_case(clean_user))
        .ok_or_else(|| {
            "Không tìm thấy tài khoản. Hãy chuyển sang tab Đăng ký để tạo tài khoản mới."
                .to_string()
        })?;

    let expected = hash_password(&found.salt, &password);
    if expected != found.password_hash {
        return Err("Sai mật khẩu. Vui lòng thử lại.".to_string());
    }

    Ok(LocalAuthResponse {
        id: found.id,
        username: found.username.clone(),
        display_name: found.display_name,
        role: found.role,
        token: make_session_token(&found.username),
    })
}

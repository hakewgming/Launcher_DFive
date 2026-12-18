use crate::admin_config::{read_admin_config_sync, write_admin_config_sync};
use crate::fxserver::list_top_resources;
use futures_util::StreamExt;
use mysql::prelude::*;
use mysql::{Conn, OptsBuilder};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};
use zip::ZipArchive;

pub const TXADMIN_RECIPES_INDEX_URL: &str =
    "https://raw.githubusercontent.com/citizenfx/txAdmin-recipes/refs/heads/main/indexv4.json";
pub const QBCORE_RECIPE_URL: &str =
    "https://raw.githubusercontent.com/qbcore-framework/txAdminRecipe/main/qbcore.yaml";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PopularRecipe {
    pub name: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub description: String,
    pub url: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub game: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedRecipeSummary {
    pub engine: i64,
    pub onesync: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub task_count: usize,
    pub needs_database: bool,
    pub variables: HashMap<String, String>,
    pub task_previews: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeploymentLocation {
    pub deployment_id: String,
    pub base_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecipeDeployRequest {
    pub raw_yaml: String,
    pub server_name: String,
    pub deployment_id: String,
    pub base_path: String,
    pub sv_license: String,
    pub max_clients: u32,
    pub port: u16,
    pub github_token: Option<String>,
    pub db_host: Option<String>,
    pub db_port: Option<u16>,
    pub db_username: Option<String>,
    pub db_password: Option<String>,
    pub db_name: Option<String>,
    pub db_delete: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecipeProgressPayload {
    pub step: usize,
    pub total: usize,
    pub percent: f64,
    pub action: String,
    pub detail: String,
    pub status: String, // "running" | "done" | "error"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecipeDeployResult {
    pub base_path: String,
    pub deployment_id: String,
    pub onesync: String,
    pub resources_count: usize,
    pub message: String,
}

fn emit_progress(
    app: &AppHandle,
    step: usize,
    total: usize,
    action: &str,
    detail: &str,
    status: &str,
) {
    let percent = if total == 0 {
        100.0
    } else {
        ((step as f64 / total as f64) * 100.0).min(100.0)
    };
    let _ = app.emit(
        "recipe-progress",
        RecipeProgressPayload {
            step,
            total,
            percent,
            action: action.to_string(),
            detail: detail.to_string(),
            status: status.to_string(),
        },
    );
}

fn fallback_popular_recipes() -> Vec<PopularRecipe> {
    vec![
        PopularRecipe {
            name: "FiveM Basic Server (CFX Default)".to_string(),
            author: "Cfx.re".to_string(),
            version: "1.0".to_string(),
            description: "A minimal server without framework, with just the config required to run a FiveM server.".to_string(),
            url: "https://raw.githubusercontent.com/citizenfx/txAdmin-recipes/main/cfx_default.yaml".to_string(),
            tags: vec!["FIVEM".to_string()],
            game: "fivem".to_string(),
        },
        PopularRecipe {
            name: "QBCore Framework".to_string(),
            author: "QBCore Framework".to_string(),
            version: "latest".to_string(),
            description: "Full QBCore Roleplay recipe (~90 tasks): qb-core, jobs, inventory, multicharacter, housing, vehicles & SQL schema.".to_string(),
            url: QBCORE_RECIPE_URL.to_string(),
            tags: vec!["ROLEPLAY".to_string(), "FIVEM".to_string()],
            game: "fivem".to_string(),
        },
        PopularRecipe {
            name: "ESX Legacy".to_string(),
            author: "ESX Framework".to_string(),
            version: "latest".to_string(),
            description: "The official recipe of the most popular FiveM RP framework, containing Jobs, Housing, Vehicles & more.".to_string(),
            url: "https://raw.githubusercontent.com/esx-framework/ESX-Recipe/main/esx_legacy.yaml".to_string(),
            tags: vec!["ROLEPLAY".to_string(), "FIVEM".to_string()],
            game: "fivem".to_string(),
        },
        PopularRecipe {
            name: "Qbox".to_string(),
            author: "Qbox Project".to_string(),
            version: "latest".to_string(),
            description: "The most modern and optimized framework, compatible with QBCore resources.".to_string(),
            url: "https://raw.githubusercontent.com/Qbox-project/txAdminRecipe/main/qbox.yaml".to_string(),
            tags: vec!["ROLEPLAY".to_string(), "FIVEM".to_string()],
            game: "fivem".to_string(),
        },
    ]
}

#[tauri::command]
pub async fn fetch_popular_recipes() -> Result<Vec<PopularRecipe>, String> {
    let client = reqwest::Client::builder()
        .user_agent("DFive-RecipeDeployer/1.0")
        .timeout(Duration::from_secs(12))
        .build()
        .map_err(|e| e.to_string())?;

    let mut list: Vec<PopularRecipe> = match client.get(TXADMIN_RECIPES_INDEX_URL).send().await {
        Ok(resp) if resp.status().is_success() => {
            let val: serde_json::Value = resp
                .json()
                .await
                .unwrap_or_else(|_| serde_json::Value::Array(vec![]));
            let arr = if let Some(a) = val.as_array() {
                a.clone()
            } else if let Some(a) = val.get("recipes").and_then(|v| v.as_array()) {
                a.clone()
            } else {
                vec![]
            };

            arr.into_iter()
                .filter_map(|item| {
                    let name = item.get("name")?.as_str()?.to_string();
                    let url = item.get("url")?.as_str()?.to_string();
                    let author = item
                        .get("author")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let version = item
                        .get("version")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let description = item
                        .get("description")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let game = item
                        .get("game")
                        .and_then(|v| v.as_str())
                        .unwrap_or("fivem")
                        .to_string();
                    let tags = item
                        .get("tags")
                        .and_then(|v| v.as_array())
                        .map(|a| {
                            a.iter()
                                .filter_map(|t| t.as_str().map(|s| s.to_string()))
                                .collect()
                        })
                        .unwrap_or_else(|| vec![game.to_uppercase()]);

                    Some(PopularRecipe {
                        name,
                        author,
                        version,
                        description,
                        url,
                        tags,
                        game,
                    })
                })
                .collect()
        }
        _ => fallback_popular_recipes(),
    };

    if list.is_empty() {
        list = fallback_popular_recipes();
    }

    // Ensure QBCore Framework is always included in Popular Recipes
    let has_qbcore = list.iter().any(|r| {
        r.url.eq_ignore_ascii_case(QBCORE_RECIPE_URL)
            || r.name.to_lowercase().contains("qbcore")
    });
    if !has_qbcore {
        let qb = PopularRecipe {
            name: "QBCore Framework".to_string(),
            author: "QBCore Framework".to_string(),
            version: "latest".to_string(),
            description: "Official QBCore Framework recipe (~90 tasks): full Roleplay base, jobs, inventory, housing, vehicles & SQL database.".to_string(),
            url: QBCORE_RECIPE_URL.to_string(),
            tags: vec!["ROLEPLAY".to_string(), "FIVEM".to_string()],
            game: "fivem".to_string(),
        };
        let insert_idx = list.len().min(2);
        list.insert(insert_idx, qb);
    }

    Ok(list)
}

#[tauri::command]
pub async fn fetch_recipe_yaml(url: String) -> Result<String, String> {
    let clean = url.trim();
    if !clean.starts_with("http://") && !clean.starts_with("https://") {
        return Err("URL file YAML phải bắt đầu bằng http:// hoặc https://".to_string());
    }
    let client = reqwest::Client::builder()
        .user_agent("DFive-RecipeDeployer/1.0")
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| e.to_string())?;

    let resp = client
        .get(clean)
        .send()
        .await
        .map_err(|e| format!("Không thể tải YAML từ {clean}: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("HTTP {} khi tải recipe YAML.", resp.status()));
    }
    resp.text().await.map_err(|e| e.to_string())
}

fn value_to_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Null => String::new(),
        other => other.to_string(),
    }
}

#[tauri::command]
pub fn parse_recipe_yaml(raw_yaml: String) -> Result<ParsedRecipeSummary, String> {
    let doc: serde_json::Value =
        serde_yaml::from_str(&raw_yaml).map_err(|e| format!("Lỗi cú pháp YAML: {e}"))?;

    let engine = doc
        .get("$engine")
        .and_then(|v| v.as_i64())
        .unwrap_or(3);
    if engine != 3 {
        return Err(format!(
            "Recipe $engine={engine} không được hỗ trợ (DFive RecipeDeployer hỗ trợ $engine: 3)."
        ));
    }

    let raw_onesync = doc
        .get("$onesync")
        .and_then(|v| v.as_str())
        .unwrap_or("on")
        .to_lowercase();
    let onesync = match raw_onesync.as_str() {
        "on" | "legacy" | "off" => raw_onesync,
        _ => "on".to_string(),
    };

    let name = doc
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("Custom Recipe")
        .to_string();
    let version = doc
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("1.0")
        .to_string();
    let author = doc
        .get("author")
        .and_then(|v| v.as_str())
        .unwrap_or("Unknown")
        .to_string();
    let description = doc
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let mut variables = HashMap::new();
    if let Some(vars_obj) = doc.get("variables").and_then(|v| v.as_object()) {
        for (k, v) in vars_obj {
            variables.insert(k.clone(), value_to_string(v));
        }
    }

    let tasks = doc
        .get("tasks")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "Recipe YAML thiếu mảng `tasks`.".to_string())?;

    let mut needs_database = false;
    let mut task_previews = Vec::new();
    for task in tasks {
        let action = task
            .get("action")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");
        if action == "connect_database" || action == "query_database" {
            needs_database = true;
        }
        let target = task
            .get("src")
            .or_else(|| task.get("dest"))
            .or_else(|| task.get("path"))
            .or_else(|| task.get("file"))
            .or_else(|| task.get("url"))
            .map(value_to_string)
            .unwrap_or_default();
        task_previews.push(format!("{action} {target}").trim().to_string());
    }

    Ok(ParsedRecipeSummary {
        engine,
        onesync,
        name,
        version,
        author,
        description,
        task_count: tasks.len(),
        needs_database,
        variables,
        task_previews,
    })
}

/// Generates txAdmin-compatible deploymentID & `<txDataPath>/<shortName>_<HEX6>.base`
#[tauri::command]
pub fn generate_deployment_location(
    tx_data_path: String,
    template_name: String,
) -> DeploymentLocation {
    let filtered: String = template_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        .collect();
    let short_name = if filtered.len() < 3 {
        "DumbName".to_string()
    } else {
        filtered
    };

    let unix_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let hex6 = format!("{:06X}", unix_secs & 0xFF_FFFF);
    let deployment_id = format!("{short_name}_{hex6}");

    let tx_root = PathBuf::from(&tx_data_path).join("txData");
    let base_path = tx_root.join(format!("{deployment_id}.base"));

    DeploymentLocation {
        deployment_id,
        base_path: base_path.to_string_lossy().to_string(),
    }
}

/// Strict Path Jail inside `base_root` — blocks `..`, absolute paths, and optionally root `./`
fn safe_resolve_path(base_root: &Path, raw_rel: &str, allow_root: bool) -> Result<PathBuf, String> {
    let normalized = raw_rel.trim().replace('\\', "/");
    let trimmed = normalized.trim_start_matches("./").trim_start_matches('/');

    if normalized.starts_with('/') || (normalized.len() >= 2 && normalized.as_bytes()[1] == b':') {
        return Err(format!(
            "Path jail từ chối đường dẫn tuyệt đối ngoài thư mục base: '{raw_rel}'"
        ));
    }

    let mut resolved = base_root.to_path_buf();
    let mut depth: usize = 0;

    for comp in Path::new(trimmed).components() {
        match comp {
            Component::CurDir => {}
            Component::Normal(seg) => {
                resolved.push(seg);
                depth += 1;
            }
            Component::ParentDir => {
                return Err(format!(
                    "Path jail chặn path traversal '..' trong đường dẫn: '{raw_rel}'"
                ));
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(format!("Path jail chặn đường dẫn gốc: '{raw_rel}'"));
            }
        }
    }

    if depth == 0 && !allow_root {
        return Err(format!(
            "Path jail cấm xóa hoặc di chuyển thư mục gốc './': '{raw_rel}'"
        ));
    }

    Ok(resolved)
}

fn interpolate_vars(input: &str, vars: &HashMap<String, String>) -> String {
    let mut result = input.to_string();
    for (k, v) in vars {
        let token = format!("{{{{{k}}}}}");
        if result.contains(&token) {
            result = result.replace(&token, v);
        }
    }
    result
}

fn parse_github_owner_repo(src: &str) -> Result<(String, String), String> {
    let cleaned = src
        .trim()
        .trim_start_matches("https://github.com/")
        .trim_start_matches("http://github.com/")
        .trim_start_matches("github.com/")
        .trim_end_matches('/')
        .trim_end_matches(".git");

    let parts: Vec<&str> = cleaned.split('/').filter(|s| !s.is_empty()).collect();
    if parts.len() < 2 {
        return Err(format!("Không thể tách owner/repo từ src: '{src}'"));
    }
    Ok((parts[0].to_string(), parts[1].to_string()))
}

async fn download_with_retry(
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    github_token: Option<&str>,
) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    let mut last_err = String::new();
    for attempt in 1..=3u32 {
        let mut req = client.get(url).header("User-Agent", "DFive-RecipeDeployer/1.0");
        if let Some(tok) = github_token {
            if !tok.trim().is_empty() && url.contains("github.com") {
                req = req.header("Authorization", format!("Bearer {}", tok.trim()));
            }
        }

        match req.send().await {
            Ok(resp) if resp.status().is_success() => {
                let mut file = File::create(dest).map_err(|e| e.to_string())?;
                let mut stream = resp.bytes_stream();
                let mut write_failed = None;
                while let Some(chunk) = stream.next().await {
                    match chunk {
                        Ok(bytes) => {
                            if let Err(e) = file.write_all(&bytes) {
                                write_failed = Some(e.to_string());
                                break;
                            }
                        }
                        Err(e) => {
                            write_failed = Some(e.to_string());
                            break;
                        }
                    }
                }
                drop(file); // Release Windows file lock immediately
                if let Some(err) = write_failed {
                    last_err = err;
                } else {
                    return Ok(());
                }
            }
            Ok(resp) => {
                let code = resp.status();
                if code.as_u16() == 403 {
                    return Err(format!(
                        "GitHub API trả về 403 Rate-Limit khi tải {url}. Hãy nhập GitHub Token ở Bước 5 rồi thử lại."
                    ));
                }
                last_err = format!("HTTP {code} khi tải {url}");
            }
            Err(e) => {
                last_err = format!("Lỗi mạng: {e}");
            }
        }

        if attempt < 3 {
            tokio::time::sleep(Duration::from_millis(700 * attempt as u64)).await;
        }
    }

    Err(format!("Tải thất bại sau 3 lần thử ({url}): {last_err}"))
}

fn extract_zip_with_options(
    zip_path: &Path,
    dest_dir: &Path,
    strip_top_dir: bool,
    subpath_filter: Option<&str>,
) -> Result<(), String> {
    let file = File::open(zip_path).map_err(|e| format!("Không thể mở zip: {e}"))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("Zip không hợp lệ: {e}"))?;
    fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;

    let norm_sub = subpath_filter.map(|s| {
        s.trim()
            .replace('\\', "/")
            .trim_start_matches("./")
            .trim_matches('/')
            .to_string()
    });

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let enclosed = match entry.enclosed_name() {
            Some(p) => p.to_path_buf(),
            None => continue,
        };

        let rel_path = if strip_top_dir {
            let mut comps = enclosed.components();
            comps.next();
            comps.as_path().to_path_buf()
        } else {
            enclosed
        };

        if rel_path.as_os_str().is_empty() {
            continue;
        }

        let final_rel = if let Some(ref sub) = norm_sub {
            if sub.is_empty() {
                rel_path
            } else {
                let rel_str = rel_path.to_string_lossy().replace('\\', "/");
                if rel_str == *sub {
                    continue;
                }
                let prefix = format!("{sub}/");
                if let Some(stripped) = rel_str.strip_prefix(&prefix) {
                    if stripped.is_empty() {
                        continue;
                    }
                    PathBuf::from(stripped)
                } else {
                    continue;
                }
            }
        } else {
            rel_path
        };

        let out_path = dest_dir.join(&final_rel);
        if entry.is_dir() {
            fs::create_dir_all(&out_path).map_err(|e| e.to_string())?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut out_file = File::create(&out_path).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut out_file).map_err(|e| e.to_string())?;
        }
    }

    drop(archive);
    Ok(())
}

fn copy_path_recursive(
    src: &Path,
    dst: &Path,
    overwrite: bool,
    error_on_exist: bool,
) -> Result<(), String> {
    if !src.exists() {
        return Err(format!("copy_path: không tìm thấy nguồn '{}'", src.display()));
    }
    if src.is_dir() {
        fs::create_dir_all(dst).map_err(|e| e.to_string())?;
        for entry in fs::read_dir(src).map_err(|e| e.to_string())?.flatten() {
            let s = entry.path();
            let d = dst.join(entry.file_name());
            copy_path_recursive(&s, &d, overwrite, error_on_exist)?;
        }
    } else {
        if dst.exists() {
            if error_on_exist {
                return Err(format!("copy_path: đích đã tồn tại '{}'", dst.display()));
            }
            if !overwrite {
                return Ok(());
            }
        }
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::copy(src, dst).map_err(|e| format!("Lỗi copy_path: {e}"))?;
    }
    Ok(())
}

fn move_path_safe(src: &Path, dst: &Path, overwrite: bool) -> Result<(), String> {
    if !src.exists() {
        return Err(format!("move_path: không tìm thấy nguồn '{}'", src.display()));
    }
    if dst.exists() {
        if overwrite {
            if dst.is_dir() {
                fs::remove_dir_all(dst).map_err(|e| e.to_string())?;
            } else {
                fs::remove_file(dst).map_err(|e| e.to_string())?;
            }
        } else {
            return Err(format!("move_path: đích đã tồn tại '{}'", dst.display()));
        }
    }
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    if fs::rename(src, dst).is_err() {
        // Fallback across locks/mounts on Windows
        copy_path_recursive(src, dst, true, false)?;
        if src.is_dir() {
            fs::remove_dir_all(src).map_err(|e| e.to_string())?;
        } else {
            fs::remove_file(src).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn deploy_recipe(
    app: AppHandle,
    req: RecipeDeployRequest,
) -> Result<RecipeDeployResult, String> {
    let summary = parse_recipe_yaml(req.raw_yaml.clone())?;
    let doc: serde_json::Value =
        serde_yaml::from_str(&req.raw_yaml).map_err(|e| format!("Lỗi YAML: {e}"))?;
    let tasks = doc
        .get("tasks")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "Recipe YAML thiếu mảng `tasks`.".to_string())?;

    let base_root = PathBuf::from(&req.base_path);
    fs::create_dir_all(&base_root)
        .map_err(|e| format!("Không thể tạo thư mục đích {}: {e}", base_root.display()))?;

    // Initialize full txAdmin-compatible Context Variables
    let mut vars: HashMap<String, String> = HashMap::new();
    for (k, v) in &summary.variables {
        vars.insert(k.clone(), v.clone());
    }

    let db_host = req
        .db_host
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "localhost".to_string());
    let db_port = req.db_port.unwrap_or(3306);
    let db_user = req
        .db_username
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "root".to_string());
    let db_pass = req.db_password.clone().unwrap_or_default();
    let db_name = req
        .db_name
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| req.deployment_id.clone());
    let db_full_host = if db_port == 3306 {
        db_host.clone()
    } else {
        format!("{db_host}:{db_port}")
    };
    let db_conn_str = if db_pass.is_empty() {
        format!("mysql://{db_user}@{db_full_host}/{db_name}?charset=utf8mb4")
    } else {
        format!("mysql://{db_user}:{db_pass}@{db_full_host}/{db_name}?charset=utf8mb4")
    };

    let server_endpoints = format!(
        "endpoint_add_tcp \"0.0.0.0:{}\"\nendpoint_add_udp \"0.0.0.0:{}\"",
        req.port, req.port
    );

    vars.insert("deploymentID".to_string(), req.deployment_id.clone());
    vars.insert("serverName".to_string(), req.server_name.clone());
    vars.insert("recipeName".to_string(), summary.name.clone());
    vars.insert("recipeAuthor".to_string(), summary.author.clone());
    vars.insert("recipeVersion".to_string(), summary.version.clone());
    vars.insert("recipeDescription".to_string(), summary.description.clone());
    vars.insert("svLicense".to_string(), req.sv_license.trim().to_string());
    vars.insert("maxClients".to_string(), req.max_clients.to_string());
    vars.insert("serverEndpoints".to_string(), server_endpoints);
    vars.insert(
        "addPrincipalsMaster".to_string(),
        "add_principal identifier.fivem:1 group.admin #DFive Admin".to_string(),
    );
    vars.insert("dbHost".to_string(), db_host.clone());
    vars.insert("dbPort".to_string(), db_port.to_string());
    vars.insert("dbUsername".to_string(), db_user.clone());
    vars.insert("dbPassword".to_string(), db_pass.clone());
    vars.insert("dbName".to_string(), db_name.clone());
    vars.insert("dbFullHost".to_string(), db_full_host.clone());
    vars.insert("dbConnectionString".to_string(), db_conn_str.clone());

    let client = reqwest::Client::builder()
        .user_agent("DFive-RecipeDeployer/1.0")
        .timeout(Duration::from_secs(90))
        .build()
        .map_err(|e| e.to_string())?;

    let gh_token = req
        .github_token
        .as_deref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty());

    let mut db_conn: Option<Conn> = None;
    let total = tasks.len();

    for (idx, task) in tasks.iter().enumerate() {
        let step_num = idx + 1;
        let action = task
            .get("action")
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("Task #{step_num} thiếu trường `action`."))?;

        let get_str = |key: &str| -> Option<String> {
            task.get(key)
                .map(value_to_string)
                .map(|s| interpolate_vars(&s, &vars))
        };

        let result: Result<(), String> = match action {
            // 1. download_github
            "download_github" => {
                let src = get_str("src")
                    .ok_or_else(|| format!("Task #{step_num} download_github thiếu `src`"))?;
                let dest_rel = get_str("dest")
                    .ok_or_else(|| format!("Task #{step_num} download_github thiếu `dest`"))?;
                let subpath = get_str("subpath").filter(|s| !s.trim().is_empty());
                let (owner, repo) = parse_github_owner_repo(&src)?;

                emit_progress(
                    &app,
                    step_num,
                    total,
                    "download_github",
                    &format!("[{step_num}/{total}] download_github {owner}/{repo}..."),
                    "running",
                );

                let git_ref = match get_str("ref").filter(|s| !s.trim().is_empty()) {
                    Some(r) => r,
                    None => {
                        let meta_url = format!("https://api.github.com/repos/{owner}/{repo}");
                        let mut mreq = client
                            .get(&meta_url)
                            .header("User-Agent", "DFive-RecipeDeployer/1.0");
                        if let Some(tok) = gh_token {
                            mreq = mreq.header("Authorization", format!("Bearer {tok}"));
                        }
                        let mresp = mreq
                            .send()
                            .await
                            .map_err(|e| format!("Không thể lấy default_branch của {owner}/{repo}: {e}"))?;
                        if mresp.status().as_u16() == 403 {
                            return Err(format!(
                                "GitHub API 403 Rate-Limit khi tra cứu {owner}/{repo}. Hãy nhập GitHub Token ở Bước 5."
                            ));
                        }
                        let meta: serde_json::Value = mresp
                            .json()
                            .await
                            .map_err(|e| format!("Lỗi đọc metadata GitHub {owner}/{repo}: {e}"))?;
                        meta.get("default_branch")
                            .and_then(|v| v.as_str())
                            .unwrap_or("main")
                            .to_string()
                    }
                };

                let zip_url = format!(
                    "https://api.github.com/repos/{owner}/{repo}/zipball/{git_ref}"
                );
                let dest_path = safe_resolve_path(&base_root, &dest_rel, true)?;
                let tmp_zip = base_root
                    .join(".dfive_tmp")
                    .join(format!("gh_{step_num}_{repo}.zip"));

                download_with_retry(&client, &zip_url, &tmp_zip, gh_token).await?;

                let zip_clone = tmp_zip.clone();
                let dest_clone = dest_path.clone();
                let sub_clone = subpath.clone();
                tokio::task::spawn_blocking(move || {
                    extract_zip_with_options(&zip_clone, &dest_clone, true, sub_clone.as_deref())
                })
                .await
                .map_err(|e| e.to_string())??;

                let _ = fs::remove_file(&tmp_zip);
                Ok(())
            }

            // 2. download_file
            "download_file" => {
                let url = get_str("url")
                    .ok_or_else(|| format!("Task #{step_num} download_file thiếu `url`"))?;
                let path_rel = get_str("path")
                    .ok_or_else(|| format!("Task #{step_num} download_file thiếu `path`"))?;
                emit_progress(
                    &app,
                    step_num,
                    total,
                    "download_file",
                    &format!("[{step_num}/{total}] download_file {path_rel}..."),
                    "running",
                );
                let dest = safe_resolve_path(&base_root, &path_rel, false)?;
                download_with_retry(&client, &url, &dest, gh_token).await
            }

            // 3. unzip
            "unzip" => {
                let src_rel = get_str("src")
                    .ok_or_else(|| format!("Task #{step_num} unzip thiếu `src`"))?;
                let dest_rel = get_str("dest")
                    .ok_or_else(|| format!("Task #{step_num} unzip thiếu `dest`"))?;
                emit_progress(
                    &app,
                    step_num,
                    total,
                    "unzip",
                    &format!("[{step_num}/{total}] unzip {src_rel} -> {dest_rel}"),
                    "running",
                );
                let src = safe_resolve_path(&base_root, &src_rel, false)?;
                let dest = safe_resolve_path(&base_root, &dest_rel, true)?;
                tokio::task::spawn_blocking(move || {
                    extract_zip_with_options(&src, &dest, false, None)
                })
                .await
                .map_err(|e| e.to_string())?
            }

            // 4. move_path
            "move_path" => {
                let src_rel = get_str("src")
                    .ok_or_else(|| format!("Task #{step_num} move_path thiếu `src`"))?;
                let dest_rel = get_str("dest")
                    .ok_or_else(|| format!("Task #{step_num} move_path thiếu `dest`"))?;
                let overwrite = task
                    .get("overwrite")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                emit_progress(
                    &app,
                    step_num,
                    total,
                    "move_path",
                    &format!("[{step_num}/{total}] move_path {src_rel} -> {dest_rel}"),
                    "running",
                );
                let src = safe_resolve_path(&base_root, &src_rel, false)?;
                let dest = safe_resolve_path(&base_root, &dest_rel, false)?;
                move_path_safe(&src, &dest, overwrite)
            }

            // 5. copy_path
            "copy_path" => {
                let src_rel = get_str("src")
                    .ok_or_else(|| format!("Task #{step_num} copy_path thiếu `src`"))?;
                let dest_rel = get_str("dest")
                    .ok_or_else(|| format!("Task #{step_num} copy_path thiếu `dest`"))?;
                let overwrite = task
                    .get("overwrite")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true);
                let error_on_exist = task
                    .get("errorOnExist")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                emit_progress(
                    &app,
                    step_num,
                    total,
                    "copy_path",
                    &format!("[{step_num}/{total}] copy_path {src_rel} -> {dest_rel}"),
                    "running",
                );
                let src = safe_resolve_path(&base_root, &src_rel, false)?;
                let dest = safe_resolve_path(&base_root, &dest_rel, true)?;
                copy_path_recursive(&src, &dest, overwrite, error_on_exist)
            }

            // 6. remove_path
            "remove_path" => {
                let path_rel = get_str("path")
                    .ok_or_else(|| format!("Task #{step_num} remove_path thiếu `path`"))?;
                emit_progress(
                    &app,
                    step_num,
                    total,
                    "remove_path",
                    &format!("[{step_num}/{total}] remove_path {path_rel}"),
                    "running",
                );
                let target = safe_resolve_path(&base_root, &path_rel, false)?;
                if target.exists() {
                    if target.is_dir() {
                        fs::remove_dir_all(&target).map_err(|e| e.to_string())?;
                    } else {
                        fs::remove_file(&target).map_err(|e| e.to_string())?;
                    }
                }
                Ok(())
            }

            // 7. ensure_dir
            "ensure_dir" => {
                let path_rel = get_str("path")
                    .ok_or_else(|| format!("Task #{step_num} ensure_dir thiếu `path`"))?;
                emit_progress(
                    &app,
                    step_num,
                    total,
                    "ensure_dir",
                    &format!("[{step_num}/{total}] ensure_dir {path_rel}"),
                    "running",
                );
                let target = safe_resolve_path(&base_root, &path_rel, true)?;
                fs::create_dir_all(&target).map_err(|e| e.to_string())
            }

            // 8. write_file
            "write_file" => {
                let file_rel = get_str("file")
                    .ok_or_else(|| format!("Task #{step_num} write_file thiếu `file`"))?;
                let data = task
                    .get("data")
                    .map(value_to_string)
                    .unwrap_or_default();
                let append = task
                    .get("append")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                emit_progress(
                    &app,
                    step_num,
                    total,
                    "write_file",
                    &format!("[{step_num}/{total}] write_file {file_rel}"),
                    "running",
                );
                let dest = safe_resolve_path(&base_root, &file_rel, false)?;
                if let Some(parent) = dest.parent() {
                    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
                if append {
                    let mut f = OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(&dest)
                        .map_err(|e| e.to_string())?;
                    f.write_all(data.as_bytes()).map_err(|e| e.to_string())
                } else {
                    fs::write(&dest, data).map_err(|e| e.to_string())
                }
            }

            // 9. replace_string
            "replace_string" => {
                let mode = task
                    .get("mode")
                    .and_then(|v| v.as_str())
                    .unwrap_or("template");
                let search = task
                    .get("search")
                    .map(value_to_string)
                    .unwrap_or_default();
                let replace_raw = task
                    .get("replace")
                    .map(value_to_string)
                    .unwrap_or_default();

                let files: Vec<String> = match task.get("file") {
                    Some(serde_json::Value::String(s)) => vec![interpolate_vars(s, &vars)],
                    Some(serde_json::Value::Array(arr)) => arr
                        .iter()
                        .map(value_to_string)
                        .map(|s| interpolate_vars(&s, &vars))
                        .collect(),
                    _ => {
                        return Err(format!(
                            "Task #{step_num} replace_string thiếu trường `file`"
                        ))
                    }
                };

                emit_progress(
                    &app,
                    step_num,
                    total,
                    "replace_string",
                    &format!("[{step_num}/{total}] replace_string ({mode})"),
                    "running",
                );

                for rel in files {
                    let target = safe_resolve_path(&base_root, &rel, false)?;
                    if !target.exists() {
                        continue;
                    }
                    let content = fs::read_to_string(&target)
                        .map_err(|e| format!("Lỗi đọc {rel}: {e}"))?;
                    let updated = match mode {
                        "all_vars" => interpolate_vars(&content, &vars),
                        "literal" => content.replace(&search, &replace_raw),
                        _ => {
                            // "template" (default)
                            let replacement = interpolate_vars(&replace_raw, &vars);
                            content.replace(&search, &replacement)
                        }
                    };
                    fs::write(&target, updated).map_err(|e| format!("Lỗi ghi {rel}: {e}"))?;
                }
                Ok(())
            }

            // 10. connect_database
            "connect_database" => {
                emit_progress(
                    &app,
                    step_num,
                    total,
                    "connect_database",
                    &format!("[{step_num}/{total}] Kết nối MySQL {db_full_host}/{db_name}..."),
                    "running",
                );
                let opts = OptsBuilder::new()
                    .ip_or_hostname(Some(db_host.clone()))
                    .tcp_port(db_port)
                    .user(Some(db_user.clone()))
                    .pass(if db_pass.is_empty() {
                        None
                    } else {
                        Some(db_pass.clone())
                    });

                let mut conn = Conn::new(opts).map_err(|e| {
                    format!(
                        "Không thể kết nối MySQL ({db_user}@{db_full_host}): {e}. Hãy kiểm tra XAMPP/MariaDB đang chạy!"
                    )
                })?;

                let safe_db = db_name.replace('`', "");
                if req.db_delete.unwrap_or(false) {
                    conn.query_drop(format!("DROP DATABASE IF EXISTS `{safe_db}`"))
                        .map_err(|e| format!("Lỗi DROP DATABASE: {e}"))?;
                }
                conn.query_drop(format!(
                    "CREATE DATABASE IF NOT EXISTS `{safe_db}` CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci"
                ))
                .map_err(|e| format!("Lỗi CREATE DATABASE: {e}"))?;
                conn.query_drop(format!("USE `{safe_db}`"))
                    .map_err(|e| format!("Lỗi USE DATABASE: {e}"))?;

                db_conn = Some(conn);
                Ok(())
            }

            // 11. query_database
            "query_database" => {
                let conn = db_conn.as_mut().ok_or_else(|| {
                    "query_database được gọi trước khi connect_database thành công.".to_string()
                })?;

                let sql = if let Some(file_rel) = get_str("file").filter(|s| !s.is_empty()) {
                    emit_progress(
                        &app,
                        step_num,
                        total,
                        "query_database",
                        &format!("[{step_num}/{total}] Chạy SQL từ {file_rel}..."),
                        "running",
                    );
                    let path = safe_resolve_path(&base_root, &file_rel, false)?;
                    let raw = fs::read_to_string(&path)
                        .map_err(|e| format!("Không thể đọc file SQL {file_rel}: {e}"))?;
                    interpolate_vars(&raw, &vars)
                } else if let Some(q) = get_str("query") {
                    emit_progress(
                        &app,
                        step_num,
                        total,
                        "query_database",
                        &format!("[{step_num}/{total}] Thực thi truy vấn SQL..."),
                        "running",
                    );
                    q
                } else {
                    return Err(format!(
                        "Task #{step_num} query_database thiếu `file` hoặc `query`"
                    ));
                };

                conn.query_drop(&sql)
                    .map_err(|e| format!("Lỗi thực thi SQL (Task #{step_num}): {e}"))
            }

            // 12. load_vars
            "load_vars" => {
                let src_rel = get_str("src")
                    .ok_or_else(|| format!("Task #{step_num} load_vars thiếu `src`"))?;
                emit_progress(
                    &app,
                    step_num,
                    total,
                    "load_vars",
                    &format!("[{step_num}/{total}] load_vars {src_rel}"),
                    "running",
                );
                let path = safe_resolve_path(&base_root, &src_rel, false)?;
                let raw = fs::read_to_string(&path)
                    .map_err(|e| format!("Không thể đọc JSON {src_rel}: {e}"))?;
                let obj: serde_json::Value = serde_json::from_str(&raw)
                    .map_err(|e| format!("JSON không hợp lệ trong {src_rel}: {e}"))?;
                if let Some(map) = obj.as_object() {
                    for (k, v) in map {
                        vars.insert(k.clone(), value_to_string(v));
                    }
                }
                Ok(())
            }

            // 13. waste_time (txAdmin built-in throttling pause used by QBCore / Qbox recipes)
            "waste_time" | "sleep" => {
                let raw_secs = task
                    .get("seconds")
                    .and_then(|v| {
                        v.as_u64()
                            .or_else(|| v.as_f64().map(|f| f.max(0.0).round() as u64))
                            .or_else(|| v.as_str().and_then(|s| s.trim().parse::<u64>().ok()))
                    })
                    .unwrap_or(5);
                let secs = raw_secs.min(60);
                emit_progress(
                    &app,
                    step_num,
                    total,
                    "waste_time",
                    &format!("[{step_num}/{total}] waste_time ({secs}s — chờ tránh giới hạn GitHub)..."),
                    "running",
                );
                if secs > 0 {
                    tokio::time::sleep(Duration::from_secs(secs)).await;
                }
                Ok(())
            }

            // 14. debug_log (optional txAdmin utility action)
            "debug_log" => {
                let msg = get_str("message")
                    .or_else(|| get_str("data"))
                    .unwrap_or_default();
                emit_progress(
                    &app,
                    step_num,
                    total,
                    "debug_log",
                    &format!("[{step_num}/{total}] {msg}"),
                    "running",
                );
                Ok(())
            }

            other => Err(format!("Action không được hỗ trợ trong recipe: '{other}'")),
        };

        if let Err(err_msg) = result {
            let _ = fs::remove_dir_all(base_root.join(".dfive_tmp"));
            emit_progress(&app, step_num, total, action, &err_msg, "error");
            return Err(err_msg);
        }
    }

    // Clean internal temp download folder
    let _ = fs::remove_dir_all(base_root.join(".dfive_tmp"));

    // Finalize: substitute all remaining {{varName}} placeholders in ./server.cfg
    let cfg_path = base_root.join("server.cfg");
    if !cfg_path.exists() {
        let msg = "Triển khai hoàn tất nhưng không tìm thấy file server.cfg trong thư mục base.".to_string();
        emit_progress(&app, total, total, "verify", &msg, "error");
        return Err(msg);
    }

    let cfg_raw = fs::read_to_string(&cfg_path).map_err(|e| e.to_string())?;
    let cfg_final = finalize_server_cfg(
        &cfg_raw,
        &vars,
        req.sv_license.trim(),
        req.max_clients,
        &summary.onesync,
    );
    fs::write(&cfg_path, cfg_final).map_err(|e| e.to_string())?;

    // Verify resources/ contains actual scripts
    let res_dir = base_root.join("resources");
    let installed_resources = list_top_resources(&res_dir);
    if !res_dir.exists() || installed_resources.is_empty() {
        let msg = "Không tìm thấy script hợp lệ nào trong thư mục resources/ sau khi chạy Recipe.".to_string();
        emit_progress(&app, total, total, "verify", &msg, "error");
        return Err(msg);
    }

    // Persist active_base_path & onesync to AdminConfig so FXServer runs directly from this *.base
    let mut admin_cfg = read_admin_config_sync();
    admin_cfg.active_base_path = base_root.to_string_lossy().to_string();
    admin_cfg.onesync = summary.onesync.clone();
    admin_cfg.server_name = req.server_name.clone();
    admin_cfg.server_port = req.port;
    if !req.sv_license.trim().is_empty() {
        admin_cfg.server_license_key = req.sv_license.trim().to_string();
    }
    admin_cfg.mysql_connection_string = db_conn_str;
    if let Some(tok) = gh_token {
        admin_cfg.github_token = tok.to_string();
    }
    write_admin_config_sync(&admin_cfg)?;

    let done_msg = format!(
        "Triển khai {} thành công ({} tasks, {} scripts) tại {}",
        summary.name,
        total,
        installed_resources.len(),
        base_root.display()
    );
    emit_progress(&app, total, total, "done", &done_msg, "done");

    Ok(RecipeDeployResult {
        base_path: base_root.to_string_lossy().to_string(),
        deployment_id: req.deployment_id,
        onesync: summary.onesync,
        resources_count: installed_resources.len(),
        message: done_msg,
    })
}

/// Validates and activates an Existing Server Data folder containing server.cfg & resources/
#[tauri::command]
pub fn use_existing_server_data(
    base_path: String,
    server_name: String,
    port: u16,
    onesync: String,
) -> Result<RecipeDeployResult, String> {
    let root = PathBuf::from(&base_path);
    let cfg = root.join("server.cfg");
    let res_dir = root.join("resources");

    if !cfg.exists() {
        return Err(format!(
            "Thư mục đã chọn không chứa file server.cfg ({})",
            cfg.display()
        ));
    }
    if !res_dir.exists() || !res_dir.is_dir() {
        return Err(format!(
            "Thư mục đã chọn không chứa thư mục resources/ ({})",
            res_dir.display()
        ));
    }

    let resources = list_top_resources(&res_dir);
    let mut admin_cfg = read_admin_config_sync();
    admin_cfg.active_base_path = base_path.clone();
    admin_cfg.server_name = server_name;
    admin_cfg.server_port = port;
    admin_cfg.onesync = onesync.clone();
    write_admin_config_sync(&admin_cfg)?;

    Ok(RecipeDeployResult {
        base_path,
        deployment_id: "existing".to_string(),
        onesync,
        resources_count: resources.len(),
        message: format!("Đã gắn thư mục Server Data sẵn có ({} scripts).", resources.len()),
    })
}

/// Finalizes `server.cfg` after recipe execution:
/// - Substitutes all `{{varName}}` placeholders
/// - If `sv_license` is empty (DFive-Cfx standalone mode), comments out `sv_licenseKey` cleanly
/// - If `sv_license` is non-empty, keeps `sv_licenseKey "<value>"` intact
/// - Ensures `sv_maxclients`, `onesync`, and `sv_master1 ""` are properly configured
fn finalize_server_cfg(
    cfg_raw: &str,
    vars: &HashMap<String, String>,
    sv_license: &str,
    max_clients: u32,
    onesync: &str,
) -> String {
    let mut cfg_final = interpolate_vars(cfg_raw, vars);

    if sv_license.trim().is_empty() {
        let mut lines: Vec<String> = Vec::new();
        for line in cfg_final.lines() {
            let trimmed = line.trim_start();
            let lower = trimmed.to_ascii_lowercase();
            if lower.starts_with("sv_licensekey") && !trimmed.starts_with('#') {
                lines.push(
                    "# sv_licenseKey \"\" # Không bắt buộc trên DFive-Cfx độc lập".to_string(),
                );
            } else {
                lines.push(line.to_string());
            }
        }
        cfg_final = lines.join("\n");
        if cfg_raw.ends_with('\n') {
            cfg_final.push('\n');
        }
    }

    if !cfg_final
        .lines()
        .any(|l| l.trim_start().to_ascii_lowercase().starts_with("sv_maxclients"))
    {
        cfg_final.push_str(&format!("\nsv_maxclients {max_clients}\n"));
    }

    if !onesync.trim().is_empty()
        && !cfg_final
            .lines()
            .any(|l| l.trim_start().to_ascii_lowercase().starts_with("set onesync"))
    {
        cfg_final.push_str(&format!("set onesync {}\n", onesync.trim()));
    }

    // Enforce DFive standalone isolation: hide server completely from official FiveM master list
    if cfg_final.contains("#sv_master1 \"\"") {
        cfg_final = cfg_final.replace("#sv_master1 \"\"", "sv_master1 \"\"");
    } else if cfg_final.contains("# sv_master1 \"\"") {
        cfg_final = cfg_final.replace("# sv_master1 \"\"", "sv_master1 \"\"");
    } else if !cfg_final
        .lines()
        .any(|l| l.trim().starts_with("sv_master1"))
    {
        cfg_final.push_str(
            "\n# DFive Private Standalone Launcher — ẩn hoàn toàn khỏi danh sách server FiveM gốc\nsv_master1 \"\"\n",
        );
    }

    cfg_final
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finalize_server_cfg_comments_out_empty_sv_license_and_keeps_maxclients_1000() {
        let template = "\
{{serverEndpoints}}
sv_maxclients {{maxClients}}
set steam_webApiKey \"none\"
sv_licenseKey \"{{svLicense}}\"
#sv_master1 \"\"
";
        let mut vars = HashMap::new();
        vars.insert(
            "serverEndpoints".to_string(),
            "endpoint_add_tcp \"0.0.0.0:30120\"\nendpoint_add_udp \"0.0.0.0:30120\"".to_string(),
        );
        vars.insert("maxClients".to_string(), "1000".to_string());
        vars.insert("svLicense".to_string(), "".to_string());

        let out = finalize_server_cfg(template, &vars, "", 1000, "on");
        assert!(out.contains("# sv_licenseKey \"\" # Không bắt buộc trên DFive-Cfx độc lập"));
        assert!(!out.lines().any(|l| l.trim_start().starts_with("sv_licenseKey")));
        assert!(out.contains("sv_maxclients 1000"));
        assert!(out.contains("endpoint_add_tcp \"0.0.0.0:30120\""));
        assert!(out.contains("set onesync on"));
        assert!(out.contains("sv_master1 \"\""));
    }

    #[test]
    fn finalize_server_cfg_preserves_non_empty_sv_license() {
        let template = "sv_maxclients {{maxClients}}\nsv_licenseKey \"{{svLicense}}\"\n";
        let mut vars = HashMap::new();
        vars.insert("maxClients".to_string(), "64".to_string());
        vars.insert("svLicense".to_string(), "cfxk_test_123".to_string());

        let out = finalize_server_cfg(template, &vars, "cfxk_test_123", 64, "on");
        assert!(out.contains("sv_licenseKey \"cfxk_test_123\""));
        assert!(out.contains("sv_maxclients 64"));
    }
}


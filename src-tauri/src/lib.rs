mod auth;
mod config;
mod discord_rpc;
mod game;
mod self_updater;
mod server;
mod updater;

use discord_rpc::DiscordRpcState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(DiscordRpcState::new())
        .invoke_handler(tauri::generate_handler![
            config::bootstrap_workspace,
            config::load_settings,
            config::save_settings,
            auth::register_local_account,
            auth::login_local_account,
            game::detect_gta_path,
            game::validate_gta_path,
            game::clear_client_cache,
            game::launch_game,
            server::fetch_server_status,
            updater::run_auto_update,
            self_updater::check_app_self_update,
            self_updater::install_app_self_update,
            discord_rpc::update_discord_presence,
        ])
        .run(tauri::generate_context!())
        .expect("error while running DFive Launcher");
}

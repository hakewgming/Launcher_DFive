mod anticheat;
mod config;
mod discord_rpc;
mod game;
mod self_updater;
mod server;
mod updater;

use anticheat::AntiCheatState;
use discord_rpc::DiscordRpcState;
use tauri::webview::PageLoadEvent;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(DiscordRpcState::new())
        .manage(AntiCheatState::new())
        .setup(|app| {
            // Safety fallback: ensure main window always becomes visible even if on_page_load is delayed
            if let Some(window) = app.get_webview_window("main") {
                let win_clone = window.clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
                    if matches!(win_clone.is_visible(), Ok(false)) {
                        let _ = win_clone.show();
                        let _ = win_clone.set_focus();
                    }
                });
            }
            Ok(())
        })
        .on_page_load(|window, payload| {
            if window.label() == "main" && payload.event() == PageLoadEvent::Finished {
                let _ = window.show();
                let _ = window.set_focus();
            }
        })
        .invoke_handler(tauri::generate_handler![
            config::bootstrap_workspace,
            config::load_settings,
            config::save_settings,
            game::detect_gta_path,
            game::validate_gta_path,
            game::clear_client_cache,
            game::kill_stuck_client,
            game::launch_game,
            server::fetch_server_status,
            updater::run_auto_update,
            updater::check_client_update,
            updater::verify_and_repair_client,
            self_updater::check_app_self_update,
            self_updater::install_app_self_update,
            discord_rpc::update_discord_presence,
            anticheat::run_anticheat_scan,
            anticheat::start_anticheat_watchdog,
            anticheat::stop_anticheat_watchdog,
            anticheat::get_anticheat_logs,
            anticheat::clear_anticheat_logs,
            anticheat::export_anticheat_logs,
            anticheat::send_anticheat_report,
        ])
        .run(tauri::generate_context!())
        .expect("error while running DFive Launcher");
}

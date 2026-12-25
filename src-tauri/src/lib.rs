mod anticheat;
mod config;
mod discord_rpc;
mod game;
mod self_updater;
mod server;
mod updater;

use anticheat::AntiCheatState;
use discord_rpc::DiscordRpcState;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, Manager};

#[tauri::command]
fn minimize_to_tray(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(DiscordRpcState::new())
        .manage(AntiCheatState::new())
        .setup(|app| {
            // System Tray icon (Riot / HoYoPlay style) so Launcher can hide quietly while playing GTA V
            let show_item = MenuItem::with_id(app, "tray_show", "Mở DFive Launcher", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "tray_quit", "Thoát hoàn toàn", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::with_id("dfive-tray")
                .tooltip("DFive Launcher — Dual Fate Roleplay")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "tray_show" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.unminimize();
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                    "tray_quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.unminimize();
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                });

            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            let _ = tray_builder.build(app);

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
            minimize_to_tray,
            config::bootstrap_workspace,
            config::load_settings,
            config::save_settings,
            game::detect_gta_path,
            game::validate_gta_path,
            game::clear_client_cache,
            game::get_game_running_status,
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

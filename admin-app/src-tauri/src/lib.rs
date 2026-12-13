mod admin_config;
mod fxserver;

use fxserver::FxServerState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(FxServerState::new())
        .invoke_handler(tauri::generate_handler![
            admin_config::load_admin_config,
            admin_config::save_admin_config,
            fxserver::get_fxserver_status,
            fxserver::install_fxserver_runtime,
            fxserver::install_framework,
            fxserver::import_local_resources,
            fxserver::start_fxserver,
            fxserver::stop_fxserver,
            fxserver::send_fxserver_command,
        ])
        .run(tauri::generate_context!())
        .expect("error while running DFive FXServer Manager");
}

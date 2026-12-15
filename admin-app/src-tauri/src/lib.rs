mod admin_config;
mod auth_db;
mod fxserver;
mod launcher_cms;
mod recipe_deployer;
mod self_updater;
mod web_server;

use admin_config::read_admin_config_sync;
use fxserver::FxServerState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let fx_state = FxServerState::new();
    let web_state = fx_state.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(fx_state)
        .setup(move |app| {
            web_state.set_app_handle(app.handle().clone());
            let cfg = read_admin_config_sync();
            web_server::spawn_web_dashboard(web_state, cfg.web_port);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            admin_config::load_admin_config,
            admin_config::save_admin_config,
            admin_config::complete_admin_setup,
            self_updater::check_app_self_update,
            self_updater::install_app_self_update,
            recipe_deployer::fetch_popular_recipes,
            recipe_deployer::fetch_recipe_yaml,
            recipe_deployer::parse_recipe_yaml,
            recipe_deployer::generate_deployment_location,
            recipe_deployer::deploy_recipe,
            recipe_deployer::use_existing_server_data,
            fxserver::get_fxserver_status,
            fxserver::get_system_metrics,
            fxserver::get_live_players,
            fxserver::install_fxserver_runtime,
            fxserver::import_fxserver_zip,
            fxserver::import_local_resources,
            fxserver::start_fxserver,
            fxserver::stop_fxserver,
            fxserver::send_fxserver_command,
            fxserver::resource_action,
            fxserver::clear_fxserver_logs,
            fxserver::set_hitch_filter,
            fxserver::read_server_cfg,
            fxserver::write_server_cfg,
            fxserver::list_server_files,
        ])
        .run(tauri::generate_context!())
        .expect("error while running DFive FXServer Manager");
}

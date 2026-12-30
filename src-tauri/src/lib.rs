pub mod core;
pub mod database;
pub mod integrations;
pub mod ipc;
pub mod modules;
pub mod security;
pub mod services;

use services::AppState;
use std::path::PathBuf;
use tauri::Manager;

fn resolve_db_path(app: &tauri::App) -> PathBuf {
    if let Ok(dir) = app.path().app_local_data_dir() {
        return dir.join("sentinela.db");
    }
    PathBuf::from("sentinela.db")
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    tauri::Builder::default()
        .setup(|app| {
            let db_path = resolve_db_path(app);
            tracing::info!("Inicializando Sentinela Core com banco em {:?}", db_path);
            let state = AppState::initialize(&db_path)
                .map_err(|e| std::io::Error::other(e))?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            ipc::get_overview,
            ipc::list_modules,
            ipc::set_module_enabled,
            ipc::set_security_profile,
            ipc::list_events,
            ipc::list_correlated_alerts,
            ipc::list_audit_logs,
            ipc::get_setting,
            ipc::set_setting,
            ipc::scan_download_file,
            ipc::quarantine_download_file,
            ipc::capture_fim_baseline,
            ipc::check_fim_integrity,
            ipc::analyze_link_url,
            ipc::inspect_clipboard,
            ipc::clear_clipboard,
        ])
        .run(tauri::generate_context!())
        .unwrap_or_else(|e| {
            tracing::error!("Erro ao executar o aplicativo Sentinela: {}", e);
        });
}

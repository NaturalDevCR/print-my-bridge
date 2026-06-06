// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod auth;
mod cors;
mod jobs;
mod printing;
mod printers;
mod security;
mod state;
mod types;
mod commands;
mod db;
mod events;

use tauri::Manager;
use tracing::{info, error};
use tracing_subscriber;

use state::AppState;
use commands::*;

#[tokio::main]
async fn main() {
    // Initialize logging
    tracing_subscriber::fmt::init();
    
    info!("Starting Print My Bridge application");
    
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_dir = dirs::data_dir()
                .expect("no data dir")
                .join("print-my-bridge");
            std::fs::create_dir_all(&data_dir).expect("create data dir");
            let db = db::Db::open(&data_dir.join("printbridge.db")).expect("open db");
            let app_state = AppState::new(db).expect("initialize app state");
            app_state.set_app_handle(app.handle().clone());
            app.manage(app_state.clone());
            
            info!("Application state initialized");
            
            // Start HTTP server automatically
            let state_clone = app_state.clone();
            tokio::spawn(async move {
                match state_clone.get_settings().await {
                    Ok(settings) => {
                        match api::start_server(settings.server_port, state_clone).await {
                            Ok(()) => {
                                info!("HTTP server started automatically on port {}", settings.server_port);
                            }
                            Err(e) => {
                                error!("Failed to start HTTP server automatically: {}", e);
                            }
                        }
                    }
                    Err(e) => {
                        error!("Failed to load settings for HTTP server startup: {}", e);
                    }
                }
            });
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // System commands
            get_system_status,
            get_first_run_status,
            complete_first_run,
            get_settings,
            update_settings,
            start_server,
            stop_server,
            restart_server,
            // Printer commands
            get_printers,
            set_default_printer,
            test_printer,
            get_printer_status,
            get_printer_capabilities,
            get_printer_stats,
            // Token commands
            get_tokens,
            create_token,
            delete_token,
            regenerate_token,
            toggle_token,
            update_token_permissions,
            validate_token,
            get_token_stats,
            get_expiring_tokens,
            cleanup_expired_tokens,
            // Job commands
            create_print_job,
            get_jobs,
            get_job,
            update_job_status,
            cancel_job,
            retry_job,
            delete_job,
            get_job_stats,
            get_recent_jobs,
            get_active_jobs,
            get_jobs_by_status,
            get_jobs_by_printer,
            cleanup_old_jobs,
            // CORS commands
            get_cors_domains,
            add_cors_domain,
            remove_cors_domain,
            toggle_cors_domain,
            update_cors_domain,
            bulk_add_cors_domains,
            import_cors_domains,
            export_cors_domains,
            reset_cors_domains,
            get_cors_stats,
            validate_cors_domains,
            get_unused_cors_domains,
            cleanup_unused_cors_domains,
            // Utility commands
            export_config,
            import_config,
            reset_to_defaults
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

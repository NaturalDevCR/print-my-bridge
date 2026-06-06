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

use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        OnceLock,
    },
};
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, WindowEvent,
};
use tracing::{error, info};
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Registry};

use state::AppState;
use commands::*;
use types::AppSettings;

static SHOULD_EXIT: AtomicBool = AtomicBool::new(false);
static LOG_GUARD: OnceLock<WorkerGuard> = OnceLock::new();

#[tokio::main]
async fn main() {
    let data_dir = app_data_dir();
    std::fs::create_dir_all(&data_dir).expect("create data dir");
    let db_path = data_dir.join("printbridge.db");
    let startup_settings = load_startup_settings(&db_path);
    init_logging(&data_dir, &startup_settings);
    
    info!("Starting Print My Bridge application");
    let db_path_for_setup = db_path.clone();
    
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .setup(move |app| {
            let db = db::Db::open(&db_path_for_setup).expect("open db");
            let app_state = AppState::new(db).expect("initialize app state");
            app_state.set_app_handle(app.handle().clone());
            app.manage(app_state.clone());
            setup_tray(app, &app_state)?;
            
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
            get_audit_log,
            get_first_run_status,
            complete_first_run,
            get_settings,
            update_settings,
            start_server,
            stop_server,
            restart_server,
            get_autostart_enabled,
            set_autostart_enabled,
            check_for_app_updates,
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
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if SHOULD_EXIT.load(Ordering::SeqCst) {
                    return;
                }

                let minimize_to_tray = window
                    .app_handle()
                    .state::<AppState>()
                    .db
                    .get_settings()
                    .map(|settings| settings.minimize_to_tray)
                    .unwrap_or(true);

                if minimize_to_tray {
                    api.prevent_close();
                    if let Err(error) = window.hide() {
                        error!("Failed to hide window to tray: {}", error);
                    }
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn setup_tray(app: &tauri::App, state: &AppState) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Abrir", true, None::<&str>)?;
    let status = MenuItem::with_id(app, "server_status", tray_status_label(state), false, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &status, &separator, &quit])?;
    let status_for_menu = status.clone();
    let status_for_click = status.clone();

    let mut builder = TrayIconBuilder::with_id("main")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| {
            refresh_tray_status(app, &status_for_menu);
            match event.id().as_ref() {
                "open" => show_main_window(app),
                "quit" => {
                    SHOULD_EXIT.store(true, Ordering::SeqCst);
                    app.exit(0);
                }
                _ => {}
            }
        })
        .on_tray_icon_event(move |tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                refresh_tray_status(app, &status_for_click);
                show_main_window(app);
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app)?;
    Ok(())
}

fn show_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn refresh_tray_status(app: &tauri::AppHandle, status_item: &MenuItem<tauri::Wry>) {
    let state = app.state::<AppState>();
    let _ = status_item.set_text(tray_status_label(&state));
}

fn tray_status_label(state: &AppState) -> String {
    match state.get_system_status_sync() {
        Ok(status) if status.server_running => {
            format!("Servidor: activo en puerto {}", status.server_port)
        }
        Ok(_) => "Servidor: detenido".to_string(),
        Err(_) => "Servidor: estado desconocido".to_string(),
    }
}

fn app_data_dir() -> PathBuf {
    dirs::data_dir()
        .expect("no data dir")
        .join("print-my-bridge")
}

fn load_startup_settings(db_path: &Path) -> AppSettings {
    match db::Db::open(db_path).and_then(|db| db.get_settings()) {
        Ok(settings) => settings,
        Err(error) => {
            eprintln!("Failed to load settings for logging; using defaults: {error}");
            AppSettings::default()
        }
    }
}

fn init_logging(data_dir: &Path, settings: &AppSettings) {
    let level = if settings.enable_logging {
        normalized_log_level(&settings.log_level)
    } else {
        "off"
    };
    let filter = EnvFilter::new(level);
    let log_dir = data_dir.join("logs");
    std::fs::create_dir_all(&log_dir).expect("create log dir");
    let file_appender = tracing_appender::rolling::daily(log_dir, "print-my-bridge.log");
    let (file_writer, guard) = tracing_appender::non_blocking(file_appender);
    let _ = LOG_GUARD.set(guard);
    let file_layer = fmt::layer().with_ansi(false).with_writer(file_writer);

    #[cfg(debug_assertions)]
    {
        let console_layer = fmt::layer().with_ansi(true);
        Registry::default()
            .with(filter)
            .with(file_layer)
            .with(console_layer)
            .init();
    }

    #[cfg(not(debug_assertions))]
    {
        Registry::default().with(filter).with(file_layer).init();
    }
}

fn normalized_log_level(level: &str) -> &'static str {
    match level {
        "debug" => "debug",
        "info" => "info",
        "warn" => "warn",
        "error" => "error",
        _ => "info",
    }
}

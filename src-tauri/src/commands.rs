//! Tauri command handlers for frontend-backend communication

use crate::api;
use crate::auth;
use crate::cors;
use crate::db::repo_audit::AuditEntry;
use crate::jobs;
use crate::printers;
use crate::state::AppState;
use crate::types::*;
use std::collections::HashMap;
use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_updater::UpdaterExt;
use tracing::{error, info, warn};

/// Un token sobrevive a reset_to_defaults si concede permiso admin.
fn token_survives_reset(token: &Token) -> bool {
    token.permissions.iter().any(|p| p == "admin")
}

fn audit(state: &AppState, action: &str, detail: impl Into<String>) {
    let detail = detail.into();
    if let Err(error) = state.db.append_audit("ui", action, Some(&detail)) {
        warn!("Failed to append audit entry for {action}: {error}");
    }
}

// System Commands

/// Get system status
#[tauri::command]
pub async fn get_system_status(state: State<'_, AppState>) -> Result<SystemStatus, String> {
    let status = state.get_system_status().await.map_err(|e| e.to_string())?;
    info!("get_system_status called: server_running={}, server_port={}, uptime={}, active_connections={}", 
          status.server_running, status.server_port, status.uptime, status.active_connections);
    Ok(status)
}

/// Get recent audit log entries.
#[tauri::command]
pub async fn get_audit_log(
    limit: Option<u32>,
    state: State<'_, AppState>,
) -> Result<Vec<AuditEntry>, String> {
    let limit = limit.unwrap_or(100).clamp(1, 500);
    state.db.list_audit(limit).map_err(|e| e.to_string())
}

/// Get first-run setup status.
#[tauri::command]
pub async fn get_first_run_status(state: State<'_, AppState>) -> Result<bool, String> {
    Ok(state.is_first_run())
}

/// Complete first-run setup by creating the initial admin token.
#[tauri::command]
pub async fn complete_first_run(state: State<'_, AppState>) -> Result<Token, String> {
    let (_value, token) = auth::create_initial_admin(&state.db).map_err(|e| e.to_string())?;
    audit(
        &state,
        "setup.complete",
        format!("initial_admin_token_id={}", token.id),
    );
    Ok(token)
}

/// Get application settings
#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    state.get_settings().await.map_err(|e| e.to_string())
}

/// Update application settings
#[tauri::command]
pub async fn update_settings(
    settings: AppSettings,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .update_settings(settings)
        .await
        .map_err(|e| e.to_string())?;
    audit(&state, "settings.update", "application settings updated");
    Ok(())
}

/// Start HTTP server
#[tauri::command]
pub async fn start_server(state: State<'_, AppState>) -> Result<(), String> {
    let settings = state.get_settings().await.map_err(|e| e.to_string())?;

    match api::start_server(settings.server_port, state.inner().clone()).await {
        Ok(()) => {
            info!("HTTP server started on port {}", settings.server_port);
            Ok(())
        }
        Err(e) => {
            error!("Failed to start server: {}", e);
            Err(e.to_string())
        }
    }
}

/// Stop HTTP server
#[tauri::command]
pub async fn stop_server(state: State<'_, AppState>) -> Result<(), String> {
    api::stop_server(&state).await.map_err(|e| e.to_string())
}

/// Restart HTTP server
#[tauri::command]
pub async fn restart_server(state: State<'_, AppState>) -> Result<(), String> {
    // Stop current server
    if let Err(e) = api::stop_server(&state).await {
        error!("Failed to stop server during restart: {}", e);
    }

    // Wait a moment for cleanup
    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Start new server
    let settings = state.get_settings().await.map_err(|e| e.to_string())?;
    match api::start_server(settings.server_port, state.inner().clone()).await {
        Ok(()) => {
            info!("HTTP server restarted on port {}", settings.server_port);
            Ok(())
        }
        Err(e) => {
            error!("Failed to restart server: {}", e);
            Err(e.to_string())
        }
    }
}

/// Check whether Print My Bridge launches at system login.
#[tauri::command]
pub fn get_autostart_enabled(app: AppHandle) -> Result<bool, String> {
    app.autolaunch()
        .is_enabled()
        .map_err(|e| e.to_string())
}

/// Enable or disable launch at system login.
#[tauri::command]
pub fn set_autostart_enabled(enabled: bool, app: AppHandle) -> Result<bool, String> {
    let manager = app.autolaunch();

    if enabled {
        manager.enable().map_err(|e| e.to_string())?;
    } else {
        manager.disable().map_err(|e| e.to_string())?;
    }

    manager.is_enabled().map_err(|e| e.to_string())
}

/// Check for application updates using the configured Tauri updater.
#[tauri::command]
pub async fn check_for_app_updates(app: AppHandle) -> Result<UpdateCheckResult, String> {
    let current_version = app.package_info().version.to_string();

    if let Some(message) = updater_not_configured_message(&app) {
        return Ok(UpdateCheckResult {
            configured: false,
            available: false,
            current_version,
            version: None,
            date: None,
            body: None,
            message: Some(message),
        });
    }

    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?;

    match update {
        Some(update) => Ok(UpdateCheckResult {
            configured: true,
            available: true,
            current_version: update.current_version,
            version: Some(update.version),
            date: update.date.map(|date| date.to_string()),
            body: update.body,
            message: Some("A new version is available.".to_string()),
        }),
        None => Ok(UpdateCheckResult {
            configured: true,
            available: false,
            current_version,
            version: None,
            date: None,
            body: None,
            message: Some("Print My Bridge is up to date.".to_string()),
        }),
    }
}

fn updater_not_configured_message(app: &AppHandle) -> Option<String> {
    let Some(config) = app.config().plugins.0.get("updater") else {
        return Some("Updater plugin config is missing.".to_string());
    };

    let pubkey = config
        .get("pubkey")
        .and_then(|value| value.as_str())
        .unwrap_or_default()
        .trim();
    let endpoint_count = config
        .get("endpoints")
        .and_then(|value| value.as_array())
        .map(|values| {
            values
                .iter()
                .filter_map(|value| value.as_str())
                .filter(|value| !value.trim().is_empty())
                .count()
        })
        .unwrap_or(0);

    if pubkey.is_empty() || pubkey.starts_with("REPLACE_") {
        return Some("Updater signing public key is not configured.".to_string());
    }

    if endpoint_count == 0 {
        return Some("Updater endpoint is not configured.".to_string());
    }

    None
}

// Printer Commands

/// Get all available printers
#[tauri::command]
pub async fn get_printers(state: State<'_, AppState>) -> Result<Vec<Printer>, String> {
    printers::get_available_printers(&state)
        .await
        .map_err(|e| e.to_string())
}

/// Set default printer
#[tauri::command]
pub async fn set_default_printer(
    printer_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    printers::set_default_printer(printer_id, &state)
        .await
        .map_err(|e| e.to_string())
}

/// Test printer functionality
#[tauri::command]
pub async fn test_printer(printer_id: String, state: State<'_, AppState>) -> Result<bool, String> {
    printers::test_printer(printer_id, &state)
        .await
        .map_err(|e| e.to_string())
}

/// Get printer status
#[tauri::command]
pub async fn get_printer_status(
    printer_id: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    printers::get_printer_status(printer_id, &state)
        .await
        .map_err(|e| e.to_string())
}

/// Get printer capabilities
#[tauri::command]
pub async fn get_printer_capabilities(
    printer_id: String,
    state: State<'_, AppState>,
) -> Result<PrinterCapabilities, String> {
    printers::get_printer_capabilities(printer_id, &state)
        .await
        .map_err(|e| e.to_string())
}

/// Get printer statistics
#[tauri::command]
pub async fn get_printer_stats(state: State<'_, AppState>) -> Result<HashMap<String, u32>, String> {
    printers::get_printer_stats(&state)
        .await
        .map_err(|e| e.to_string())
}

// Token Commands

/// Get all API tokens
#[tauri::command]
pub async fn get_tokens(state: State<'_, AppState>) -> Result<Vec<Token>, String> {
    auth::get_all_tokens(&state)
        .await
        .map_err(|e| e.to_string())
}

/// Create new API token
#[tauri::command]
pub async fn create_token(
    name: String,
    permissions: Vec<String>,
    expires_in_days: Option<i64>,
    state: State<'_, AppState>,
) -> Result<Token, String> {
    // Convert expires_in_days to expires_at string if provided
    let expires_at = expires_in_days
        .map(|days| (chrono::Utc::now() + chrono::Duration::days(days)).to_rfc3339());

    let token = auth::create_token(name, permissions, expires_at, &state)
        .await
        .map_err(|e| e.to_string())?;
    audit(
        &state,
        "token.create",
        format!("token_id={} name={}", token.id, token.name),
    );
    Ok(token)
}

/// Delete API token
#[tauri::command]
pub async fn delete_token(token_id: String, state: State<'_, AppState>) -> Result<(), String> {
    auth::delete_token(token_id.clone(), &state)
        .await
        .map_err(|e| e.to_string())?;
    audit(&state, "token.delete", format!("token_id={token_id}"));
    Ok(())
}

/// Regenerate API token
#[tauri::command]
pub async fn regenerate_token(
    token_id: String,
    state: State<'_, AppState>,
) -> Result<Token, String> {
    let token = auth::regenerate_token(token_id.clone(), &state)
        .await
        .map_err(|e| e.to_string())?;
    audit(&state, "token.regenerate", format!("token_id={token_id}"));
    Ok(token)
}

/// Toggle token active status
#[tauri::command]
pub async fn toggle_token(
    token_id: String,
    is_active: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    auth::toggle_token_status(token_id.clone(), is_active, &state)
        .await
        .map_err(|e| e.to_string())?;
    audit(
        &state,
        "token.toggle",
        format!("token_id={token_id} active={is_active}"),
    );
    Ok(())
}

/// Update token permissions
#[tauri::command]
pub async fn update_token_permissions(
    token_id: String,
    permissions: Vec<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    auth::update_token_permissions(token_id.clone(), permissions.clone(), &state)
        .await
        .map_err(|e| e.to_string())?;
    audit(
        &state,
        "token.permissions.update",
        format!("token_id={token_id} permissions={}", permissions.join(",")),
    );
    Ok(())
}

/// Validate API token
#[tauri::command]
pub async fn validate_token(
    token: String,
    state: State<'_, AppState>,
) -> Result<ValidationResult, String> {
    auth::validate_token(token, &state)
        .await
        .map_err(|e| e.to_string())
}

/// Get token statistics
#[tauri::command]
pub async fn get_token_stats(state: State<'_, AppState>) -> Result<HashMap<String, u32>, String> {
    auth::get_token_stats(&state)
        .await
        .map_err(|e| e.to_string())
}

/// Get expiring tokens
#[tauri::command]
pub async fn get_expiring_tokens(
    days: i64,
    state: State<'_, AppState>,
) -> Result<Vec<Token>, String> {
    auth::get_expiring_tokens(&state, days)
        .await
        .map_err(|e| e.to_string())
}

/// Clean up expired tokens
#[tauri::command]
pub async fn cleanup_expired_tokens(state: State<'_, AppState>) -> Result<u32, String> {
    let count = auth::cleanup_expired_tokens(&state)
        .await
        .map_err(|e| e.to_string())?;
    audit(&state, "token.cleanup_expired", format!("count={count}"));
    Ok(count)
}

// Job Commands

/// Create print job
#[tauri::command]
pub async fn create_print_job(
    request: PrintRequest,
    state: State<'_, AppState>,
) -> Result<PrintJob, String> {
    // For Tauri commands (from UI), we don't have HTTP auth context,
    // so pass None for token_id (will use "unknown")
    jobs::create_print_job(request, None, &state)
        .await
        .map_err(|e| e.to_string())
}

/// Get all print jobs
#[tauri::command]
pub async fn get_jobs(state: State<'_, AppState>) -> Result<Vec<PrintJob>, String> {
    jobs::get_all_jobs(&state).await.map_err(|e| e.to_string())
}

/// Get job by ID
#[tauri::command]
pub async fn get_job(job_id: String, state: State<'_, AppState>) -> Result<PrintJob, String> {
    jobs::get_job_by_id(job_id, &state)
        .await
        .map_err(|e| e.to_string())
}

/// Update job status
#[tauri::command]
pub async fn update_job_status(
    job_id: String,
    status: JobStatus,
    state: State<'_, AppState>,
) -> Result<(), String> {
    jobs::update_job_status(job_id, status, &state)
        .await
        .map_err(|e| e.to_string())
}

/// Cancel print job
#[tauri::command]
pub async fn cancel_job(job_id: String, state: State<'_, AppState>) -> Result<(), String> {
    jobs::cancel_job(job_id, &state)
        .await
        .map_err(|e| e.to_string())
}

/// Retry failed print job
#[tauri::command]
pub async fn retry_job(job_id: String, state: State<'_, AppState>) -> Result<PrintJob, String> {
    jobs::retry_job(job_id, &state)
        .await
        .map_err(|e| e.to_string())
}

/// Delete print job
#[tauri::command]
pub async fn delete_job(job_id: String, state: State<'_, AppState>) -> Result<(), String> {
    jobs::delete_job(job_id, &state)
        .await
        .map_err(|e| e.to_string())
}

/// Get job statistics
#[tauri::command]
pub async fn get_job_stats(state: State<'_, AppState>) -> Result<HashMap<String, u32>, String> {
    jobs::get_job_stats(&state).await.map_err(|e| e.to_string())
}

/// Get recent jobs
#[tauri::command]
pub async fn get_recent_jobs(state: State<'_, AppState>) -> Result<Vec<PrintJob>, String> {
    jobs::get_recent_jobs(&state)
        .await
        .map_err(|e| e.to_string())
}

/// Get active jobs
#[tauri::command]
pub async fn get_active_jobs(state: State<'_, AppState>) -> Result<Vec<PrintJob>, String> {
    jobs::get_active_jobs(&state)
        .await
        .map_err(|e| e.to_string())
}

/// Get jobs by status
#[tauri::command]
pub async fn get_jobs_by_status(
    status: JobStatus,
    state: State<'_, AppState>,
) -> Result<Vec<PrintJob>, String> {
    jobs::get_jobs_by_status(status, &state)
        .await
        .map_err(|e| e.to_string())
}

/// Get jobs by printer
#[tauri::command]
pub async fn get_jobs_by_printer(
    printer_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<PrintJob>, String> {
    jobs::get_jobs_by_printer(printer_id, &state)
        .await
        .map_err(|e| e.to_string())
}

/// Clean up old jobs
#[tauri::command]
pub async fn cleanup_old_jobs(
    max_age_days: i64,
    state: State<'_, AppState>,
) -> Result<u32, String> {
    jobs::cleanup_old_jobs(&state, max_age_days)
        .await
        .map_err(|e| e.to_string())
}

// CORS Commands

/// Get all CORS domains
#[tauri::command]
pub async fn get_cors_domains(state: State<'_, AppState>) -> Result<Vec<CorsDomain>, String> {
    cors::get_all_domains(&state)
        .await
        .map_err(|e| e.to_string())
}

/// Add CORS domain
#[tauri::command]
pub async fn add_cors_domain(
    domain: String,
    description: Option<String>,
    state: State<'_, AppState>,
) -> Result<CorsDomain, String> {
    let cors_domain = cors::add_domain(domain, description, &state)
        .await
        .map_err(|e| e.to_string())?;
    audit(
        &state,
        "cors.create",
        format!("domain_id={} domain={}", cors_domain.id, cors_domain.domain),
    );
    Ok(cors_domain)
}

/// Remove CORS domain
#[tauri::command]
pub async fn remove_cors_domain(
    domain_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    cors::remove_domain(domain_id.clone(), &state)
        .await
        .map_err(|e| e.to_string())?;
    audit(&state, "cors.delete", format!("domain_id={domain_id}"));
    Ok(())
}

/// Toggle CORS domain status
#[tauri::command]
pub async fn toggle_cors_domain(
    domain_id: String,
    state: State<'_, AppState>,
) -> Result<CorsDomain, String> {
    let domain = cors::toggle_domain(domain_id.clone(), &state)
        .await
        .map_err(|e| e.to_string())?;
    audit(
        &state,
        "cors.toggle",
        format!("domain_id={domain_id} active={}", domain.is_active),
    );
    Ok(domain)
}

/// Update CORS domain
#[tauri::command]
pub async fn update_cors_domain(
    domain_id: String,
    description: Option<String>,
    state: State<'_, AppState>,
) -> Result<CorsDomain, String> {
    let domain = cors::update_domain(domain_id.clone(), description, &state)
        .await
        .map_err(|e| e.to_string())?;
    audit(
        &state,
        "cors.update",
        format!("domain_id={domain_id} domain={}", domain.domain),
    );
    Ok(domain)
}

/// Bulk add CORS domains
#[tauri::command]
pub async fn bulk_add_cors_domains(
    domains_input: String,
    state: State<'_, AppState>,
) -> Result<Vec<CorsDomain>, String> {
    let domains = cors::bulk_add_domains(domains_input, &state)
        .await
        .map_err(|e| e.to_string())?;
    audit(&state, "cors.bulk_create", format!("count={}", domains.len()));
    Ok(domains)
}

/// Import CORS domains
#[tauri::command]
pub async fn import_cors_domains(
    config_json: String,
    replace_existing: bool,
    state: State<'_, AppState>,
) -> Result<Vec<CorsDomain>, String> {
    let domains = cors::import_domains(config_json, replace_existing, &state)
        .await
        .map_err(|e| e.to_string())?;
    audit(
        &state,
        "cors.import",
        format!("count={} replace_existing={replace_existing}", domains.len()),
    );
    Ok(domains)
}

/// Export CORS domains
#[tauri::command]
pub async fn export_cors_domains(state: State<'_, AppState>) -> Result<String, String> {
    cors::export_domains(&state)
        .await
        .map_err(|e| e.to_string())
}

/// Reset CORS domains to defaults
#[tauri::command]
pub async fn reset_cors_domains(state: State<'_, AppState>) -> Result<Vec<CorsDomain>, String> {
    let domains = cors::reset_to_defaults(&state)
        .await
        .map_err(|e| e.to_string())?;
    audit(&state, "cors.reset", format!("count={}", domains.len()));
    Ok(domains)
}

/// Get CORS domain statistics
#[tauri::command]
pub async fn get_cors_stats(state: State<'_, AppState>) -> Result<HashMap<String, u32>, String> {
    cors::get_domain_stats(&state)
        .await
        .map_err(|e| e.to_string())
}

/// Validate CORS domain list
#[tauri::command]
pub async fn validate_cors_domains(domains_input: String) -> Result<Vec<String>, String> {
    cors::validate_domain_list(&domains_input).map_err(|e| e.to_string())
}

/// Get unused CORS domains
#[tauri::command]
pub async fn get_unused_cors_domains(
    days: i64,
    state: State<'_, AppState>,
) -> Result<Vec<CorsDomain>, String> {
    cors::get_unused_domains(days, &state)
        .await
        .map_err(|e| e.to_string())
}

/// Clean up unused CORS domains
#[tauri::command]
pub async fn cleanup_unused_cors_domains(
    days: i64,
    state: State<'_, AppState>,
) -> Result<u32, String> {
    let count = cors::cleanup_unused_domains(days, &state)
        .await
        .map_err(|e| e.to_string())?;
    audit(
        &state,
        "cors.cleanup_unused",
        format!("days={days} count={count}"),
    );
    Ok(count)
}

// Utility Commands

/// Export application configuration
#[tauri::command]
pub async fn export_config(state: State<'_, AppState>) -> Result<String, String> {
    let settings = state.get_settings().await.map_err(|e| e.to_string())?;
    let tokens = auth::get_all_tokens(&state)
        .await
        .map_err(|e| e.to_string())?;
    let cors_domains = cors::get_all_domains(&state)
        .await
        .map_err(|e| e.to_string())?;

    let config = serde_json::json!({
        "version": "1.0",
        "exported_at": chrono::Utc::now().to_rfc3339(),
        "settings": settings,
        "tokens": tokens,
        "cors_domains": cors_domains
    });

    serde_json::to_string_pretty(&config).map_err(|e| format!("Failed to serialize config: {}", e))
}

/// Import application configuration
#[tauri::command]
pub async fn import_config(config_json: String, state: State<'_, AppState>) -> Result<(), String> {
    let config: serde_json::Value =
        serde_json::from_str(&config_json).map_err(|e| format!("Invalid JSON: {}", e))?;

    // Import settings if present
    if let Some(settings_value) = config.get("settings") {
        let settings: AppSettings = serde_json::from_value(settings_value.clone())
            .map_err(|e| format!("Invalid settings format: {}", e))?;
        state
            .update_settings(settings)
            .await
            .map_err(|e| e.to_string())?;
    }

    // Import CORS domains if present
    if let Some(cors_value) = config.get("cors_domains") {
        let wrapped_cors = serde_json::json!({ "domains": cors_value });
        let wrapped_json = serde_json::to_string(&wrapped_cors)
            .map_err(|e| format!("Failed to wrap CORS data: {}", e))?;
        cors::import_domains(wrapped_json, true, &state)
            .await
            .map_err(|e| e.to_string())?;
    }

    info!("Configuration imported successfully");
    audit(&state, "config.import", "configuration imported");
    Ok(())
}

/// Reset application to defaults
#[tauri::command]
pub async fn reset_to_defaults(state: State<'_, AppState>) -> Result<(), String> {
    // Reset settings
    let default_settings = AppSettings::default();
    state
        .update_settings(default_settings)
        .await
        .map_err(|e| e.to_string())?;

    // Reset CORS domains
    cors::reset_to_defaults(&state)
        .await
        .map_err(|e| e.to_string())?;

    // Clear all tokens except admin token
    let tokens = auth::get_all_tokens(&state)
        .await
        .map_err(|e| e.to_string())?;
    for token in tokens {
        if !token_survives_reset(&token) {
            auth::delete_token(token.id, &state)
                .await
                .map_err(|e| e.to_string())?;
        }
    }

    // Clear all jobs
    let jobs = state.db.list_jobs().map_err(|e| e.to_string())?;
    for job in jobs {
        state.db.delete_job(&job.id).map_err(|e| e.to_string())?;
    }

    info!("Application reset to defaults");
    audit(&state, "config.reset_to_defaults", "application reset to defaults");
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::types::Token;
    use chrono::Utc;

    fn token_with(name: &str, perms: &[&str]) -> Token {
        Token {
            id: "t".into(),
            name: name.into(),
            token: None,
            token_hash: "h".into(),
            permissions: perms.iter().map(|s| s.to_string()).collect(),
            created_at: Utc::now(),
            expires_at: None,
            is_active: true,
        }
    }

    #[test]
    fn admin_token_survives_reset_regardless_of_name() {
        let admin = token_with("Default Admin Token", &["admin", "print"]);
        let normal = token_with("Web App", &["print"]);
        assert!(super::token_survives_reset(&admin));
        assert!(!super::token_survives_reset(&normal));
    }
}

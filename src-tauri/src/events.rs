//! Tauri event emission helpers.

use crate::state::AppState;
use crate::types::{PrintJob, SystemStatus};
use tauri::Emitter;
use tracing::warn;

pub fn emit_job_updated(state: &AppState, job: &PrintJob) {
    if let Some(app) = state.app_handle() {
        if let Err(error) = app.emit("job://updated", job) {
            warn!("Failed to emit job update event: {}", error);
        }
    }
}

pub fn emit_printer_changed(state: &AppState) {
    if let Some(app) = state.app_handle() {
        if let Err(error) = app.emit("printer://changed", ()) {
            warn!("Failed to emit printer changed event: {}", error);
        }
    }
}

pub fn emit_server_status(state: &AppState) {
    match state.get_system_status_sync() {
        Ok(status) => emit_server_status_payload(state, &status),
        Err(error) => warn!("Failed to collect server status for event: {}", error),
    }
}

pub fn emit_server_status_payload(state: &AppState, status: &SystemStatus) {
    if let Some(app) = state.app_handle() {
        if let Err(error) = app.emit("server://status", status) {
            warn!("Failed to emit server status event: {}", error);
        }
    }
}

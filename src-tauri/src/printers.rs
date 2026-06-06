//! Printer management and operations

use crate::state::AppState;
use crate::types::*;
use chrono::Utc;
use std::collections::HashMap;
use tracing::{error, info, warn};


/// Get all available printers
pub async fn get_available_printers(state: &AppState) -> AppResult<Vec<Printer>> {
    // Refresh printer list from system
    refresh_system_printers(state).await?;
    
    let printers = state.printers.read();
    let mut printer_list: Vec<Printer> = printers.values().cloned().collect();
    
    // Sort by name
    printer_list.sort_by(|a, b| a.name.cmp(&b.name));
    
    Ok(printer_list)
}

/// Refresh printer list from system
async fn refresh_system_printers(state: &AppState) -> AppResult<()> {
    match detect_system_printers().await {
        Ok(system_printers) => {
            let mut printers = state.printers.write();
            
            // Update existing printers and add new ones
            for sys_printer in &system_printers {
                let printer_id = generate_printer_id(&sys_printer.name);
                
                match printers.get_mut(&printer_id) {
                    Some(existing) => {
                        // Update existing printer
                        existing.status = sys_printer.status.clone();
                        existing.last_seen = Utc::now();
                        existing.system_name = sys_printer.system_name.clone();
                        existing.is_default = sys_printer.is_default;
                        existing.capabilities = sys_printer.capabilities.clone();
                    }
                    None => {
                        // Add new printer
                        let printer = Printer {
                            id: printer_id.clone(),
                            name: sys_printer.name.clone(),
                            system_name: sys_printer.system_name.clone(),
                            status: sys_printer.status.clone(),
                            is_default: sys_printer.is_default,
                            capabilities: sys_printer.capabilities.clone(),
                            last_seen: Utc::now(),
                        };
                        printers.insert(printer_id, printer);
                        info!("Discovered new printer: {}", sys_printer.name);
                    }
                }
            }
            
            // Mark printers as offline if not found in system scan
            let system_printer_names: Vec<String> = system_printers.iter().map(|p| p.name.clone()).collect();
            for printer in printers.values_mut() {
                if !system_printer_names.contains(&printer.name) {
                    if !matches!(printer.status, PrinterStatus::Offline) {
                        printer.status = PrinterStatus::Offline;
                        warn!("Printer {} is no longer available", printer.name);
                    }
                }
            }

            let snapshot: Vec<Printer> = printers.values().cloned().collect();
            let resolved_default_id = resolve_default(&snapshot, None).map(|printer| printer.id.clone());
            for printer in printers.values_mut() {
                printer.is_default = resolved_default_id
                    .as_ref()
                    .map(|id| id == &printer.id)
                    .unwrap_or(false);
            }
            drop(printers);
            if let Some(default_id) = resolved_default_id {
                state.set_default_printer(default_id);
            }
            crate::events::emit_printer_changed(state);
            
            Ok(())
        }
        Err(e) => {
            error!("Failed to detect system printers: {}", e);
            Err(e)
        }
    }
}

/// Set default printer
pub async fn set_default_printer(id: String, state: &AppState) -> AppResult<()> {
    {
        let printers = state.printers.read();
        if !printers.contains_key(&id) {
            return Err(AppError::Printer("Printer not found".to_string()));
        }
    }
    
    state.set_default_printer(id.clone());
    info!("Set default printer to: {}", id);
    crate::events::emit_printer_changed(state);
    
    Ok(())
}

/// Test printer functionality
pub async fn test_printer(id: String, state: &AppState) -> AppResult<bool> {
    let printer = {
        let printers = state.printers.read();
        printers
            .get(&id)
            .ok_or_else(|| AppError::Printer("Printer not found".to_string()))?
            .clone()
    };
    
    if !matches!(printer.status, PrinterStatus::Online) {
        return Err(AppError::Printer("Printer is not online".to_string()));
    }
    
    // Perform test print
    match perform_test_print(&printer).await {
        Ok(success) => {
            if success {
                info!("Test print successful for printer: {}", printer.name);
            } else {
                warn!("Test print failed for printer: {}", printer.name);
            }
            Ok(success)
        }
        Err(e) => {
            error!("Test print error for printer {}: {}", printer.name, e);
            Err(e)
        }
    }
}

/// Get printer status
pub async fn get_printer_status(id: String, state: &AppState) -> AppResult<String> {
    // First try to get real-time status from system
    if let Ok(status) = get_system_printer_status(&id).await {
        // Update stored status
        {
            let mut printers = state.printers.write();
            if let Some(printer) = printers.get_mut(&id) {
                printer.status = status.clone();
                printer.last_seen = Utc::now();
            }
        }
        Ok(format!("{:?}", status).to_lowercase())
    } else {
        // Fall back to stored status
        let printers = state.printers.read();
        match printers.get(&id) {
            Some(printer) => Ok(format!("{:?}", printer.status).to_lowercase()),
            None => Err(AppError::Printer("Printer not found".to_string())),
        }
    }
}

/// Get printer capabilities
pub async fn get_printer_capabilities(id: String, state: &AppState) -> AppResult<PrinterCapabilities> {
    let printers = state.printers.read();
    
    match printers.get(&id) {
        Some(printer) => Ok(printer.capabilities.clone()),
        None => Err(AppError::Printer("Printer not found".to_string())),
    }
}

/// System printer information (internal)
struct SystemPrinter {
    name: String,
    system_name: String,
    status: PrinterStatus,
    is_default: bool,
    capabilities: PrinterCapabilities,
}

/// Detect printers from the system
async fn detect_system_printers() -> AppResult<Vec<SystemPrinter>> {
    crate::printing::backend()
        .list_printers()
        .map(|printers| {
            printers
                .into_iter()
                .map(|printer| SystemPrinter {
                    name: printer.name,
                    system_name: printer.system_name,
                    status: PrinterStatus::Online,
                    is_default: printer.is_default,
                    capabilities: printer.capabilities,
                })
                .collect()
        })
        .map_err(AppError::Printer)
}

/// Get real-time printer status from system
async fn get_system_printer_status(printer_id: &str) -> AppResult<PrinterStatus> {
    let system_printers = crate::printing::backend()
        .list_printers()
        .map_err(AppError::Printer)?;

    let is_present = system_printers
        .iter()
        .any(|printer| generate_printer_id(&printer.name) == printer_id);

    Ok(if is_present {
        PrinterStatus::Online
    } else {
        PrinterStatus::Offline
    })
}

/// Perform a test print
async fn perform_test_print(printer: &Printer) -> AppResult<bool> {
    info!("Performing test print on: {}", printer.name);

    let payload = crate::printing::PrintPayload {
        printer_system_name: &printer.system_name,
        job_name: "Print My Bridge test page",
        data: b"Print My Bridge test page\n",
        document_type: DocumentType::Text,
        options: None,
    };

    crate::printing::backend()
        .submit(&payload)
        .map(|_| true)
        .map_err(AppError::Printer)
}

/// Generate a consistent printer ID from printer name
fn generate_printer_id(printer_name: &str) -> String {
    use sha2::{Digest, Sha256};
    
    let mut hasher = Sha256::new();
    hasher.update(printer_name.as_bytes());
    let hash = hasher.finalize();
    
    // Use first 16 characters of hash as ID
    format!("{:x}", hash)[..16].to_string()
}

/// Print a document to a specific printer
pub async fn print_document(
    printer_id: &str,
    document_data: &[u8],
    document_type: &DocumentType,
    options: &Option<PrintOptions>,
    state: &AppState,
) -> AppResult<()> {
    let printer = {
        let printers = state.printers.read();
        printers
            .get(printer_id)
            .ok_or_else(|| AppError::Printer("Printer not found".to_string()))?
            .clone()
    };
    
    if !matches!(printer.status, PrinterStatus::Online) {
        return Err(AppError::Printer("Printer is not available".to_string()));
    }
    
    info!(
        "Printing {} document to: {}",
        format!("{:?}", document_type).to_lowercase(),
        printer.name
    );
    
    let payload = crate::printing::PrintPayload {
        printer_system_name: &printer.system_name,
        job_name: "Print My Bridge job",
        data: document_data,
        document_type: document_type.clone(),
        options: options.as_ref(),
    };

    crate::printing::backend()
        .submit(&payload)
        .map_err(AppError::Printer)?;

    info!("Document sent to printer: {}", printer.name);

    Ok(())
}

fn resolve_default<'a>(printers: &'a [Printer], explicit: Option<&str>) -> Option<&'a Printer> {
    if let Some(explicit_id) = explicit {
        if let Some(printer) = printers.iter().find(|printer| printer.id == explicit_id) {
            return Some(printer);
        }
    }

    printers
        .iter()
        .find(|printer| printer.is_default && matches!(printer.status, PrinterStatus::Online))
        .or_else(|| {
            printers
                .iter()
                .find(|printer| matches!(printer.status, PrinterStatus::Online))
        })
}

/// Get printer statistics
pub async fn get_printer_stats(state: &AppState) -> AppResult<HashMap<String, u32>> {
    let printers = state.printers.read();
    
    let mut stats = HashMap::new();
    
    let total = printers.len() as u32;
    let online = printers
        .values()
        .filter(|p| matches!(p.status, PrinterStatus::Online))
        .count() as u32;
    let offline = printers
        .values()
        .filter(|p| matches!(p.status, PrinterStatus::Offline))
        .count() as u32;
    let busy = printers
        .values()
        .filter(|p| matches!(p.status, PrinterStatus::Busy))
        .count() as u32;
    let error = printers
        .values()
        .filter(|p| matches!(p.status, PrinterStatus::Error))
        .count() as u32;
    
    stats.insert("total".to_string(), total);
    stats.insert("online".to_string(), online);
    stats.insert("offline".to_string(), offline);
    stats.insert("busy".to_string(), busy);
    stats.insert("error".to_string(), error);
    
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn printer(id: &str, status: PrinterStatus, is_default: bool) -> Printer {
        Printer {
            id: id.to_string(),
            name: format!("Printer {id}"),
            system_name: format!("System {id}"),
            status,
            is_default,
            capabilities: PrinterCapabilities {
                color: false,
                duplex: false,
                paper_sizes: vec!["A4".to_string()],
                max_resolution: "600x600".to_string(),
            },
            last_seen: Utc::now(),
        }
    }

    #[test]
    fn resolve_default_prefers_valid_explicit_printer() {
        let printers = vec![
            printer("offline", PrinterStatus::Offline, true),
            printer("online", PrinterStatus::Online, false),
        ];

        let resolved = resolve_default(&printers, Some("online")).unwrap();

        assert_eq!(resolved.id, "online");
    }

    #[test]
    fn resolve_default_uses_marked_or_first_online_printer() {
        let marked = vec![
            printer("first", PrinterStatus::Online, false),
            printer("default", PrinterStatus::Online, true),
        ];
        assert_eq!(resolve_default(&marked, None).unwrap().id, "default");

        let fallback = vec![
            printer("offline", PrinterStatus::Offline, false),
            printer("online", PrinterStatus::Online, false),
        ];
        assert_eq!(resolve_default(&fallback, None).unwrap().id, "online");
    }

    #[test]
    fn resolve_default_returns_none_without_online_candidate() {
        let printers = vec![printer("offline", PrinterStatus::Offline, true)];

        assert!(resolve_default(&printers, None).is_none());
        assert!(resolve_default(&printers, Some("missing")).is_none());
    }
}

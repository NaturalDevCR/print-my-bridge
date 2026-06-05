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
                        existing.capabilities = sys_printer.capabilities.clone();
                    }
                    None => {
                        // Add new printer
                        let printer = Printer {
                            id: printer_id.clone(),
                            name: sys_printer.name.clone(),
                            system_name: sys_printer.system_name.clone(),
                            status: sys_printer.status.clone(),
                            is_default: false, // Will be set separately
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
    capabilities: PrinterCapabilities,
}

/// Detect printers from the system
async fn detect_system_printers() -> AppResult<Vec<SystemPrinter>> {
    // Use the printers crate to detect system printers
    let system_printers = printers::get_printers();
    let mut detected_printers = Vec::new();
    
    for printer in system_printers {
        let capabilities = detect_printer_capabilities(&printer.name).await;
        
        let system_printer = SystemPrinter {
            name: printer.name.clone(),
            system_name: printer.name.clone(),
            status: PrinterStatus::Online, // Assume online by default
            capabilities,
        };
        
        detected_printers.push(system_printer);
    }
    
    Ok(detected_printers)
}

/// Detect printer capabilities
async fn detect_printer_capabilities(printer_name: &str) -> PrinterCapabilities {
    // This is a simplified implementation
    // In a real implementation, you would query the printer driver for actual capabilities
    
    // Default capabilities - in practice, these would be detected from the printer driver
    let mut capabilities = PrinterCapabilities {
        color: false,
        duplex: false,
        paper_sizes: vec!["A4".to_string(), "Letter".to_string()],
        max_resolution: "600x600".to_string(),
    };
    
    // Simple heuristics based on printer name
    let name_lower = printer_name.to_lowercase();
    
    if name_lower.contains("color") || name_lower.contains("colour") {
        capabilities.color = true;
    }
    
    if name_lower.contains("duplex") || name_lower.contains("double") {
        capabilities.duplex = true;
    }
    
    if name_lower.contains("laser") {
        capabilities.max_resolution = "1200x1200".to_string();
    }
    
    // Add more paper sizes for professional printers
    if name_lower.contains("professional") || name_lower.contains("office") {
        capabilities.paper_sizes.extend(vec![
            "A3".to_string(),
            "Legal".to_string(),
            "Tabloid".to_string(),
        ]);
    }
    
    capabilities
}

/// Get real-time printer status from system
async fn get_system_printer_status(printer_id: &str) -> AppResult<PrinterStatus> {
    // This would typically query the system printer spooler
    // For now, we'll return a default status
    
    // In a real implementation, you would:
    // 1. Query the printer spooler service
    // 2. Check if the printer is accepting jobs
    // 3. Check for error conditions
    // 4. Determine if the printer is busy
    
    let system_printers = printers::get_printers();
    
    for printer in system_printers {
        let id = generate_printer_id(&printer.name);
        if id == printer_id {
            return Ok(PrinterStatus::Online); // Assume online by default
        }
    }
    
    Err(AppError::Printer("Printer not found in system".to_string()))
}

/// Perform a test print
async fn perform_test_print(printer: &Printer) -> AppResult<bool> {
    // This is a placeholder implementation
    // In a real implementation, you would:
    // 1. Create a simple test document (e.g., "Test Page")
    // 2. Send it to the printer using the system print API
    // 3. Monitor the print job status
    
    info!("Performing test print on: {}", printer.name);
    
    // Simulate test print
    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
    
    // For now, assume test print succeeds if printer is online
    match printer.status {
        PrinterStatus::Online => Ok(true),
        _ => Ok(false),
    }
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
    _document_data: &[u8],
    document_type: &DocumentType,
    _options: &Option<PrintOptions>,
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
    
    // This is where you would implement the actual printing logic
    // For different document types, you might:
    // 1. For PDF: Use a PDF printing library
    // 2. For HTML: Convert to PDF first, then print
    // 3. For Images: Use image printing APIs
    
    // Placeholder implementation
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
    
    info!("Document sent to printer: {}", printer.name);
    
    Ok(())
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
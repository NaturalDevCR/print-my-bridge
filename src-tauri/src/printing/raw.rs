//! Raw spooler passthrough helpers.

use printers::common::base::job::PrinterJobOptions;

/// Submit bytes directly to the selected system printer.
pub fn submit_raw(printer_system_name: &str, data: &[u8], job_name: &str) -> Result<(), String> {
    let printer = printers::get_printers()
        .into_iter()
        .find(|printer| {
            printer.system_name == printer_system_name || printer.name == printer_system_name
        })
        .ok_or_else(|| format!("Printer not found: {printer_system_name}"))?;

    let options = PrinterJobOptions {
        name: Some(job_name),
        raw_properties: &[],
    };

    printer
        .print(data, options)
        .map(|_| ())
        .map_err(|e| format!("Raw print failed: {e}"))
}

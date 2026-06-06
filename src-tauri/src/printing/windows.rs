//! Windows print backend.

use super::{PrintBackend, PrintPayload, SystemPrinter};
use crate::types::{DocumentType, PrinterCapabilities};
use printers::common::base::job::PrinterJobOptions;

pub struct WindowsBackend;

impl PrintBackend for WindowsBackend {
    fn list_printers(&self) -> Result<Vec<SystemPrinter>, String> {
        Ok(printers::get_printers()
            .into_iter()
            .map(|printer| SystemPrinter {
                is_default: printer.is_default,
                name: printer.name.clone(),
                system_name: printer.system_name.clone(),
                capabilities: PrinterCapabilities {
                    color: false,
                    duplex: false,
                    paper_sizes: vec!["A4".to_string(), "Letter".to_string()],
                    max_resolution: "600x600".to_string(),
                },
            })
            .collect())
    }

    fn submit(&self, payload: &PrintPayload<'_>) -> Result<(), String> {
        match payload.document_type {
            DocumentType::Raw => {
                super::raw::submit_raw(payload.printer_system_name, payload.data, payload.job_name)
            }
            DocumentType::Text | DocumentType::Image => print_file_payload(payload),
            DocumentType::Pdf => print_pdf_via_pdfium(payload),
            DocumentType::Html => {
                let pdf = super::html::render_to_pdf(payload.data)?;
                let pdf_payload = PrintPayload {
                    printer_system_name: payload.printer_system_name,
                    job_name: payload.job_name,
                    data: &pdf,
                    document_type: DocumentType::Pdf,
                    options: payload.options,
                };
                print_pdf_via_pdfium(&pdf_payload)
            }
        }
    }
}

fn print_file_payload(payload: &PrintPayload<'_>) -> Result<(), String> {
    let printer = printers::get_printers()
        .into_iter()
        .find(|printer| {
            printer.system_name == payload.printer_system_name
                || printer.name == payload.printer_system_name
        })
        .ok_or_else(|| format!("Printer not found: {}", payload.printer_system_name))?;

    let dir = std::env::temp_dir().join("print-my-bridge");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Failed to create temp print dir: {e}"))?;
    let path = dir.join(format!("{}.bin", safe_file_stem(payload.job_name)));
    std::fs::write(&path, payload.data).map_err(|e| format!("Failed to write temp print file: {e}"))?;

    let options = PrinterJobOptions {
        name: Some(payload.job_name),
        raw_properties: &[],
    };
    let result = printer
        .print_file(
            path.to_str()
                .ok_or_else(|| "Temp print path is not valid UTF-8".to_string())?,
            options,
        )
        .map(|_| ())
        .map_err(|e| format!("Print failed: {e}"));
    let _ = std::fs::remove_file(&path);
    result
}

fn print_pdf_via_pdfium(_payload: &PrintPayload<'_>) -> Result<(), String> {
    Err("PDF printing on Windows requires PDFium/GDI implementation and is pending".to_string())
}

fn safe_file_stem(input: &str) -> String {
    let stem: String = input
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if stem.is_empty() {
        "print-job".to_string()
    } else {
        stem
    }
}

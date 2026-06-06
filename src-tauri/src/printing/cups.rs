//! CUPS backend for macOS and Linux.

use super::{PrintBackend, PrintPayload, SystemPrinter};
use crate::types::{DocumentType, PrinterCapabilities};
use printers::common::base::job::PrinterJobOptions;

pub struct CupsBackend;

impl PrintBackend for CupsBackend {
    fn list_printers(&self) -> Result<Vec<SystemPrinter>, String> {
        Ok(printers::get_printers()
            .into_iter()
            .map(|printer| SystemPrinter {
                is_default: printer.is_default,
                name: printer.name.clone(),
                system_name: printer.system_name.clone(),
                capabilities: default_caps(&printer.name),
            })
            .collect())
    }

    fn submit(&self, payload: &PrintPayload<'_>) -> Result<(), String> {
        match payload.document_type {
            DocumentType::Raw => {
                super::raw::submit_raw(payload.printer_system_name, payload.data, payload.job_name)
            }
            DocumentType::Html => {
                let pdf = super::html::render_to_pdf(payload.data)?;
                let pdf_payload = PrintPayload {
                    printer_system_name: payload.printer_system_name,
                    job_name: payload.job_name,
                    data: &pdf,
                    document_type: DocumentType::Pdf,
                    options: payload.options,
                };
                print_file_payload(&pdf_payload)
            }
            DocumentType::Pdf | DocumentType::Image | DocumentType::Text => {
                print_file_payload(payload)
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

    let raw_properties = cups_option_properties(payload.options);
    let raw_property_refs: Vec<(&str, &str)> = raw_properties
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();

    let options = PrinterJobOptions {
        name: Some(payload.job_name),
        raw_properties: &raw_property_refs,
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

fn cups_option_properties(options: Option<&crate::types::PrintOptions>) -> Vec<(String, String)> {
    let mut properties = Vec::new();
    let Some(options) = options else {
        return properties;
    };

    if let Some(copies) = options.copies {
        properties.push(("copies".to_string(), copies.to_string()));
    }
    if let Some(paper_size) = options.paper_size.as_deref() {
        properties.push(("media".to_string(), paper_size.to_string()));
    }
    if let Some(duplex) = options.duplex {
        properties.push((
            "sides".to_string(),
            if duplex {
                "two-sided-long-edge".to_string()
            } else {
                "one-sided".to_string()
            },
        ));
    }
    if let Some(color) = options.color {
        properties.push((
            "ColorModel".to_string(),
            if color {
                "RGB".to_string()
            } else {
                "Gray".to_string()
            },
        ));
    }

    properties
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

/// Conservative capabilities until platform-specific capability queries are added.
fn default_caps(name: &str) -> PrinterCapabilities {
    let lower = name.to_lowercase();
    PrinterCapabilities {
        color: lower.contains("color") || lower.contains("colour"),
        duplex: lower.contains("duplex"),
        paper_sizes: vec!["A4".to_string(), "Letter".to_string()],
        max_resolution: "600x600".to_string(),
    }
}

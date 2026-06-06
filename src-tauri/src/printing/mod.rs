pub mod decode;
pub mod html;
mod raw;

#[cfg(any(target_os = "macos", target_os = "linux"))]
mod cups;
#[cfg(target_os = "windows")]
mod windows;

use crate::types::{DocumentType, PrintOptions, PrinterCapabilities};

/// A printer discovered from the operating system.
pub struct SystemPrinter {
    pub name: String,
    pub system_name: String,
    pub is_default: bool,
    pub capabilities: PrinterCapabilities,
}

/// Payload ready to submit to the platform print backend.
pub struct PrintPayload<'a> {
    pub printer_system_name: &'a str,
    pub job_name: &'a str,
    pub data: &'a [u8],
    pub document_type: DocumentType,
    pub options: Option<&'a PrintOptions>,
}

/// Cross-platform print backend abstraction.
pub trait PrintBackend: Send + Sync {
    fn list_printers(&self) -> Result<Vec<SystemPrinter>, String>;
    fn submit(&self, payload: &PrintPayload<'_>) -> Result<(), String>;
}

/// Return the backend for the current platform.
pub fn backend() -> Box<dyn PrintBackend> {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        Box::new(cups::CupsBackend)
    }
    #[cfg(target_os = "windows")]
    {
        Box::new(windows::WindowsBackend)
    }
}

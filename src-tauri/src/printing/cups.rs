//! CUPS backend for macOS and Linux.

use super::{PrintBackend, PrintPayload, SystemPrinter};

pub struct CupsBackend;

impl PrintBackend for CupsBackend {
    fn list_printers(&self) -> Result<Vec<SystemPrinter>, String> {
        Ok(Vec::new())
    }

    fn submit(&self, _payload: &PrintPayload<'_>) -> Result<(), String> {
        Err("CUPS printing backend is not implemented yet".to_string())
    }
}

//! Windows print backend.

use super::{PrintBackend, PrintPayload, SystemPrinter};

pub struct WindowsBackend;

impl PrintBackend for WindowsBackend {
    fn list_printers(&self) -> Result<Vec<SystemPrinter>, String> {
        Ok(Vec::new())
    }

    fn submit(&self, _payload: &PrintPayload<'_>) -> Result<(), String> {
        Err("Windows printing backend is not implemented yet".to_string())
    }
}

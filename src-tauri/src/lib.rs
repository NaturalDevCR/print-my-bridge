// This file provides the mobile entry point for Tauri.
// The actual application setup is in main.rs

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Mobile entry point - delegates to main.rs setup
    // This is primarily used for mobile builds
    // Desktop builds use main.rs directly
}

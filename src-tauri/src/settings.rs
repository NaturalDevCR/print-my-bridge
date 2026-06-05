//! Application settings management
#![allow(dead_code)]

use crate::state::AppState;
use crate::types::{AppSettings, SystemStatus};
use anyhow::Result;
use serde_json;
use std::fs;
use std::path::PathBuf;
use tauri::State;
use tracing::info;

/// Get application settings
pub async fn get_app_settings(state: &State<'_, AppState>) -> Result<AppSettings> {
    Ok(state.get_settings().await)
}

/// Save application settings
pub async fn save_app_settings(settings: AppSettings, state: &State<'_, AppState>) -> Result<()> {
    state.update_settings(settings).await?;
    Ok(())
}

/// Get system status
pub async fn get_system_status(state: &State<'_, AppState>) -> Result<SystemStatus> {
    state.get_system_status().await.map_err(|e| anyhow::anyhow!(e.to_string()))
}

/// Export configuration to JSON string
pub async fn export_config(state: &State<'_, AppState>) -> Result<String> {
    let settings = state.get_settings().await;
    
    let config = serde_json::json!({
        "settings": settings,
        "exported_at": chrono::Utc::now().to_rfc3339()
    });
    
    Ok(serde_json::to_string_pretty(&config)?)
}

/// Import configuration from JSON string
pub async fn import_config(config_data: String, state: &State<'_, AppState>) -> Result<()> {
    let config: serde_json::Value = serde_json::from_str(&config_data)?;
    
    // Import settings
    if let Some(settings) = config.get("settings") {
        let app_settings: AppSettings = serde_json::from_value(settings.clone())?;
        state.update_settings(app_settings).await?;
        info!("Settings imported successfully");
    }
    
    Ok(())
}

/// Reset all settings to defaults
pub async fn reset_to_defaults(state: &State<'_, AppState>) -> Result<()> {
    let default_settings = AppSettings::default();
    state.update_settings(default_settings).await?;
    
    info!("Settings reset to defaults");
    Ok(())
}

/// Get application data directory
fn get_app_data_dir() -> Result<PathBuf> {
    let mut path = dirs::config_dir()
        .ok_or_else(|| anyhow::anyhow!("Could not find config directory"))?;
    path.push("print-my-bridge");
    
    if !path.exists() {
        fs::create_dir_all(&path)?;
    }
    
    Ok(path)
}

/// Save settings to file
pub async fn save_settings_to_file(settings: &AppSettings) -> Result<()> {
    let app_dir = get_app_data_dir()?;
    let settings_file = app_dir.join("settings.json");
    
    let json = serde_json::to_string_pretty(settings)?;
    fs::write(settings_file, json)?;
    
    Ok(())
}

/// Load settings from file
pub async fn load_settings_from_file() -> Result<AppSettings> {
    let app_dir = get_app_data_dir()?;
    let settings_file = app_dir.join("settings.json");
    
    if !settings_file.exists() {
        return Ok(AppSettings::default());
    }
    
    let json = fs::read_to_string(settings_file)?;
    let settings: AppSettings = serde_json::from_str(&json)?;
    
    Ok(settings)
}
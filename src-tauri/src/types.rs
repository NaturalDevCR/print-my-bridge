//! Type definitions for Print My Bridge application

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;


/// Application settings configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub server_port: u16,
    pub enable_logging: bool,
    pub log_level: String,
    pub auto_start_server: bool,
    pub minimize_to_tray: bool,
    pub check_for_updates: bool,
    pub max_job_history: u32,
    pub token_expiration_days: u32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            server_port: 9847,
            enable_logging: true,
            log_level: "info".to_string(),
            auto_start_server: true,
            minimize_to_tray: true,
            check_for_updates: true,
            max_job_history: 100,
            token_expiration_days: 365,
        }
    }
}

/// Result returned by the app updater check.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
    pub configured: bool,
    pub available: bool,
    pub current_version: String,
    pub version: Option<String>,
    pub date: Option<String>,
    pub body: Option<String>,
    pub message: Option<String>,
}

/// System status information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemStatus {
    pub server_running: bool,
    pub server_port: u16,
    pub active_connections: u32,
    pub total_print_jobs: u32,
    pub active_print_jobs: u32,
    pub uptime: u64,
}

/// API token for authentication
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Token {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>, // Only included when creating/regenerating
    pub token_hash: String,
    pub permissions: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub is_active: bool,
}

/// Token validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationResult {
    pub valid: bool,
    pub permissions: Vec<String>,
    pub expires_at: Option<DateTime<Utc>>,
}

/// Printer capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrinterCapabilities {
    pub color: bool,
    pub duplex: bool,
    pub paper_sizes: Vec<String>,
    pub max_resolution: String,
}

/// Printer information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Printer {
    pub id: String,
    pub name: String,
    pub system_name: String,
    pub status: PrinterStatus,
    pub is_default: bool,
    pub capabilities: PrinterCapabilities,
    pub last_seen: DateTime<Utc>,
}

/// Printer status enumeration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PrinterStatus {
    Online,
    Offline,
    Busy,
    Error,
}

/// Print job options
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintOptions {
    pub copies: Option<u32>,
    pub orientation: Option<String>,
    pub paper_size: Option<String>,
    pub color: Option<bool>,
    pub duplex: Option<bool>,
}

/// Print request from API
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintRequest {
    pub printer_id: Option<String>,
    pub document: String, // Base64 encoded or URL
    #[serde(default)]
    pub document_data: String, // Base64 encoded document data
    pub document_type: DocumentType,
    pub options: Option<PrintOptions>,
}

/// Document type enumeration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DocumentType {
    Pdf,
    Html,
    Image,
    Text,
    Raw,
}

/// Print job status enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    Pending,
    Queued,
    Printing,
    Completed,
    Failed,
    Cancelled,
}

/// Print job information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintJob {
    pub id: String,
    pub token_id: String,
    pub printer_id: String,
    pub document_type: DocumentType,
    pub status: JobStatus,
    pub options: Option<PrintOptions>,
    pub progress: f64,
    pub pages_printed: u32,
    pub total_pages: u32,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
}

/// CORS domain configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorsDomain {
    pub id: String,
    pub domain: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub last_used: Option<DateTime<Utc>>,
}

/// API response wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl<T> ApiResponse<T> {
    /// Create a successful response with data
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            message: None,
        }
    }

    /// Create a successful response with message
    #[allow(dead_code)]
    pub fn success_with_message(data: T, message: String) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            message: Some(message),
        }
    }

    /// Create an error response
    #[allow(dead_code)]
    pub fn error(error: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(error),
            message: None,
        }
    }
}

/// HTTP API request for authentication
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthRequest {
    pub token: String,
}

/// HTTP API request for printing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiPrintRequest {
    pub printer_id: Option<String>,
    pub document: String,
    pub document_type: String,
    pub options: Option<HashMap<String, serde_json::Value>>,
}

/// HTTP API response for print job creation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrintJobResponse {
    pub job_id: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

/// HTTP API response for job status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobStatusResponse {
    pub job_id: String,
    pub status: String,
    pub progress: f64,
    pub created_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
}

/// HTTP API response for printer list
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrintersResponse {
    pub printers: Vec<ApiPrinter>,
}

/// Printer information for API responses
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiPrinter {
    pub id: String,
    pub name: String,
    pub status: String,
    pub is_default: bool,
    pub capabilities: HashMap<String, serde_json::Value>,
}

/// Error types for the application
#[allow(dead_code)]
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Authentication error: {0}")]
    Auth(String),
    
    #[error("Printer error: {0}")]
    Printer(String),
    
    #[error("Job error: {0}")]
    Job(String),
    
    #[error("CORS error: {0}")]
    Cors(String),
    
    #[error("Settings error: {0}")]
    Settings(String),
    
    #[error("HTTP server error: {0}")]
    Server(String),
    
    #[error("Validation error: {0}")]
    Validation(String),
    
    #[error("Not found: {0}")]
    NotFound(String),
    
    #[error("Internal error: {0}")]
    Internal(String),
    
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Database error: {0}")]
    Db(#[from] rusqlite::Error),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("UUID error: {0}")]
    Uuid(#[from] uuid::Error),
    
    #[error("Chrono parse error: {0}")]
    ChronoParse(#[from] chrono::ParseError),
    
    #[error("Generic error: {0}")]
    Generic(String),
}

/// Result type alias for the application
pub type AppResult<T> = Result<T, AppError>;

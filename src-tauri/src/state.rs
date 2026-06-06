//! Application state management

use crate::db::Db;
use crate::types::*;
use chrono::Utc;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::RwLock as AsyncRwLock;

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    /// Durable application data.
    pub db: Db,
    
    /// Printers storage
    pub printers: Arc<RwLock<HashMap<String, Printer>>>,
    
    /// HTTP server handle
    pub server_handle: Arc<AsyncRwLock<Option<tokio::task::JoinHandle<()>>>>,
    
    /// Server start time for uptime calculation
    pub server_start_time: Arc<RwLock<Option<Instant>>>,
    
    /// Active HTTP connections count
    pub active_connections: Arc<RwLock<u32>>,
    
    /// Default printer ID
    pub default_printer_id: Arc<RwLock<Option<String>>>,
}

impl AppState {
    /// Create a new application state with default values
    pub fn new(db: Db) -> AppResult<Self> {
        Self::seed_default_cors_domains(&db)?;
        
        Ok(Self {
            db,
            printers: Arc::new(RwLock::new(HashMap::new())),
            server_handle: Arc::new(AsyncRwLock::new(None)),
            server_start_time: Arc::new(RwLock::new(None)),
            active_connections: Arc::new(RwLock::new(0)),
            default_printer_id: Arc::new(RwLock::new(None)),
        })
    }

    fn seed_default_cors_domains(db: &Db) -> AppResult<()> {
        if !db.list_domains()?.is_empty() {
            return Ok(());
        }

        let defaults = [
            ("localhost", "Local development"),
            ("127.0.0.1", "Local loopback"),
            ("*.localhost", "Wildcard localhost"),
        ];

        for (domain, description) in defaults {
            db.insert_domain(&CorsDomain {
                id: uuid::Uuid::new_v4().to_string(),
                domain: domain.to_string(),
                description: Some(description.to_string()),
                is_active: true,
                created_at: Utc::now(),
                last_used: None,
            })?;
        }

        Ok(())
    }

    /// Whether the app still needs first-run setup.
    pub fn is_first_run(&self) -> bool {
        self.db.list_tokens().map(|tokens| tokens.is_empty()).unwrap_or(true)
    }
    
    /// Hash a token for secure storage
    pub fn hash_token(token: &str) -> String {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(token.as_bytes());
        format!("{:x}", hasher.finalize())
    }
    
    /// Generate a new secure token
    pub fn generate_token() -> String {
        use rand::Rng;
        let mut rng = rand::rng();
        let token_bytes: Vec<u8> = (0..32).map(|_| rng.random()).collect();
        use base64::{Engine as _, engine::general_purpose};
        format!("pk_live_{}", general_purpose::STANDARD.encode(&token_bytes))
    }
    
    /// Get system status (async version)
    pub async fn get_system_status(&self) -> AppResult<SystemStatus> {
        self.get_system_status_sync()
    }
    
    /// Get system status (sync version)
    pub fn get_system_status_sync(&self) -> AppResult<SystemStatus> {
        let settings = self.db.get_settings()?;
        let jobs = self.db.list_jobs()?;
        let active_connections = *self.active_connections.read();
        let server_start_time = *self.server_start_time.read();
        
        let uptime = if let Some(start_time) = server_start_time {
            start_time.elapsed().as_secs()
        } else {
            0
        };
        
        let total_print_jobs = jobs.len() as u32;
        let active_print_jobs = jobs
            .iter()
            .filter(|job| matches!(job.status, JobStatus::Queued | JobStatus::Printing))
            .count() as u32;
        
        Ok(SystemStatus {
            server_running: server_start_time.is_some(),
            server_port: settings.server_port,
            active_connections,
            total_print_jobs,
            active_print_jobs,
            uptime,
        })
    }
    
    /// Set server running state
    pub fn set_server_running(&self, running: bool) {
        let mut start_time = self.server_start_time.write();
        if running {
            *start_time = Some(Instant::now());
        } else {
            *start_time = None;
        }
    }
    
    /// Increment active connections
    pub fn increment_connections(&self) {
        let mut connections = self.active_connections.write();
        *connections += 1;
    }
    
    /// Decrement active connections
    pub fn decrement_connections(&self) {
        let mut connections = self.active_connections.write();
        if *connections > 0 {
            *connections -= 1;
        }
    }
    
    /// Validate a token and return permissions
    pub fn validate_token(&self, token: &str) -> Option<Vec<String>> {
        let token_hash = Self::hash_token(token);
        let stored_token = self.db.find_token_by_hash(&token_hash).ok().flatten()?;

        if !stored_token.is_active {
            return None;
        }

        if let Some(expires_at) = stored_token.expires_at {
            if Utc::now() > expires_at {
                return None;
            }
        }

        Some(stored_token.permissions)
    }
    
    /// Check if origin is allowed by CORS policy
    #[allow(dead_code)]
    pub fn is_origin_allowed(&self, origin: &str) -> bool {
        // Always allow localhost and 127.0.0.1 for development
        if origin.contains("localhost") || origin.contains("127.0.0.1") {
            return true;
        }
        
        let domains = self.db.list_domains().unwrap_or_default();
        
        for domain in domains {
            if !domain.is_active {
                continue;
            }
            
            if self.matches_domain_pattern(origin, &domain.domain) {
                return true;
            }
        }
        
        false
    }
    
    /// Check if origin matches domain pattern
    #[allow(dead_code)]
    fn matches_domain_pattern(&self, origin: &str, pattern: &str) -> bool {
        // Extract hostname from origin
        let hostname = if let Ok(url) = url::Url::parse(origin) {
            url.host_str().unwrap_or(origin).to_string()
        } else {
            origin.to_string()
        };
        
        // Handle wildcard patterns
        if pattern.starts_with("*.") {
            let base_domain = &pattern[2..];
            return hostname == base_domain || hostname.ends_with(&format!(".{}", base_domain));
        }
        
        // Handle exact match or wildcard
        if pattern == "*" {
            return true;
        }
        
        hostname == pattern
    }
    
    /// Clean up expired tokens
    #[allow(dead_code)]
    pub fn cleanup_expired_tokens(&self) {
        let _ = self.db.cleanup_expired_tokens(Utc::now());
    }
    
    /// Clean up old completed jobs
    #[allow(dead_code)]
    pub fn cleanup_old_jobs(&self) {
        let _ = self.db.cleanup_jobs_older_than(Utc::now() - chrono::Duration::days(30));
    }
    
    /// Get default printer
    pub fn get_default_printer(&self) -> Option<Printer> {
        let default_id = self.default_printer_id.read();
        if let Some(id) = default_id.as_ref() {
            let printers = self.printers.read();
            printers.get(id).cloned()
        } else {
            // If no default is set, return the first online printer
            let printers = self.printers.read();
            printers
                .values()
                .find(|p| matches!(p.status, PrinterStatus::Online))
                .cloned()
        }
    }
    
    /// Set default printer
    pub fn set_default_printer(&self, printer_id: String) {
        let mut default_id = self.default_printer_id.write();
        *default_id = Some(printer_id.clone());
        
        // Update printer records
        let mut printers = self.printers.write();
        for (id, printer) in printers.iter_mut() {
            printer.is_default = id == &printer_id;
        }
    }
    
    /// Get application settings (async)
    pub async fn get_settings(&self) -> AppResult<AppSettings> {
        Ok(self.db.get_settings()?)
    }
    
    /// Update application settings (async)
    pub async fn update_settings(&self, settings: AppSettings) -> AppResult<()> {
        self.db.save_settings(&settings)?;
        Ok(())
    }
    
    /// Set server handle
    #[allow(dead_code)]
    pub async fn set_server_handle(&self, handle: Option<tokio::task::JoinHandle<()>>) {
        let mut server_handle = self.server_handle.write().await;
        *server_handle = handle;
    }
}

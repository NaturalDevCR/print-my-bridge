//! Authentication and token management

use crate::state::AppState;
use crate::types::*;
use chrono::{Duration, Utc};
use std::collections::HashMap;
use tracing::info;
use uuid::Uuid;

/// Get all tokens
pub async fn get_all_tokens(state: &AppState) -> AppResult<Vec<Token>> {
    let tokens = state.tokens.read();
    let mut token_list: Vec<Token> = tokens.values().cloned().collect();
    
    // Remove the actual token value for security (except when just created)
    for token in &mut token_list {
        token.token = None;
    }
    
    // Sort by creation date (newest first)
    token_list.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    
    Ok(token_list)
}

/// Create a new API token
pub async fn create_token(
    name: String,
    permissions: Vec<String>,
    expires_at: Option<String>,
    state: &AppState,
) -> AppResult<Token> {
    // Validate permissions
    let valid_permissions = ["print", "query", "admin"];
    for permission in &permissions {
        if !valid_permissions.contains(&permission.as_str()) {
            return Err(AppError::Auth(format!("Invalid permission: {}", permission)));
        }
    }
    
    if permissions.is_empty() {
        return Err(AppError::Auth("At least one permission is required".to_string()));
    }
    
    // Parse expiration date if provided
    let expires_at_parsed = if let Some(expires_str) = expires_at {
        Some(
            expires_str
                .parse::<chrono::DateTime<Utc>>()
                .map_err(|e| AppError::Auth(format!("Invalid expiration date: {}", e)))?,
        )
    } else {
        // Default expiration based on settings
        let settings = state.settings.read();
        Some(Utc::now() + Duration::days(settings.token_expiration_days as i64))
    };
    
    // Generate token
    let token_value = AppState::generate_token();
    let token_hash = AppState::hash_token(&token_value);
    
    let token = Token {
        id: Uuid::new_v4().to_string(),
        name,
        token: Some(token_value), // Include for initial response
        token_hash,
        permissions,
        created_at: Utc::now(),
        expires_at: expires_at_parsed,
        is_active: true,
    };
    
    // Store token
    {
        let mut tokens = state.tokens.write();
        tokens.insert(token.id.clone(), token.clone());
    }
    
    info!("Created new API token: {} ({})", token.name, token.id);
    
    Ok(token)
}

/// Delete a token
pub async fn delete_token(id: String, state: &AppState) -> AppResult<()> {
    let mut tokens = state.tokens.write();
    
    match tokens.remove(&id) {
        Some(token) => {
            info!("Deleted API token: {} ({})", token.name, token.id);
            Ok(())
        }
        None => Err(AppError::Auth("Token not found".to_string())),
    }
}

/// Regenerate a token (creates new token with same permissions)
pub async fn regenerate_token(id: String, state: &AppState) -> AppResult<Token> {
    let mut tokens = state.tokens.write();
    
    let existing_token = tokens
        .get(&id)
        .ok_or_else(|| AppError::Auth("Token not found".to_string()))?
        .clone();
    
    // Generate new token value
    let new_token_value = AppState::generate_token();
    let new_token_hash = AppState::hash_token(&new_token_value);
    
    let mut new_token = existing_token;
    new_token.token = Some(new_token_value); // Include for response
    new_token.token_hash = new_token_hash;
    new_token.created_at = Utc::now();
    
    // Update stored token
    tokens.insert(id.clone(), new_token.clone());
    
    info!("Regenerated API token: {} ({})", new_token.name, new_token.id);
    
    Ok(new_token)
}

/// Toggle token active status
pub async fn toggle_token_status(id: String, is_active: bool, state: &AppState) -> AppResult<()> {
    let mut tokens = state.tokens.write();
    
    match tokens.get_mut(&id) {
        Some(token) => {
            token.is_active = is_active;
            info!(
                "Token {} ({}) status changed to: {}",
                token.name,
                token.id,
                if is_active { "active" } else { "inactive" }
            );
            Ok(())
        }
        None => Err(AppError::Auth("Token not found".to_string())),
    }
}

/// Update token permissions
pub async fn update_token_permissions(
    id: String,
    permissions: Vec<String>,
    state: &AppState,
) -> AppResult<()> {
    // Validate permissions
    let valid_permissions = ["print", "query", "admin"];
    for permission in &permissions {
        if !valid_permissions.contains(&permission.as_str()) {
            return Err(AppError::Auth(format!("Invalid permission: {}", permission)));
        }
    }
    
    if permissions.is_empty() {
        return Err(AppError::Auth("At least one permission is required".to_string()));
    }
    
    let mut tokens = state.tokens.write();
    
    match tokens.get_mut(&id) {
        Some(token) => {
            token.permissions = permissions;
            info!("Updated permissions for token: {} ({})", token.name, token.id);
            Ok(())
        }
        None => Err(AppError::Auth("Token not found".to_string())),
    }
}

/// Validate a token and return validation result
pub async fn validate_token(token: String, state: &AppState) -> AppResult<ValidationResult> {
    let permissions = state.validate_token(&token);
    
    match permissions {
        Some(perms) => {
            // Find the token to get expiration info
            let token_hash = AppState::hash_token(&token);
            let tokens = state.tokens.read();
            
            let expires_at = tokens
                .values()
                .find(|t| t.token_hash == token_hash)
                .and_then(|t| t.expires_at);
            
            Ok(ValidationResult {
                valid: true,
                permissions: perms,
                expires_at,
            })
        }
        None => Ok(ValidationResult {
            valid: false,
            permissions: vec![],
            expires_at: None,
        }),
    }
}

/// Clean up expired tokens
pub async fn cleanup_expired_tokens(state: &AppState) -> AppResult<u32> {
    let mut tokens = state.tokens.write();
    let now = Utc::now();
    let initial_count = tokens.len();
    
    tokens.retain(|_, token| {
        if let Some(expires_at) = token.expires_at {
            if now > expires_at {
                info!("Removing expired token: {} ({})", token.name, token.id);
                return false;
            }
        }
        true
    });
    
    let removed_count = initial_count - tokens.len();
    
    if removed_count > 0 {
        info!("Cleaned up {} expired tokens", removed_count);
    }
    
    Ok(removed_count as u32)
}

/// Get tokens that will expire soon (within specified days)
pub async fn get_expiring_tokens(state: &AppState, days: i64) -> AppResult<Vec<Token>> {
    let tokens = state.tokens.read();
    let threshold = Utc::now() + Duration::days(days);
    
    let expiring_tokens: Vec<Token> = tokens
        .values()
        .filter(|token| {
            if let Some(expires_at) = token.expires_at {
                expires_at <= threshold && expires_at > Utc::now()
            } else {
                false
            }
        })
        .cloned()
        .collect();
    
    Ok(expiring_tokens)
}

/// Get token statistics
pub async fn get_token_stats(state: &AppState) -> AppResult<HashMap<String, u32>> {
    let tokens = state.tokens.read();
    let now = Utc::now();
    
    let mut stats = HashMap::new();
    
    let total = tokens.len() as u32;
    let active = tokens.values().filter(|t| t.is_active).count() as u32;
    let expired = tokens
        .values()
        .filter(|t| {
            if let Some(expires_at) = t.expires_at {
                now > expires_at
            } else {
                false
            }
        })
        .count() as u32;
    
    let expiring_soon = tokens
        .values()
        .filter(|t| {
            if let Some(expires_at) = t.expires_at {
                let threshold = now + Duration::days(7);
                expires_at <= threshold && expires_at > now
            } else {
                false
            }
        })
        .count() as u32;
    
    stats.insert("total".to_string(), total);
    stats.insert("active".to_string(), active);
    stats.insert("expired".to_string(), expired);
    stats.insert("expiring_soon".to_string(), expiring_soon);
    
    Ok(stats)
}

/// Validate token permissions for specific action
#[allow(dead_code)]
pub fn has_permission(permissions: &[String], required: &str) -> bool {
    permissions.contains(&"admin".to_string()) || permissions.contains(&required.to_string())
}

/// Generate a secure random token
#[allow(dead_code)]
fn generate_secure_token() -> String {
    use rand::Rng;
    let mut rng = rand::rng();
    let token_bytes: Vec<u8> = (0..32).map(|_| rng.random()).collect();
    {
            use base64::{Engine as _, engine::general_purpose};
            general_purpose::STANDARD.encode(&token_bytes)
        }
}
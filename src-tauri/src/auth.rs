//! Authentication and token management

use crate::state::AppState;
use crate::types::*;
use chrono::{Duration, Utc};
use std::collections::HashMap;
use tracing::info;
use uuid::Uuid;

/// Create the initial admin token and return its clear value once.
pub fn create_initial_admin(db: &crate::db::Db) -> AppResult<(String, Token)> {
    if !db.list_tokens()?.is_empty() {
        return Err(AppError::Auth(
            "Initial admin token already exists".to_string(),
        ));
    }

    let value = AppState::generate_token();
    let token = Token {
        id: Uuid::new_v4().to_string(),
        name: "Admin".to_string(),
        token: Some(value.clone()),
        token_hash: AppState::hash_token(&value),
        permissions: vec!["admin".to_string(), "print".to_string(), "query".to_string()],
        created_at: Utc::now(),
        expires_at: None,
        is_active: true,
    };

    db.insert_token(&token)?;

    Ok((value, token))
}

/// Get all tokens
pub async fn get_all_tokens(state: &AppState) -> AppResult<Vec<Token>> {
    let mut token_list = state.db.list_tokens()?;

    // Remove the actual token value for security (except when just created).
    for token in &mut token_list {
        token.token = None;
    }

    Ok(token_list)
}

/// Create a new API token
pub async fn create_token(
    name: String,
    permissions: Vec<String>,
    expires_at: Option<String>,
    state: &AppState,
) -> AppResult<Token> {
    validate_permissions(&permissions)?;

    // Parse expiration date if provided.
    let expires_at_parsed = if let Some(expires_str) = expires_at {
        Some(
            expires_str
                .parse::<chrono::DateTime<Utc>>()
                .map_err(|e| AppError::Auth(format!("Invalid expiration date: {}", e)))?,
        )
    } else {
        let settings = state.get_settings().await?;
        Some(Utc::now() + Duration::days(settings.token_expiration_days as i64))
    };

    let token_value = AppState::generate_token();
    let token_hash = AppState::hash_token(&token_value);

    let token = Token {
        id: Uuid::new_v4().to_string(),
        name,
        token: Some(token_value),
        token_hash,
        permissions,
        created_at: Utc::now(),
        expires_at: expires_at_parsed,
        is_active: true,
    };

    state.db.insert_token(&token)?;

    info!("Created new API token: {} ({})", token.name, token.id);

    Ok(token)
}

/// Delete a token
pub async fn delete_token(id: String, state: &AppState) -> AppResult<()> {
    let token = state
        .db
        .list_tokens()?
        .into_iter()
        .find(|t| t.id == id)
        .ok_or_else(|| AppError::Auth("Token not found".to_string()))?;

    state.db.delete_token(&id)?;
    info!("Deleted API token: {} ({})", token.name, token.id);
    Ok(())
}

/// Regenerate a token (creates new token with same permissions)
pub async fn regenerate_token(id: String, state: &AppState) -> AppResult<Token> {
    let existing_token = state
        .db
        .list_tokens()?
        .into_iter()
        .find(|t| t.id == id)
        .ok_or_else(|| AppError::Auth("Token not found".to_string()))?;

    let new_token_value = AppState::generate_token();
    let new_token_hash = AppState::hash_token(&new_token_value);
    let created_at = Utc::now();

    state
        .db
        .update_token_hash(&id, &new_token_hash, created_at)?;

    let mut new_token = existing_token;
    new_token.token = Some(new_token_value);
    new_token.token_hash = new_token_hash;
    new_token.created_at = created_at;

    info!("Regenerated API token: {} ({})", new_token.name, new_token.id);

    Ok(new_token)
}

/// Toggle token active status
pub async fn toggle_token_status(id: String, is_active: bool, state: &AppState) -> AppResult<()> {
    let token = state
        .db
        .list_tokens()?
        .into_iter()
        .find(|t| t.id == id)
        .ok_or_else(|| AppError::Auth("Token not found".to_string()))?;

    state.db.set_token_active(&id, is_active)?;
    info!(
        "Token {} ({}) status changed to: {}",
        token.name,
        token.id,
        if is_active { "active" } else { "inactive" }
    );
    Ok(())
}

/// Update token permissions
pub async fn update_token_permissions(
    id: String,
    permissions: Vec<String>,
    state: &AppState,
) -> AppResult<()> {
    validate_permissions(&permissions)?;

    let token = state
        .db
        .list_tokens()?
        .into_iter()
        .find(|t| t.id == id)
        .ok_or_else(|| AppError::Auth("Token not found".to_string()))?;

    state.db.set_token_permissions(&id, &permissions)?;
    info!("Updated permissions for token: {} ({})", token.name, token.id);
    Ok(())
}

/// Validate a token and return validation result
pub async fn validate_token(token: String, state: &AppState) -> AppResult<ValidationResult> {
    let token_hash = AppState::hash_token(&token);
    let stored = state
        .db
        .list_tokens()?
        .into_iter()
        .find(|candidate| constant_time_hash_eq(&candidate.token_hash, &token_hash));

    match stored {
        Some(t) if t.is_active && t.expires_at.map_or(true, |expires| Utc::now() <= expires) => {
            Ok(ValidationResult {
                valid: true,
                permissions: t.permissions,
                expires_at: t.expires_at,
            })
        }
        _ => Ok(ValidationResult {
            valid: false,
            permissions: vec![],
            expires_at: None,
        }),
    }
}

/// Clean up expired tokens
pub async fn cleanup_expired_tokens(state: &AppState) -> AppResult<u32> {
    let removed_count = state.db.cleanup_expired_tokens(Utc::now())?;

    if removed_count > 0 {
        info!("Cleaned up {} expired tokens", removed_count);
    }

    Ok(removed_count as u32)
}

/// Get tokens that will expire soon (within specified days)
pub async fn get_expiring_tokens(state: &AppState, days: i64) -> AppResult<Vec<Token>> {
    let threshold = Utc::now() + Duration::days(days);
    let now = Utc::now();

    let mut expiring_tokens: Vec<Token> = state
        .db
        .list_tokens()?
        .into_iter()
        .filter(|token| {
            token
                .expires_at
                .map_or(false, |expires_at| expires_at <= threshold && expires_at > now)
        })
        .collect();

    for token in &mut expiring_tokens {
        token.token = None;
    }

    Ok(expiring_tokens)
}

/// Get token statistics
pub async fn get_token_stats(state: &AppState) -> AppResult<HashMap<String, u32>> {
    let tokens = state.db.list_tokens()?;
    let now = Utc::now();

    let mut stats = HashMap::new();

    let total = tokens.len() as u32;
    let active = tokens.iter().filter(|t| t.is_active).count() as u32;
    let expired = tokens
        .iter()
        .filter(|t| t.expires_at.map_or(false, |expires_at| now > expires_at))
        .count() as u32;

    let expiring_soon = tokens
        .iter()
        .filter(|t| {
            t.expires_at.map_or(false, |expires_at| {
                let threshold = now + Duration::days(7);
                expires_at <= threshold && expires_at > now
            })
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
    use base64::{engine::general_purpose, Engine as _};
    general_purpose::STANDARD.encode(&token_bytes)
}

fn validate_permissions(permissions: &[String]) -> AppResult<()> {
    let valid_permissions = ["print", "query", "admin"];
    for permission in permissions {
        if !valid_permissions.contains(&permission.as_str()) {
            return Err(AppError::Auth(format!("Invalid permission: {}", permission)));
        }
    }

    if permissions.is_empty() {
        return Err(AppError::Auth(
            "At least one permission is required".to_string(),
        ));
    }

    Ok(())
}

pub fn constant_time_hash_eq(a: &str, b: &str) -> bool {
    let left = a.as_bytes();
    let right = b.as_bytes();
    let max_len = left.len().max(right.len());
    let mut diff = left.len() ^ right.len();

    for idx in 0..max_len {
        let a_byte = left.get(idx).copied().unwrap_or(0);
        let b_byte = right.get(idx).copied().unwrap_or(0);
        diff |= (a_byte ^ b_byte) as usize;
    }

    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_run_creates_one_admin_token() {
        let db = crate::db::Db::open_in_memory().unwrap();
        assert!(db.list_tokens().unwrap().is_empty());

        let (value, token) = create_initial_admin(&db).unwrap();

        assert!(value.starts_with("pk_live_"));
        assert_eq!(token.token.as_deref(), Some(value.as_str()));
        let stored = db.list_tokens().unwrap();
        assert_eq!(stored.len(), 1);
        assert!(stored[0].token.is_none());
        assert!(stored[0].permissions.iter().any(|p| p == "admin"));
    }

    #[test]
    fn constant_time_hash_eq_matches_equality_semantics() {
        assert!(constant_time_hash_eq("abc123", "abc123"));
        assert!(!constant_time_hash_eq("abc123", "abc124"));
        assert!(!constant_time_hash_eq("abc123", "abc12300"));
    }
}

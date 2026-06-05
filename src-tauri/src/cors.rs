//! CORS domain management and validation

use crate::state::AppState;
use crate::types::*;
use chrono::Utc;
use std::collections::HashMap;
use tracing::{info, warn};
use url::Url;
use uuid::Uuid;

/// Get all CORS domains
pub async fn get_all_domains(state: &AppState) -> AppResult<Vec<CorsDomain>> {
    Ok(state.db.list_domains()?)
}

/// Add a new CORS domain
pub async fn add_domain(
    domain: String,
    description: Option<String>,
    state: &AppState,
) -> AppResult<CorsDomain> {
    let normalized_domain = normalize_domain(&domain)?;

    if state.db.find_domain_by_name(&normalized_domain)?.is_some() {
        return Err(AppError::Validation("Domain already exists".to_string()));
    }

    let cors_domain = CorsDomain {
        id: Uuid::new_v4().to_string(),
        domain: normalized_domain.clone(),
        description,
        is_active: true,
        created_at: Utc::now(),
        last_used: None,
    };

    state.db.insert_domain(&cors_domain)?;

    info!("Added CORS domain: {}", normalized_domain);

    Ok(cors_domain)
}

/// Remove a CORS domain
pub async fn remove_domain(id: String, state: &AppState) -> AppResult<()> {
    let domain = state
        .db
        .list_domains()?
        .into_iter()
        .find(|d| d.id == id)
        .ok_or_else(|| AppError::NotFound("CORS domain not found".to_string()))?;

    state.db.delete_domain(&id)?;
    info!("Removed CORS domain: {}", domain.domain);
    Ok(())
}

/// Toggle domain active status
pub async fn toggle_domain(id: String, state: &AppState) -> AppResult<CorsDomain> {
    let mut domain = state
        .db
        .list_domains()?
        .into_iter()
        .find(|d| d.id == id)
        .ok_or_else(|| AppError::NotFound("CORS domain not found".to_string()))?;

    domain.is_active = !domain.is_active;
    state.db.set_domain_active(&id, domain.is_active)?;

    info!(
        "Toggled CORS domain {} to {}",
        domain.domain,
        if domain.is_active { "active" } else { "inactive" }
    );

    Ok(domain)
}

/// Update domain description
pub async fn update_domain(
    id: String,
    description: Option<String>,
    state: &AppState,
) -> AppResult<CorsDomain> {
    let mut domain = state
        .db
        .list_domains()?
        .into_iter()
        .find(|d| d.id == id)
        .ok_or_else(|| AppError::NotFound("CORS domain not found".to_string()))?;

    state
        .db
        .update_domain_description(&id, description.clone())?;
    domain.description = description;

    info!("Updated CORS domain: {}", domain.domain);

    Ok(domain)
}

/// Bulk add domains from a list
pub async fn bulk_add_domains(
    domains_input: String,
    state: &AppState,
) -> AppResult<Vec<CorsDomain>> {
    let mut added_domains = Vec::new();
    let mut errors = Vec::new();

    let domain_lines: Vec<&str> = domains_input
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();

    for line in domain_lines {
        let (domain_str, description) = if line.contains(',') {
            let parts: Vec<&str> = line.splitn(2, ',').collect();
            (parts[0].trim(), Some(parts[1].trim().to_string()))
        } else if line.contains('|') {
            let parts: Vec<&str> = line.splitn(2, '|').collect();
            (parts[0].trim(), Some(parts[1].trim().to_string()))
        } else if line.contains(' ') {
            let parts: Vec<&str> = line.splitn(2, ' ').collect();
            (parts[0].trim(), Some(parts[1].trim().to_string()))
        } else {
            (line, None)
        };

        match add_domain(domain_str.to_string(), description, state).await {
            Ok(domain) => added_domains.push(domain),
            Err(e) => errors.push(format!("{}: {}", domain_str, e)),
        }
    }

    if !errors.is_empty() {
        warn!("Bulk add had {} errors: {:?}", errors.len(), errors);
    }

    info!("Bulk added {} CORS domains", added_domains.len());

    Ok(added_domains)
}

/// Import domains from JSON configuration
pub async fn import_domains(
    config_json: String,
    replace_existing: bool,
    state: &AppState,
) -> AppResult<Vec<CorsDomain>> {
    let import_data: serde_json::Value = serde_json::from_str(&config_json)
        .map_err(|e| AppError::Validation(format!("Invalid JSON: {}", e)))?;

    let domains_array = import_data
        .get("domains")
        .and_then(|v| v.as_array())
        .ok_or_else(|| AppError::Validation("Missing 'domains' array in JSON".to_string()))?;

    if replace_existing {
        state.db.clear_domains()?;
        info!("Cleared existing CORS domains for import");
    }

    let mut imported_domains = Vec::new();

    for domain_value in domains_array {
        let domain_obj = domain_value
            .as_object()
            .ok_or_else(|| AppError::Validation("Invalid domain object in JSON".to_string()))?;

        let domain = domain_obj
            .get("domain")
            .and_then(|v| v.as_str())
            .ok_or_else(|| AppError::Validation("Missing 'domain' field".to_string()))?;

        let description = domain_obj
            .get("description")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        match add_domain(domain.to_string(), description, state).await {
            Ok(cors_domain) => imported_domains.push(cors_domain),
            Err(e) => warn!("Failed to import domain {}: {}", domain, e),
        }
    }

    info!("Imported {} CORS domains", imported_domains.len());

    Ok(imported_domains)
}

/// Export domains to JSON configuration
pub async fn export_domains(state: &AppState) -> AppResult<String> {
    let domains = state.db.list_domains()?;

    let export_data = serde_json::json!({
        "version": "1.0",
        "exported_at": Utc::now().to_rfc3339(),
        "domains": domains
    });

    serde_json::to_string_pretty(&export_data)
        .map_err(|e| AppError::Internal(format!("Failed to serialize domains: {}", e)))
}

/// Reset to default domains
pub async fn reset_to_defaults(state: &AppState) -> AppResult<Vec<CorsDomain>> {
    state.db.clear_domains()?;

    let default_domains = vec![
        ("localhost", Some("Local development".to_string())),
        ("127.0.0.1", Some("Local loopback".to_string())),
        ("*.localhost", Some("Wildcard localhost".to_string())),
    ];

    let mut added_domains = Vec::new();

    for (domain, description) in default_domains {
        let cors_domain = CorsDomain {
            id: Uuid::new_v4().to_string(),
            domain: domain.to_string(),
            description,
            is_active: true,
            created_at: Utc::now(),
            last_used: None,
        };

        state.db.insert_domain(&cors_domain)?;
        added_domains.push(cors_domain);
    }

    info!("Reset CORS domains to defaults");

    Ok(added_domains)
}

/// Get domain statistics
pub async fn get_domain_stats(state: &AppState) -> AppResult<HashMap<String, u32>> {
    let domains = state.db.list_domains()?;

    let mut stats = HashMap::new();

    let total = domains.len() as u32;
    let active = domains.iter().filter(|d| d.is_active).count() as u32;
    let inactive = total - active;

    stats.insert("total".to_string(), total);
    stats.insert("active".to_string(), active);
    stats.insert("inactive".to_string(), inactive);

    Ok(stats)
}

/// Check if an origin is allowed by CORS configuration
#[allow(dead_code)]
pub async fn is_origin_allowed(origin: &str, state: &AppState) -> bool {
    let found_domain_id = state
        .db
        .list_domains()
        .unwrap_or_default()
        .into_iter()
        .find(|domain| domain.is_active && matches_domain_pattern(&domain.domain, origin))
        .map(|domain| domain.id);

    if let Some(domain_id) = found_domain_id {
        let _ = state.db.touch_domain_last_used(&domain_id);
        return true;
    }

    false
}

/// Normalize domain format
fn normalize_domain(domain: &str) -> AppResult<String> {
    let domain = domain.trim().to_lowercase();

    let domain = if domain.starts_with("http://") {
        domain.strip_prefix("http://").unwrap()
    } else if domain.starts_with("https://") {
        domain.strip_prefix("https://").unwrap()
    } else {
        &domain
    };

    let domain = domain.trim_end_matches('/');

    let domain = if domain.contains(':') && !domain.starts_with('*') {
        if let Ok(url) = Url::parse(&format!("http://{}", domain)) {
            url.host_str().unwrap_or(domain).to_string()
        } else {
            domain.to_string()
        }
    } else {
        domain.to_string()
    };

    let domain = domain.as_str();

    if domain.is_empty() {
        return Err(AppError::Validation("Domain cannot be empty".to_string()));
    }

    if domain.starts_with('*')
        || domain == "localhost"
        || domain.parse::<std::net::IpAddr>().is_ok()
    {
        return Ok(domain.to_string());
    }

    if !domain.contains('.') && domain != "localhost" {
        return Err(AppError::Validation("Invalid domain format".to_string()));
    }

    Ok(domain.to_string())
}

/// Check if an origin matches a domain pattern
#[allow(dead_code)]
fn matches_domain_pattern(pattern: &str, origin: &str) -> bool {
    let origin_host = if let Ok(url) = Url::parse(origin) {
        url.host_str().unwrap_or(origin).to_lowercase()
    } else {
        origin.to_lowercase()
    };

    let pattern = pattern.to_lowercase();

    if pattern == origin_host {
        return true;
    }

    if pattern.starts_with("*.") {
        let suffix = &pattern[2..];
        return origin_host.ends_with(suffix) || origin_host == suffix;
    }

    if pattern == "*" {
        return true;
    }

    if pattern.parse::<std::net::IpAddr>().is_ok() {
        return pattern == origin_host;
    }

    false
}

/// Validate domain list format
pub fn validate_domain_list(domains_input: &str) -> AppResult<Vec<String>> {
    let mut valid_domains = Vec::new();
    let mut errors = Vec::new();

    let domain_lines: Vec<&str> = domains_input
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();

    for line in domain_lines {
        let domain_str = if line.contains(',') {
            line.splitn(2, ',').next().unwrap().trim()
        } else if line.contains('|') {
            line.splitn(2, '|').next().unwrap().trim()
        } else if line.contains(' ') {
            line.splitn(2, ' ').next().unwrap().trim()
        } else {
            line
        };

        match normalize_domain(domain_str) {
            Ok(normalized) => valid_domains.push(normalized),
            Err(e) => errors.push(format!("{}: {}", domain_str, e)),
        }
    }

    if !errors.is_empty() {
        return Err(AppError::Validation(format!(
            "Invalid domains found: {}",
            errors.join(", ")
        )));
    }

    Ok(valid_domains)
}

/// Get domains that haven't been used recently
pub async fn get_unused_domains(days: i64, state: &AppState) -> AppResult<Vec<CorsDomain>> {
    let cutoff = Utc::now() - chrono::Duration::days(days);

    let unused_domains: Vec<CorsDomain> = state
        .db
        .list_domains()?
        .into_iter()
        .filter(|domain| domain.last_used.map_or(true, |last_used| last_used < cutoff))
        .collect();

    Ok(unused_domains)
}

/// Clean up unused domains
pub async fn cleanup_unused_domains(days: i64, state: &AppState) -> AppResult<u32> {
    let unused_domains = get_unused_domains(days, state).await?;
    let mut removed_count = 0;

    for domain in unused_domains {
        state.db.delete_domain(&domain.id)?;
        removed_count += 1;
        info!("Removed unused CORS domain: {}", domain.domain);
    }

    Ok(removed_count)
}

/// Update CORS domain (alias for update_domain)
#[allow(dead_code)]
pub async fn update_cors_domain(
    id: String,
    description: Option<String>,
    state: &AppState,
) -> AppResult<CorsDomain> {
    update_domain(id, description, state).await
}

//! HTTP API server implementation using Axum

use crate::state::AppState;
use crate::types::*;
use axum::{
    extract::DefaultBodyLimit,
    extract::{Path, State},
    http::{header, HeaderMap, Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Json, Response},
    routing::{delete, get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tower::ServiceBuilder;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tracing::{error, info, warn};

/// Start the HTTP API server
pub async fn start_server(port: u16, state: AppState) -> AppResult<()> {
    // Check if server is already running
    {
        let handle = state.server_handle.read().await;
        if handle.is_some() {
            return Err(AppError::Server("Server is already running".to_string()));
        }
    }

    // Create CORS layer with dynamic origin validation
    let cors_state = state.clone();
    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
        .allow_origin(AllowOrigin::predicate(
            move |origin: &axum::http::HeaderValue, _parts: &axum::http::request::Parts| {
                if let Ok(origin_str) = origin.to_str() {
                    return crate::cors::is_origin_allowed(origin_str, &cors_state);
                }
                false
            },
        ));

    // Build the router
    let app = Router::new()
        // Authentication endpoints
        .route("/api/auth/validate", post(validate_token_handler))
        .route("/api/v1/auth/validate", post(validate_token_handler))
        // Printer endpoints
        .route("/api/printers", get(get_printers_handler))
        .route("/api/v1/printers", get(get_printers_v1_handler))
        // Print job endpoints
        .route("/api/print", post(create_print_job_handler))
        .route("/api/v1/print", post(create_print_job_v1_handler))
        .route("/api/jobs/{job_id}", get(get_job_status_handler))
        .route("/api/jobs/{job_id}", delete(cancel_job_handler))
        .route("/api/v1/jobs/{job_id}", get(get_job_status_v1_handler))
        .route("/api/v1/jobs/{job_id}", delete(cancel_job_handler))
        // Health check
        .route("/health", get(health_check_handler))
        // Add middleware
        .layer(
            ServiceBuilder::new()
                .layer(DefaultBodyLimit::max(crate::security::MAX_BODY_BYTES))
                .layer(cors)
                .layer(middleware::from_fn(
                    crate::security::security_headers_middleware,
                ))
                .layer(middleware::from_fn(crate::security::rate_limit_middleware))
                .layer(middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                ))
                .layer(middleware::from_fn_with_state(
                    state.clone(),
                    connection_counter_middleware,
                )),
        )
        .with_state(state.clone());

    // Start the server
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = TcpListener::bind(addr)
        .await
        .map_err(|e| AppError::Server(format!("Failed to bind to port {}: {}", port, e)))?;

    info!("Starting HTTP server on {}", addr);

    // Spawn the server task
    let server_task = tokio::spawn(async move {
        if let Err(e) = axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        {
            error!("Server error: {}", e);
        }
    });

    // Store the server handle
    {
        let mut handle = state.server_handle.write().await;
        *handle = Some(server_task);
    }

    // Mark server as running
    info!("Setting server running state to true");
    state.set_server_running(true);
    crate::events::emit_server_status(&state);

    // Verify the status was set correctly
    let status = state.get_system_status_sync()?;
    info!(
        "Server status after setting running: server_running={}, server_port={}, uptime={}",
        status.server_running, status.server_port, status.uptime
    );

    Ok(())
}

/// Stop the HTTP API server
pub async fn stop_server(state: &AppState) -> AppResult<()> {
    let mut handle = state.server_handle.write().await;

    if let Some(server_handle) = handle.take() {
        server_handle.abort();
        info!("HTTP server stopped");
    }

    // Mark server as stopped
    state.set_server_running(false);
    crate::events::emit_server_status(state);

    Ok(())
}

/// Authentication middleware
async fn auth_middleware(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut request: axum::extract::Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let path = request.uri().path().to_string();

    // Skip auth for health check and auth validation endpoint
    if path == "/health" || path == "/api/auth/validate" || path == "/api/v1/auth/validate" {
        return Ok(next.run(request).await);
    }

    // Extract authorization header
    let auth_header = headers
        .get("authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "))
        .ok_or(StatusCode::UNAUTHORIZED)?;

    // Validate token and get token_id
    let permissions = state
        .validate_token(auth_header)
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let token_id = state.find_token_by_value(auth_header).map(|token| token.id);

    // Check permissions based on endpoint
    let required_permission = if path.starts_with("/api/print") || path.starts_with("/api/v1/print") {
        "print"
    } else if path.starts_with("/api/printers")
        || path.starts_with("/api/jobs")
        || path.starts_with("/api/v1/printers")
        || path.starts_with("/api/v1/jobs")
    {
        "query"
    } else {
        "query"
    };

    if !permissions.contains(&required_permission.to_string())
        && !permissions.contains(&"admin".to_string())
    {
        return Err(StatusCode::FORBIDDEN);
    }

    // Store token_id in request extensions for downstream handlers
    if let Some(tid) = token_id {
        request.extensions_mut().insert(tid);
    }

    Ok(next.run(request).await)
}

/// Connection counter middleware
async fn connection_counter_middleware(
    State(state): State<AppState>,
    request: axum::extract::Request,
    next: Next,
) -> Response {
    state.increment_connections();
    let response = next.run(request).await;
    state.decrement_connections();
    response
}

/// Health check handler
async fn health_check_handler(State(state): State<AppState>) -> impl IntoResponse {
    let status = state.get_system_status().await.unwrap_or_else(|_| {
        // Fallback status if there's an error
        SystemStatus {
            server_running: false,
            server_port: 0,
            active_connections: 0,
            total_print_jobs: 0,
            active_print_jobs: 0,
            uptime: 0,
        }
    });
    Json(json!({
        "status": "ok",
        "server_running": status.server_running,
        "uptime": status.uptime,
        "active_connections": status.active_connections
    }))
}

/// Validate token handler
async fn validate_token_handler(
    State(state): State<AppState>,
    Json(payload): Json<AuthRequest>,
) -> Result<Json<ApiResponse<ValidationResult>>, StatusCode> {
    match crate::auth::validate_token(payload.token, &state).await {
        Ok(result) => Ok(Json(ApiResponse::success(result))),
        Err(_) => {
            // Return unsuccessful validation result instead of error
            let result = ValidationResult {
                valid: false,
                permissions: vec![],
                expires_at: None,
            };
            Ok(Json(ApiResponse::success(result)))
        }
    }
}

/// Get printers handler
async fn get_printers_handler(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<PrintersResponse>>, StatusCode> {
    let printers = state.printers.read();

    let api_printers: Vec<ApiPrinter> = printers
        .values()
        .map(|p| ApiPrinter {
            id: p.id.clone(),
            name: p.name.clone(),
            status: format!("{:?}", p.status).to_lowercase(),
            is_default: p.is_default,
            capabilities: serde_json::to_value(&p.capabilities)
                .unwrap_or_default()
                .as_object()
                .unwrap_or(&serde_json::Map::new())
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        })
        .collect();

    let response = PrintersResponse {
        printers: api_printers,
    };

    Ok(Json(ApiResponse::success(response)))
}

/// Get printers handler for the versioned camelCase API.
async fn get_printers_v1_handler(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<V1PrintersResponse>>, StatusCode> {
    let printers = state.printers.read();

    let api_printers: Vec<V1ApiPrinter> = printers
        .values()
        .map(|p| V1ApiPrinter {
            id: p.id.clone(),
            name: p.name.clone(),
            status: format!("{:?}", p.status).to_lowercase(),
            is_default: p.is_default,
            capabilities: serde_json::to_value(&p.capabilities)
                .unwrap_or_default()
                .as_object()
                .unwrap_or(&serde_json::Map::new())
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        })
        .collect();

    Ok(Json(ApiResponse::success(V1PrintersResponse {
        printers: api_printers,
    })))
}

/// Mapea el string `document_type` de la API al enum interno.
fn parse_document_type(s: &str) -> Option<DocumentType> {
    match s {
        "pdf" => Some(DocumentType::Pdf),
        "html" => Some(DocumentType::Html),
        "image" => Some(DocumentType::Image),
        "text" => Some(DocumentType::Text),
        "raw" => Some(DocumentType::Raw),
        _ => None,
    }
}

fn print_options_from_map(opts: HashMap<String, serde_json::Value>) -> PrintOptions {
    PrintOptions {
        copies: opts
            .get("copies")
            .and_then(|v| v.as_u64())
            .map(|v| v as u32),
        orientation: opts
            .get("orientation")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        paper_size: opts
            .get("paperSize")
            .or_else(|| opts.get("paper_size"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        color: opts.get("color").and_then(|v| v.as_bool()),
        duplex: opts.get("duplex").and_then(|v| v.as_bool()),
    }
}

/// Create print job handler
async fn create_print_job_handler(
    State(state): State<AppState>,
    request: axum::extract::Request,
) -> Result<Json<ApiResponse<PrintJobResponse>>, StatusCode> {
    // Extract token_id from request extensions (set by auth middleware)
    let token_id = request
        .extensions()
        .get::<String>()
        .cloned()
        .unwrap_or_else(|| "unknown".to_string());

    // Extract JSON payload from request body
    let bytes = axum::body::to_bytes(request.into_body(), crate::security::MAX_BODY_BYTES)
        .await
        .map_err(|_| StatusCode::PAYLOAD_TOO_LARGE)?;
    let payload: ApiPrintRequest =
        serde_json::from_slice(&bytes).map_err(|_| StatusCode::BAD_REQUEST)?;
    // Convert API request to internal format
    let document_type =
        parse_document_type(&payload.document_type).ok_or(StatusCode::BAD_REQUEST)?;

    let print_request = PrintRequest {
        printer_id: payload.printer_id,
        document: payload.document.clone(),
        document_data: payload.document, // Use document as document_data for now
        document_type,
        options: payload.options.map(print_options_from_map),
    };

    // Create the print job
    match crate::jobs::create_print_job(print_request, Some(token_id), &state).await {
        Ok(job) => {
            let response = PrintJobResponse {
                job_id: job.id,
                status: format!("{:?}", job.status).to_lowercase(),
                created_at: job.created_at,
            };
            Ok(Json(ApiResponse::success(response)))
        }
        Err(e) => {
            warn!("Failed to create print job: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// Create print job handler for the versioned camelCase API.
async fn create_print_job_v1_handler(
    State(state): State<AppState>,
    request: axum::extract::Request,
) -> Result<Json<ApiResponse<V1PrintJobResponse>>, StatusCode> {
    let token_id = request
        .extensions()
        .get::<String>()
        .cloned()
        .unwrap_or_else(|| "unknown".to_string());

    let bytes = axum::body::to_bytes(request.into_body(), crate::security::MAX_BODY_BYTES)
        .await
        .map_err(|_| StatusCode::PAYLOAD_TOO_LARGE)?;
    let payload: V1ApiPrintRequest =
        serde_json::from_slice(&bytes).map_err(|_| StatusCode::BAD_REQUEST)?;
    let document_type =
        parse_document_type(&payload.document_type).ok_or(StatusCode::BAD_REQUEST)?;

    let print_request = PrintRequest {
        printer_id: payload.printer_id,
        document: payload.document.clone(),
        document_data: payload.document,
        document_type,
        options: payload.options.map(print_options_from_map),
    };

    match crate::jobs::create_print_job(print_request, Some(token_id), &state).await {
        Ok(job) => Ok(Json(ApiResponse::success(V1PrintJobResponse {
            job_id: job.id,
            status: format!("{:?}", job.status).to_lowercase(),
            created_at: job.created_at,
        }))),
        Err(e) => {
            warn!("Failed to create v1 print job: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// Get job status handler
async fn get_job_status_handler(
    State(state): State<AppState>,
    Path(job_id): Path<String>,
) -> Result<Json<ApiResponse<JobStatusResponse>>, StatusCode> {
    let job = state
        .db
        .get_job(&job_id)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    match job {
        Some(job) => {
            let response = JobStatusResponse {
                job_id: job.id,
                status: format!("{:?}", job.status).to_lowercase(),
                progress: job.progress,
                created_at: job.created_at,
                completed_at: job.completed_at,
                error_message: job.error_message,
            };
            Ok(Json(ApiResponse::success(response)))
        }
        None => Err(StatusCode::NOT_FOUND),
    }
}

/// Get job status handler for the versioned camelCase API.
async fn get_job_status_v1_handler(
    State(state): State<AppState>,
    Path(job_id): Path<String>,
) -> Result<Json<ApiResponse<V1JobStatusResponse>>, StatusCode> {
    let job = state
        .db
        .get_job(&job_id)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    match job {
        Some(job) => Ok(Json(ApiResponse::success(V1JobStatusResponse {
            job_id: job.id,
            status: format!("{:?}", job.status).to_lowercase(),
            progress: job.progress,
            created_at: job.created_at,
            completed_at: job.completed_at,
            error_message: job.error_message,
        }))),
        None => Err(StatusCode::NOT_FOUND),
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct V1ApiPrintRequest {
    #[serde(alias = "printer_id")]
    printer_id: Option<String>,
    document: String,
    #[serde(alias = "document_type")]
    document_type: String,
    options: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct V1PrintJobResponse {
    job_id: String,
    status: String,
    created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct V1JobStatusResponse {
    job_id: String,
    status: String,
    progress: f64,
    created_at: chrono::DateTime<chrono::Utc>,
    completed_at: Option<chrono::DateTime<chrono::Utc>>,
    error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct V1PrintersResponse {
    printers: Vec<V1ApiPrinter>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct V1ApiPrinter {
    id: String,
    name: String,
    status: String,
    is_default: bool,
    capabilities: HashMap<String, serde_json::Value>,
}

/// Cancel job handler
async fn cancel_job_handler(
    State(state): State<AppState>,
    Path(job_id): Path<String>,
) -> Result<Json<ApiResponse<serde_json::Value>>, StatusCode> {
    match crate::jobs::cancel_job(job_id, &state).await {
        Ok(()) => {
            let response = json!({ "cancelled": true });
            Ok(Json(ApiResponse::success(response)))
        }
        Err(e) => {
            warn!("Failed to cancel job: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::types::DocumentType;

    #[test]
    fn parses_all_supported_document_types() {
        assert!(matches!(super::parse_document_type("pdf"), Some(DocumentType::Pdf)));
        assert!(matches!(super::parse_document_type("html"), Some(DocumentType::Html)));
        assert!(matches!(super::parse_document_type("image"), Some(DocumentType::Image)));
        assert!(matches!(super::parse_document_type("text"), Some(DocumentType::Text)));
        assert!(matches!(super::parse_document_type("raw"), Some(DocumentType::Raw)));
        assert!(super::parse_document_type("bogus").is_none());
    }
}

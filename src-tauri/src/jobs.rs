//! Print job management and queue operations

use crate::printers::print_document;
use crate::state::AppState;
use crate::types::*;
use chrono::Utc;
use std::collections::HashMap;
use tracing::{error, info};
use uuid::Uuid;

/// Create a new print job
pub async fn create_print_job(
    request: PrintRequest,
    token_id: Option<String>,
    state: &AppState,
) -> AppResult<PrintJob> {
    let printer_id = request.printer_id.clone().unwrap_or_else(|| {
        state
            .get_default_printer()
            .map(|p| p.id)
            .unwrap_or_default()
    });

    {
        let printers = state.printers.read();
        let printer = printers
            .get(&printer_id)
            .ok_or_else(|| AppError::Printer("Printer not found".to_string()))?;

        if !matches!(printer.status, PrinterStatus::Online) {
            return Err(AppError::Printer("Printer is not available".to_string()));
        }
    }

    let document_data = {
        use base64::{engine::general_purpose, Engine as _};
        let raw_document = if request.document_data.is_empty() {
            request.document.as_str()
        } else {
            request.document_data.as_str()
        };
        let base64_document = raw_document
            .split_once(',')
            .map(|(_, encoded)| encoded)
            .unwrap_or(raw_document);

        general_purpose::STANDARD.decode(base64_document)
    }
    .map_err(|e| AppError::Validation(format!("Invalid base64 data: {}", e)))?;

    if document_data.is_empty() {
        return Err(AppError::Validation("Document data is empty".to_string()));
    }

    let job_id = Uuid::new_v4().to_string();
    let job = PrintJob {
        id: job_id.clone(),
        token_id: token_id.unwrap_or_else(|| "unknown".to_string()),
        printer_id: printer_id.clone(),
        document_type: request.document_type.clone(),
        status: JobStatus::Queued,
        progress: 0.0,
        created_at: Utc::now(),
        started_at: None,
        completed_at: None,
        error_message: None,
        pages_printed: 0,
        total_pages: estimate_page_count(&document_data, &request.document_type),
        options: request.options.clone(),
    };

    state.db.insert_job(&job, None)?;

    info!("Created print job {} for printer {}", job_id, printer_id);

    let state_clone = state.clone();
    let document_data_clone = document_data.clone();
    let job_clone = job.clone();
    let spawned_job_id = job_id.clone();

    tokio::spawn(async move {
        if let Err(e) = process_print_job(job_clone, document_data_clone, &state_clone).await {
            error!("Print job {} failed: {}", spawned_job_id, e);
            let _ = state_clone.db.set_job_status(
                &spawned_job_id,
                JobStatus::Failed,
                None,
                Some(Utc::now()),
                Some(e.to_string()),
            );
        }
    });

    Ok(job)
}

/// Process a print job
async fn process_print_job(
    mut job: PrintJob,
    document_data: Vec<u8>,
    state: &AppState,
) -> AppResult<()> {
    let started_at = Utc::now();
    state
        .db
        .set_job_status(&job.id, JobStatus::Printing, Some(started_at), None, None)?;
    job.status = JobStatus::Printing;
    job.started_at = Some(started_at);

    info!("Starting print job: {}", job.id);

    match print_document(
        &job.printer_id,
        &document_data,
        &job.document_type,
        &job.options,
        state,
    )
    .await
    {
        Ok(_) => {
            state.db.set_job_status(
                &job.id,
                JobStatus::Completed,
                None,
                Some(Utc::now()),
                None,
            )?;
            state
                .db
                .set_job_progress(&job.id, 100.0, job.total_pages)?;

            info!("Print job {} completed successfully", job.id);
            Ok(())
        }
        Err(e) => {
            error!("Print job {} failed: {}", job.id, e);
            state.db.set_job_status(
                &job.id,
                JobStatus::Failed,
                None,
                Some(Utc::now()),
                Some(e.to_string()),
            )?;
            Err(e)
        }
    }
}

/// Get all print jobs
pub async fn get_all_jobs(state: &AppState) -> AppResult<Vec<PrintJob>> {
    Ok(state.db.list_jobs()?)
}

/// Get job by ID
pub async fn get_job_by_id(id: String, state: &AppState) -> AppResult<PrintJob> {
    state
        .db
        .get_job(&id)?
        .ok_or_else(|| AppError::NotFound("Print job not found".to_string()))
}

/// Update job status
pub async fn update_job_status(id: String, status: JobStatus, state: &AppState) -> AppResult<()> {
    let job = get_job_by_id(id.clone(), state).await?;
    let old_status = job.status.clone();

    let started_at = if matches!(status, JobStatus::Printing) && job.started_at.is_none() {
        Some(Utc::now())
    } else {
        None
    };
    let completed_at = if matches!(
        status,
        JobStatus::Completed | JobStatus::Failed | JobStatus::Cancelled
    ) && job.completed_at.is_none()
    {
        Some(Utc::now())
    } else {
        None
    };

    state
        .db
        .set_job_status(&id, status.clone(), started_at, completed_at, job.error_message)?;

    info!(
        "Job {} status updated from {:?} to {:?}",
        id, old_status, status
    );

    Ok(())
}

/// Cancel a print job
pub async fn cancel_job(id: String, state: &AppState) -> AppResult<()> {
    let job = get_job_by_id(id.clone(), state).await?;

    match job.status {
        JobStatus::Queued | JobStatus::Printing => {
            state.db.set_job_status(
                &id,
                JobStatus::Cancelled,
                None,
                Some(Utc::now()),
                job.error_message,
            )?;
            info!("Cancelled print job: {}", id);
            Ok(())
        }
        _ => Err(AppError::Validation(
            "Job cannot be cancelled in current status".to_string(),
        )),
    }
}

/// Retry a failed print job
pub async fn retry_job(id: String, state: &AppState) -> AppResult<PrintJob> {
    let original_job = get_job_by_id(id.clone(), state).await?;

    if !matches!(original_job.status, JobStatus::Failed) {
        return Err(AppError::Validation(
            "Only failed jobs can be retried".to_string(),
        ));
    }

    let new_job_id = Uuid::new_v4().to_string();
    let new_job = PrintJob {
        id: new_job_id.clone(),
        token_id: original_job.token_id.clone(),
        printer_id: original_job.printer_id.clone(),
        document_type: original_job.document_type.clone(),
        status: JobStatus::Queued,
        progress: 0.0,
        created_at: Utc::now(),
        started_at: None,
        completed_at: None,
        error_message: None,
        pages_printed: 0,
        total_pages: original_job.total_pages,
        options: original_job.options.clone(),
    };

    state.db.insert_job(&new_job, None)?;

    info!("Created retry job {} for original job {}", new_job_id, id);

    Ok(new_job)
}

/// Delete a print job
pub async fn delete_job(id: String, state: &AppState) -> AppResult<()> {
    let job = get_job_by_id(id.clone(), state).await?;

    match job.status {
        JobStatus::Completed | JobStatus::Failed | JobStatus::Cancelled => {
            state.db.delete_job(&id)?;
            info!("Deleted print job: {}", id);
            Ok(())
        }
        _ => Err(AppError::Validation(
            "Cannot delete active print job".to_string(),
        )),
    }
}

/// Get job statistics
pub async fn get_job_stats(state: &AppState) -> AppResult<HashMap<String, u32>> {
    let jobs = state.db.list_jobs()?;

    let mut stats = HashMap::new();

    let total = jobs.len() as u32;
    let queued = jobs
        .iter()
        .filter(|j| matches!(j.status, JobStatus::Queued))
        .count() as u32;
    let printing = jobs
        .iter()
        .filter(|j| matches!(j.status, JobStatus::Printing))
        .count() as u32;
    let completed = jobs
        .iter()
        .filter(|j| matches!(j.status, JobStatus::Completed))
        .count() as u32;
    let failed = jobs
        .iter()
        .filter(|j| matches!(j.status, JobStatus::Failed))
        .count() as u32;
    let cancelled = jobs
        .iter()
        .filter(|j| matches!(j.status, JobStatus::Cancelled))
        .count() as u32;

    stats.insert("total".to_string(), total);
    stats.insert("queued".to_string(), queued);
    stats.insert("printing".to_string(), printing);
    stats.insert("active".to_string(), queued + printing);
    stats.insert("completed".to_string(), completed);
    stats.insert("failed".to_string(), failed);
    stats.insert("cancelled".to_string(), cancelled);

    Ok(stats)
}

/// Get recent jobs (last 24 hours)
pub async fn get_recent_jobs(state: &AppState) -> AppResult<Vec<PrintJob>> {
    let cutoff = Utc::now() - chrono::Duration::hours(24);

    let recent_jobs: Vec<PrintJob> = state
        .db
        .list_jobs()?
        .into_iter()
        .filter(|job| job.created_at > cutoff)
        .collect();

    Ok(recent_jobs)
}

/// Clean up old completed jobs
pub async fn cleanup_old_jobs(state: &AppState, max_age_days: i64) -> AppResult<u32> {
    let cutoff = Utc::now() - chrono::Duration::days(max_age_days);
    let removed_count = state.db.cleanup_jobs_older_than(cutoff)?;

    if removed_count > 0 {
        info!("Cleaned up {} old print jobs", removed_count);
    }

    Ok(removed_count as u32)
}

/// Estimate page count from document data
fn estimate_page_count(document_data: &[u8], document_type: &DocumentType) -> u32 {
    match document_type {
        DocumentType::Pdf => {
            let size_kb = document_data.len() / 1024;
            std::cmp::max(1, (size_kb / 50) as u32)
        }
        DocumentType::Html => {
            let content_length = document_data.len();
            std::cmp::max(1, (content_length / 3000) as u32)
        }
        DocumentType::Image | DocumentType::Raw => 1,
        DocumentType::Text => {
            let char_count = String::from_utf8_lossy(document_data).len();
            std::cmp::max(1, (char_count / 2500) as u32)
        }
    }
}

/// Get active jobs (queued or printing)
pub async fn get_active_jobs(state: &AppState) -> AppResult<Vec<PrintJob>> {
    let mut active_jobs: Vec<PrintJob> = state
        .db
        .list_jobs()?
        .into_iter()
        .filter(|job| matches!(job.status, JobStatus::Queued | JobStatus::Printing))
        .collect();

    active_jobs.sort_by(|a, b| a.created_at.cmp(&b.created_at));

    Ok(active_jobs)
}

/// Get jobs by status
pub async fn get_jobs_by_status(status: JobStatus, state: &AppState) -> AppResult<Vec<PrintJob>> {
    let filtered_jobs: Vec<PrintJob> = state
        .db
        .list_jobs()?
        .into_iter()
        .filter(|job| job.status == status)
        .collect();

    Ok(filtered_jobs)
}

/// Get jobs for a specific printer
pub async fn get_jobs_by_printer(printer_id: String, state: &AppState) -> AppResult<Vec<PrintJob>> {
    let printer_jobs: Vec<PrintJob> = state
        .db
        .list_jobs()?
        .into_iter()
        .filter(|job| job.printer_id == printer_id)
        .collect();

    Ok(printer_jobs)
}

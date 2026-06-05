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
    // Validate printer exists and is available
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

    // Decode document data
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

    // Create print job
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

    // Store job
    {
        let mut jobs = state.jobs.write();
        jobs.insert(job_id.clone(), job.clone());
    }

    info!("Created print job {} for printer {}", job_id, printer_id);

    // Start printing asynchronously
    let state_clone = state.clone();
    let document_data_clone = document_data.clone();
    let job_clone = job.clone();

    tokio::spawn(async move {
        if let Err(e) = process_print_job(job_clone, document_data_clone, &state_clone).await {
            error!("Print job {} failed: {}", job_id, e);

            // Update job status to failed
            let mut jobs = state_clone.jobs.write();
            if let Some(job) = jobs.get_mut(&job_id) {
                job.status = JobStatus::Failed;
                job.error_message = Some(e.to_string());
                job.completed_at = Some(Utc::now());
            }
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
    // Update job status to printing
    {
        let mut jobs = state.jobs.write();
        if let Some(stored_job) = jobs.get_mut(&job.id) {
            stored_job.status = JobStatus::Printing;
            stored_job.started_at = Some(Utc::now());
            job = stored_job.clone();
        }
    }

    info!("Starting print job: {}", job.id);

    // Perform the actual printing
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
            // Update job status to completed
            let mut jobs = state.jobs.write();
            if let Some(stored_job) = jobs.get_mut(&job.id) {
                stored_job.status = JobStatus::Completed;
                stored_job.completed_at = Some(Utc::now());
                stored_job.progress = 100.0;
                stored_job.pages_printed = stored_job.total_pages; // Assume all pages printed successfully
            }

            info!("Print job {} completed successfully", job.id);
            Ok(())
        }
        Err(e) => {
            error!("Print job {} failed: {}", job.id, e);

            // Update job status to failed
            let mut jobs = state.jobs.write();
            if let Some(stored_job) = jobs.get_mut(&job.id) {
                stored_job.status = JobStatus::Failed;
                stored_job.error_message = Some(e.to_string());
                stored_job.completed_at = Some(Utc::now());
            }

            Err(e)
        }
    }
}

/// Get all print jobs
pub async fn get_all_jobs(state: &AppState) -> AppResult<Vec<PrintJob>> {
    let jobs = state.jobs.read();
    let mut job_list: Vec<PrintJob> = jobs.values().cloned().collect();

    // Sort by creation time (newest first)
    job_list.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    Ok(job_list)
}

/// Get job by ID
pub async fn get_job_by_id(id: String, state: &AppState) -> AppResult<PrintJob> {
    let jobs = state.jobs.read();

    jobs.get(&id)
        .cloned()
        .ok_or_else(|| AppError::NotFound("Print job not found".to_string()))
}

/// Update job status
pub async fn update_job_status(id: String, status: JobStatus, state: &AppState) -> AppResult<()> {
    let mut jobs = state.jobs.write();

    match jobs.get_mut(&id) {
        Some(job) => {
            let old_status = job.status.clone();
            job.status = status.clone();

            // Update timestamps based on status
            match status {
                JobStatus::Printing => {
                    if job.started_at.is_none() {
                        job.started_at = Some(Utc::now());
                    }
                }
                JobStatus::Completed | JobStatus::Failed | JobStatus::Cancelled => {
                    if job.completed_at.is_none() {
                        job.completed_at = Some(Utc::now());
                    }
                }
                _ => {}
            }

            info!(
                "Job {} status updated from {:?} to {:?}",
                id, old_status, status
            );

            Ok(())
        }
        None => Err(AppError::NotFound("Print job not found".to_string())),
    }
}

/// Cancel a print job
pub async fn cancel_job(id: String, state: &AppState) -> AppResult<()> {
    let mut jobs = state.jobs.write();

    match jobs.get_mut(&id) {
        Some(job) => match job.status {
            JobStatus::Queued | JobStatus::Printing => {
                job.status = JobStatus::Cancelled;
                job.completed_at = Some(Utc::now());

                info!("Cancelled print job: {}", id);
                Ok(())
            }
            _ => Err(AppError::Validation(
                "Job cannot be cancelled in current status".to_string(),
            )),
        },
        None => Err(AppError::NotFound("Print job not found".to_string())),
    }
}

/// Retry a failed print job
pub async fn retry_job(id: String, state: &AppState) -> AppResult<PrintJob> {
    let original_job = {
        let jobs = state.jobs.read();
        jobs.get(&id)
            .cloned()
            .ok_or_else(|| AppError::NotFound("Print job not found".to_string()))?
    };

    if !matches!(original_job.status, JobStatus::Failed) {
        return Err(AppError::Validation(
            "Only failed jobs can be retried".to_string(),
        ));
    }

    // Create a new job based on the original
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

    // Store new job
    {
        let mut jobs = state.jobs.write();
        jobs.insert(new_job_id.clone(), new_job.clone());
    }

    info!("Created retry job {} for original job {}", new_job_id, id);

    // Note: In a real implementation, you would need to store the original document data
    // to be able to retry the job. For now, we'll just create the job record.

    Ok(new_job)
}

/// Delete a print job
pub async fn delete_job(id: String, state: &AppState) -> AppResult<()> {
    let mut jobs = state.jobs.write();

    match jobs.remove(&id) {
        Some(job) => {
            // Only allow deletion of completed, failed, or cancelled jobs
            match job.status {
                JobStatus::Completed | JobStatus::Failed | JobStatus::Cancelled => {
                    info!("Deleted print job: {}", id);
                    Ok(())
                }
                _ => {
                    // Put it back
                    jobs.insert(id, job);
                    Err(AppError::Validation(
                        "Cannot delete active print job".to_string(),
                    ))
                }
            }
        }
        None => Err(AppError::NotFound("Print job not found".to_string())),
    }
}

/// Get job statistics
pub async fn get_job_stats(state: &AppState) -> AppResult<HashMap<String, u32>> {
    let jobs = state.jobs.read();

    let mut stats = HashMap::new();

    let total = jobs.len() as u32;
    let queued = jobs
        .values()
        .filter(|j| matches!(j.status, JobStatus::Queued))
        .count() as u32;
    let printing = jobs
        .values()
        .filter(|j| matches!(j.status, JobStatus::Printing))
        .count() as u32;
    let completed = jobs
        .values()
        .filter(|j| matches!(j.status, JobStatus::Completed))
        .count() as u32;
    let failed = jobs
        .values()
        .filter(|j| matches!(j.status, JobStatus::Failed))
        .count() as u32;
    let cancelled = jobs
        .values()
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
    let jobs = state.jobs.read();
    let cutoff = Utc::now() - chrono::Duration::hours(24);

    let mut recent_jobs: Vec<PrintJob> = jobs
        .values()
        .filter(|job| job.created_at > cutoff)
        .cloned()
        .collect();

    // Sort by creation time (newest first)
    recent_jobs.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    Ok(recent_jobs)
}

/// Clean up old completed jobs
pub async fn cleanup_old_jobs(state: &AppState, max_age_days: i64) -> AppResult<u32> {
    let mut jobs = state.jobs.write();
    let cutoff = Utc::now() - chrono::Duration::days(max_age_days);

    let mut removed_count = 0;
    let job_ids_to_remove: Vec<String> = jobs
        .iter()
        .filter(|(_, job)| {
            matches!(
                job.status,
                JobStatus::Completed | JobStatus::Failed | JobStatus::Cancelled
            ) && job.created_at < cutoff
        })
        .map(|(id, _)| id.clone())
        .collect();

    for job_id in job_ids_to_remove {
        jobs.remove(&job_id);
        removed_count += 1;
    }

    if removed_count > 0 {
        info!("Cleaned up {} old print jobs", removed_count);
    }

    Ok(removed_count)
}

/// Estimate page count from document data
fn estimate_page_count(document_data: &[u8], document_type: &DocumentType) -> u32 {
    match document_type {
        DocumentType::Pdf => {
            // For PDF, we could parse the PDF to get actual page count
            // For now, estimate based on file size (rough approximation)
            let size_kb = document_data.len() / 1024;
            std::cmp::max(1, (size_kb / 50) as u32) // Assume ~50KB per page
        }
        DocumentType::Html => {
            // For HTML, estimate based on content length
            let content_length = document_data.len();
            std::cmp::max(1, (content_length / 3000) as u32) // Assume ~3KB per page
        }
        DocumentType::Image => {
            // Images are typically single page
            1
        }
        DocumentType::Text => {
            // For text, estimate based on character count
            let char_count = String::from_utf8_lossy(document_data).len();
            std::cmp::max(1, (char_count / 2500) as u32) // Assume ~2500 chars per page
        }
    }
}

/// Get active jobs (queued or printing)
pub async fn get_active_jobs(state: &AppState) -> AppResult<Vec<PrintJob>> {
    let jobs = state.jobs.read();

    let mut active_jobs: Vec<PrintJob> = jobs
        .values()
        .filter(|job| matches!(job.status, JobStatus::Queued | JobStatus::Printing))
        .cloned()
        .collect();

    // Sort by creation time (oldest first for queue order)
    active_jobs.sort_by(|a, b| a.created_at.cmp(&b.created_at));

    Ok(active_jobs)
}

/// Get jobs by status
pub async fn get_jobs_by_status(status: JobStatus, state: &AppState) -> AppResult<Vec<PrintJob>> {
    let jobs = state.jobs.read();

    let mut filtered_jobs: Vec<PrintJob> = jobs
        .values()
        .filter(|job| job.status == status)
        .cloned()
        .collect();

    // Sort by creation time (newest first)
    filtered_jobs.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    Ok(filtered_jobs)
}

/// Get jobs for a specific printer
pub async fn get_jobs_by_printer(printer_id: String, state: &AppState) -> AppResult<Vec<PrintJob>> {
    let jobs = state.jobs.read();

    let mut printer_jobs: Vec<PrintJob> = jobs
        .values()
        .filter(|job| job.printer_id == printer_id)
        .cloned()
        .collect();

    // Sort by creation time (newest first)
    printer_jobs.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    Ok(printer_jobs)
}

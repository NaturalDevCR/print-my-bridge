//! CRUD de jobs.

use crate::db::Db;
use crate::types::{DocumentType, JobStatus, PrintJob, PrintOptions};
use chrono::{DateTime, Utc};
use rusqlite::types::Type;
use rusqlite::OptionalExtension;

impl Db {
    pub fn insert_job(&self, job: &PrintJob, document_ref: Option<&str>) -> rusqlite::Result<()> {
        let options = encode_options(job.options.as_ref())?;
        self.with(|c| {
            c.execute(
                "INSERT INTO jobs (
                    id,token_id,printer_id,document_type,status,options,progress,pages_printed,total_pages,
                    created_at,started_at,completed_at,error_message,document_ref
                 )
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
                rusqlite::params![
                    job.id,
                    job.token_id,
                    job.printer_id,
                    document_type_to_str(&job.document_type),
                    job_status_to_str(&job.status),
                    options,
                    job.progress,
                    job.pages_printed as i64,
                    job.total_pages as i64,
                    job.created_at,
                    job.started_at,
                    job.completed_at,
                    job.error_message,
                    document_ref,
                ],
            )?;
            Ok(())
        })
    }

    pub fn list_jobs(&self) -> rusqlite::Result<Vec<PrintJob>> {
        self.with(|c| {
            let mut stmt = c.prepare(
                "SELECT id,token_id,printer_id,document_type,status,options,progress,pages_printed,total_pages,
                        created_at,started_at,completed_at,error_message
                 FROM jobs
                 ORDER BY created_at DESC",
            )?;
            let rows = stmt.query_map([], job_from_row)?;
            rows.collect()
        })
    }

    pub fn get_job(&self, id: &str) -> rusqlite::Result<Option<PrintJob>> {
        self.with(|c| {
            c.query_row(
                "SELECT id,token_id,printer_id,document_type,status,options,progress,pages_printed,total_pages,
                        created_at,started_at,completed_at,error_message
                 FROM jobs
                 WHERE id=?1",
                rusqlite::params![id],
                job_from_row,
            )
            .optional()
        })
    }

    pub fn set_job_status(
        &self,
        id: &str,
        status: JobStatus,
        started_at: Option<DateTime<Utc>>,
        completed_at: Option<DateTime<Utc>>,
        error_message: Option<String>,
    ) -> rusqlite::Result<usize> {
        self.with(|c| {
            c.execute(
                "UPDATE jobs
                 SET status=?2, started_at=COALESCE(?3, started_at), completed_at=COALESCE(?4, completed_at), error_message=?5
                 WHERE id=?1",
                rusqlite::params![
                    id,
                    job_status_to_str(&status),
                    started_at,
                    completed_at,
                    error_message,
                ],
            )
        })
    }

    pub fn set_job_progress(
        &self,
        id: &str,
        progress: f64,
        pages_printed: u32,
    ) -> rusqlite::Result<usize> {
        self.with(|c| {
            c.execute(
                "UPDATE jobs SET progress=?2, pages_printed=?3 WHERE id=?1",
                rusqlite::params![id, progress, pages_printed as i64],
            )
        })
    }

    pub fn delete_job(&self, id: &str) -> rusqlite::Result<usize> {
        self.with(|c| c.execute("DELETE FROM jobs WHERE id=?1", rusqlite::params![id]))
    }

    #[allow(dead_code)]
    pub fn get_document_ref(&self, id: &str) -> rusqlite::Result<Option<String>> {
        self.with(|c| {
            c.query_row(
                "SELECT document_ref FROM jobs WHERE id=?1",
                rusqlite::params![id],
                |r| r.get(0),
            )
            .optional()
            .map(|v: Option<Option<String>>| v.flatten())
        })
    }

    pub fn cleanup_jobs_older_than(&self, cutoff: DateTime<Utc>) -> rusqlite::Result<usize> {
        self.with(|c| {
            c.execute(
                "DELETE FROM jobs
                 WHERE created_at < ?1
                   AND status IN ('completed','failed','cancelled')",
                rusqlite::params![cutoff],
            )
        })
    }
}

fn encode_options(options: Option<&PrintOptions>) -> rusqlite::Result<Option<String>> {
    options
        .map(serde_json::to_string)
        .transpose()
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
}

fn decode_options(raw: Option<String>) -> rusqlite::Result<Option<PrintOptions>> {
    raw.map(|json| {
        serde_json::from_str(&json).map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(5, Type::Text, Box::new(e))
        })
    })
    .transpose()
}

fn document_type_to_str(document_type: &DocumentType) -> &'static str {
    match document_type {
        DocumentType::Pdf => "pdf",
        DocumentType::Html => "html",
        DocumentType::Image => "image",
        DocumentType::Text => "text",
        DocumentType::Raw => "raw",
    }
}

fn document_type_from_str(raw: String) -> rusqlite::Result<DocumentType> {
    match raw.as_str() {
        "pdf" => Ok(DocumentType::Pdf),
        "html" => Ok(DocumentType::Html),
        "image" => Ok(DocumentType::Image),
        "text" => Ok(DocumentType::Text),
        "raw" => Ok(DocumentType::Raw),
        _ => Err(rusqlite::Error::FromSqlConversionFailure(
            3,
            Type::Text,
            format!("invalid document_type `{raw}`").into(),
        )),
    }
}

fn job_status_to_str(status: &JobStatus) -> &'static str {
    match status {
        JobStatus::Pending => "pending",
        JobStatus::Queued => "queued",
        JobStatus::Printing => "printing",
        JobStatus::Completed => "completed",
        JobStatus::Failed => "failed",
        JobStatus::Cancelled => "cancelled",
    }
}

fn job_status_from_str(raw: String) -> rusqlite::Result<JobStatus> {
    match raw.as_str() {
        "pending" => Ok(JobStatus::Pending),
        "queued" => Ok(JobStatus::Queued),
        "printing" => Ok(JobStatus::Printing),
        "completed" => Ok(JobStatus::Completed),
        "failed" => Ok(JobStatus::Failed),
        "cancelled" => Ok(JobStatus::Cancelled),
        _ => Err(rusqlite::Error::FromSqlConversionFailure(
            4,
            Type::Text,
            format!("invalid job status `{raw}`").into(),
        )),
    }
}

fn job_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<PrintJob> {
    let document_type: String = row.get(3)?;
    let status: String = row.get(4)?;
    let options: Option<String> = row.get(5)?;
    Ok(PrintJob {
        id: row.get(0)?,
        token_id: row.get(1)?,
        printer_id: row.get(2)?,
        document_type: document_type_from_str(document_type)?,
        status: job_status_from_str(status)?,
        options: decode_options(options)?,
        progress: row.get(6)?,
        pages_printed: row.get::<_, i64>(7)? as u32,
        total_pages: row.get::<_, i64>(8)? as u32,
        created_at: row.get(9)?,
        started_at: row.get(10)?,
        completed_at: row.get(11)?,
        error_message: row.get(12)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn mk_job() -> PrintJob {
        PrintJob {
            id: "j1".into(),
            token_id: "t1".into(),
            printer_id: "p1".into(),
            document_type: DocumentType::Pdf,
            status: JobStatus::Queued,
            options: None,
            progress: 0.0,
            pages_printed: 0,
            total_pages: 2,
            created_at: Utc::now(),
            started_at: None,
            completed_at: None,
            error_message: None,
        }
    }

    #[test]
    fn insert_get_update_status() {
        let db = Db::open_in_memory().unwrap();
        db.insert_job(&mk_job(), Some("jobs/j1.bin")).unwrap();
        assert_eq!(db.get_job("j1").unwrap().unwrap().status, JobStatus::Queued);

        db.set_job_status(
            "j1",
            JobStatus::Completed,
            Some(Utc::now()),
            Some(Utc::now()),
            None,
        )
        .unwrap();

        let job = db.get_job("j1").unwrap().unwrap();
        assert_eq!(job.status, JobStatus::Completed);
        assert_eq!(db.get_document_ref("j1").unwrap(), Some("jobs/j1.bin".into()));
    }
}

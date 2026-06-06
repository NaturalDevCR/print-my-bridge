//! Audit log repository.

use crate::db::Db;
use chrono::{DateTime, Utc};
use serde::Serialize;

#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditEntry {
    pub id: i64,
    pub ts: DateTime<Utc>,
    pub actor: String,
    pub action: String,
    pub detail: Option<String>,
}

impl Db {
    #[allow(dead_code)]
    pub fn append_audit(
        &self,
        actor: &str,
        action: &str,
        detail: Option<&str>,
    ) -> rusqlite::Result<()> {
        self.with(|c| {
            c.execute(
                "INSERT INTO audit_log (ts,actor,action,detail) VALUES (?1,?2,?3,?4)",
                rusqlite::params![Utc::now(), actor, action, detail],
            )?;
            Ok(())
        })
    }

    #[allow(dead_code)]
    pub fn list_audit(&self, limit: u32) -> rusqlite::Result<Vec<AuditEntry>> {
        self.with(|c| {
            let mut stmt = c.prepare(
                "SELECT id,ts,actor,action,detail
                 FROM audit_log
                 ORDER BY id DESC
                 LIMIT ?1",
            )?;
            let rows = stmt.query_map(rusqlite::params![limit as i64], |r| {
                Ok(AuditEntry {
                    id: r.get(0)?,
                    ts: r.get(1)?,
                    actor: r.get(2)?,
                    action: r.get(3)?,
                    detail: r.get(4)?,
                })
            })?;
            rows.collect()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_then_list() {
        let db = Db::open_in_memory().unwrap();
        db.append_audit("system", "created", Some("detail")).unwrap();
        let entries = db.list_audit(10).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].actor, "system");
        assert_eq!(entries[0].action, "created");
        assert_eq!(entries[0].detail.as_deref(), Some("detail"));
    }
}

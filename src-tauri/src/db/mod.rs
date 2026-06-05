//! Capa de persistencia SQLite.

use parking_lot::Mutex;
use rusqlite::Connection;
use std::path::Path;
use std::sync::Arc;

mod migrations;
pub mod repo_audit;
pub mod repo_cors;
pub mod repo_jobs;
pub mod repo_settings;
pub mod repo_tokens;

#[derive(Clone)]
pub struct Db {
    conn: Arc<Mutex<Connection>>,
}

impl Db {
    /// Abre (o crea) la DB en `path` y aplica migraciones.
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        let conn = Connection::open(path)?;
        Self::from_conn(conn)
    }

    /// DB en memoria (para tests).
    #[cfg(test)]
    pub fn open_in_memory() -> rusqlite::Result<Self> {
        let conn = Connection::open_in_memory()?;
        Self::from_conn(conn)
    }

    fn from_conn(conn: Connection) -> rusqlite::Result<Self> {
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
        migrations::run(&conn)?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    pub(crate) fn with<T>(
        &self,
        f: impl FnOnce(&Connection) -> rusqlite::Result<T>,
    ) -> rusqlite::Result<T> {
        let guard = self.conn.lock();
        f(&guard)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{AppSettings, CorsDomain};
    use chrono::Utc;

    #[test]
    fn migrations_apply_and_set_version() {
        let db = Db::open_in_memory().unwrap();
        let v: i64 = db
            .with(|c| c.query_row("SELECT MAX(version) FROM schema_version", [], |r| r.get(0)))
            .unwrap();
        assert!(v >= 1);
    }

    #[test]
    fn sqlite_file_persists_settings_and_domains_after_reopen() {
        let dir = std::env::temp_dir().join(format!(
            "print-my-bridge-db-test-{}",
            uuid::Uuid::new_v4()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("printbridge.db");

        {
            let db = Db::open(&path).unwrap();
            let settings = AppSettings {
                server_port: 9100,
                ..AppSettings::default()
            };
            db.save_settings(&settings).unwrap();
            db.insert_domain(&CorsDomain {
                id: "cors-1".into(),
                domain: "example.com".into(),
                description: Some("Persisted".into()),
                is_active: true,
                created_at: Utc::now(),
                last_used: None,
            })
            .unwrap();
        }

        {
            let db = Db::open(&path).unwrap();
            assert_eq!(db.get_settings().unwrap().server_port, 9100);
            assert_eq!(
                db.find_domain_by_name("example.com")
                    .unwrap()
                    .unwrap()
                    .description
                    .as_deref(),
                Some("Persisted")
            );
        }

        std::fs::remove_dir_all(&dir).unwrap();
    }
}

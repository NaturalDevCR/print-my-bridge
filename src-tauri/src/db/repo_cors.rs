//! CRUD de dominios CORS.

use crate::db::Db;
use crate::types::CorsDomain;
use chrono::Utc;
use rusqlite::OptionalExtension;

impl Db {
    pub fn insert_domain(&self, d: &CorsDomain) -> rusqlite::Result<()> {
        self.with(|c| {
            c.execute(
                "INSERT INTO cors_domains (id,domain,description,is_active,created_at,last_used)
                 VALUES (?1,?2,?3,?4,?5,?6)",
                rusqlite::params![
                    d.id,
                    d.domain,
                    d.description,
                    d.is_active as i64,
                    d.created_at,
                    d.last_used
                ],
            )?;
            Ok(())
        })
    }

    pub fn list_domains(&self) -> rusqlite::Result<Vec<CorsDomain>> {
        self.with(|c| {
            let mut stmt = c.prepare(
                "SELECT id,domain,description,is_active,created_at,last_used
                 FROM cors_domains
                 ORDER BY domain",
            )?;
            let rows = stmt.query_map([], domain_from_row)?;
            rows.collect()
        })
    }

    pub fn find_domain_by_name(&self, name: &str) -> rusqlite::Result<Option<CorsDomain>> {
        self.with(|c| {
            c.query_row(
                "SELECT id,domain,description,is_active,created_at,last_used
                 FROM cors_domains
                 WHERE domain=?1",
                rusqlite::params![name],
                domain_from_row,
            )
            .optional()
        })
    }

    pub fn delete_domain(&self, id: &str) -> rusqlite::Result<usize> {
        self.with(|c| {
            c.execute(
                "DELETE FROM cors_domains WHERE id=?1",
                rusqlite::params![id],
            )
        })
    }

    pub fn set_domain_active(&self, id: &str, active: bool) -> rusqlite::Result<usize> {
        self.with(|c| {
            c.execute(
                "UPDATE cors_domains SET is_active=?2 WHERE id=?1",
                rusqlite::params![id, active as i64],
            )
        })
    }

    pub fn update_domain_description(
        &self,
        id: &str,
        desc: Option<String>,
    ) -> rusqlite::Result<usize> {
        self.with(|c| {
            c.execute(
                "UPDATE cors_domains SET description=?2 WHERE id=?1",
                rusqlite::params![id, desc],
            )
        })
    }

    pub fn touch_domain_last_used(&self, id: &str) -> rusqlite::Result<usize> {
        self.with(|c| {
            c.execute(
                "UPDATE cors_domains SET last_used=?2 WHERE id=?1",
                rusqlite::params![id, Utc::now()],
            )
        })
    }

    pub fn clear_domains(&self) -> rusqlite::Result<usize> {
        self.with(|c| c.execute("DELETE FROM cors_domains", []))
    }
}

fn domain_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<CorsDomain> {
    Ok(CorsDomain {
        id: row.get(0)?,
        domain: row.get(1)?,
        description: row.get(2)?,
        is_active: row.get::<_, i64>(3)? != 0,
        created_at: row.get(4)?,
        last_used: row.get(5)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn mk(id: &str, dom: &str) -> CorsDomain {
        CorsDomain {
            id: id.into(),
            domain: dom.into(),
            description: None,
            is_active: true,
            created_at: Utc::now(),
            last_used: None,
        }
    }

    #[test]
    fn insert_list_toggle_delete() {
        let db = Db::open_in_memory().unwrap();
        db.insert_domain(&mk("1", "a.com")).unwrap();
        db.insert_domain(&mk("2", "b.com")).unwrap();
        assert_eq!(db.list_domains().unwrap().len(), 2);
        db.set_domain_active("1", false).unwrap();
        assert!(!db.find_domain_by_name("a.com").unwrap().unwrap().is_active);
        db.delete_domain("2").unwrap();
        assert_eq!(db.list_domains().unwrap().len(), 1);
    }
}

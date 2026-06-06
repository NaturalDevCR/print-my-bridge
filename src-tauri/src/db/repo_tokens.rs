//! CRUD de tokens.

use crate::db::Db;
use crate::types::Token;
use rusqlite::types::Type;
#[cfg(test)]
use rusqlite::OptionalExtension;

fn parse_permissions(raw: String) -> rusqlite::Result<Vec<String>> {
    serde_json::from_str(&raw).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(3, Type::Text, Box::new(e))
    })
}

impl Db {
    pub fn insert_token(&self, t: &Token) -> rusqlite::Result<()> {
        let perms = serde_json::to_string(&t.permissions)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        self.with(|c| {
            c.execute(
                "INSERT INTO tokens (id,name,token_hash,permissions,created_at,expires_at,is_active,last_used_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
                rusqlite::params![
                    t.id,
                    t.name,
                    t.token_hash,
                    perms,
                    t.created_at,
                    t.expires_at,
                    t.is_active as i64,
                    Option::<chrono::DateTime<chrono::Utc>>::None,
                ],
            )?;
            Ok(())
        })
    }

    pub fn list_tokens(&self) -> rusqlite::Result<Vec<Token>> {
        self.with(|c| {
            let mut stmt = c.prepare(
                "SELECT id,name,token_hash,permissions,created_at,expires_at,is_active
                 FROM tokens
                 ORDER BY created_at DESC",
            )?;
            let rows = stmt.query_map([], token_from_row)?;
            rows.collect()
        })
    }

    #[cfg(test)]
    pub fn find_token_by_hash(&self, hash: &str) -> rusqlite::Result<Option<Token>> {
        self.with(|c| {
            c.query_row(
                "SELECT id,name,token_hash,permissions,created_at,expires_at,is_active
                 FROM tokens
                 WHERE token_hash=?1",
                rusqlite::params![hash],
                token_from_row,
            )
            .optional()
        })
    }

    pub fn delete_token(&self, id: &str) -> rusqlite::Result<usize> {
        self.with(|c| c.execute("DELETE FROM tokens WHERE id=?1", rusqlite::params![id]))
    }

    pub fn set_token_active(&self, id: &str, active: bool) -> rusqlite::Result<usize> {
        self.with(|c| {
            c.execute(
                "UPDATE tokens SET is_active=?2 WHERE id=?1",
                rusqlite::params![id, active as i64],
            )
        })
    }

    pub fn set_token_permissions(&self, id: &str, perms: &[String]) -> rusqlite::Result<usize> {
        let json = serde_json::to_string(perms)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        self.with(|c| {
            c.execute(
                "UPDATE tokens SET permissions=?2 WHERE id=?1",
                rusqlite::params![id, json],
            )
        })
    }

    pub fn update_token_hash(
        &self,
        id: &str,
        hash: &str,
        created_at: chrono::DateTime<chrono::Utc>,
    ) -> rusqlite::Result<usize> {
        self.with(|c| {
            c.execute(
                "UPDATE tokens SET token_hash=?2, created_at=?3 WHERE id=?1",
                rusqlite::params![id, hash, created_at],
            )
        })
    }

    pub fn cleanup_expired_tokens(
        &self,
        now: chrono::DateTime<chrono::Utc>,
    ) -> rusqlite::Result<usize> {
        self.with(|c| {
            c.execute(
                "DELETE FROM tokens WHERE expires_at IS NOT NULL AND expires_at < ?1",
                rusqlite::params![now],
            )
        })
    }
}

fn token_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Token> {
    let perms: String = row.get(3)?;
    Ok(Token {
        id: row.get(0)?,
        name: row.get(1)?,
        token: None,
        token_hash: row.get(2)?,
        permissions: parse_permissions(perms)?,
        created_at: row.get(4)?,
        expires_at: row.get(5)?,
        is_active: row.get::<_, i64>(6)? != 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn mk(id: &str, hash: &str) -> Token {
        Token {
            id: id.into(),
            name: "t".into(),
            token: None,
            token_hash: hash.into(),
            permissions: vec!["print".into()],
            created_at: Utc::now(),
            expires_at: None,
            is_active: true,
        }
    }

    #[test]
    fn insert_list_find_delete() {
        let db = Db::open_in_memory().unwrap();
        db.insert_token(&mk("1", "h1")).unwrap();
        db.insert_token(&mk("2", "h2")).unwrap();
        assert_eq!(db.list_tokens().unwrap().len(), 2);
        assert_eq!(db.find_token_by_hash("h2").unwrap().unwrap().id, "2");
        assert_eq!(db.delete_token("1").unwrap(), 1);
        assert_eq!(db.list_tokens().unwrap().len(), 1);
    }
}

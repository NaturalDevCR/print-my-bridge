//! Settings persistidos como una fila JSON.

use crate::db::Db;
use crate::types::AppSettings;
use rusqlite::types::Type;
use rusqlite::OptionalExtension;

impl Db {
    pub fn get_settings(&self) -> rusqlite::Result<AppSettings> {
        let json: Option<String> = self.with(|c| {
            c.query_row("SELECT value FROM settings WHERE key='app'", [], |r| r.get(0))
                .optional()
        })?;

        match json {
            Some(json) => serde_json::from_str(&json).map_err(|e| {
                rusqlite::Error::FromSqlConversionFailure(0, Type::Text, Box::new(e))
            }),
            None => {
                let defaults = AppSettings::default();
                self.save_settings(&defaults)?;
                Ok(defaults)
            }
        }
    }

    pub fn save_settings(&self, s: &AppSettings) -> rusqlite::Result<()> {
        let json = serde_json::to_string(s)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        self.with(|c| {
            c.execute(
                "INSERT INTO settings (key,value) VALUES ('app',?1)
                 ON CONFLICT(key) DO UPDATE SET value=excluded.value",
                rusqlite::params![json],
            )?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_then_roundtrip() {
        let db = Db::open_in_memory().unwrap();
        let mut s = db.get_settings().unwrap();
        assert_eq!(s.server_port, 9847);
        s.server_port = 9000;
        db.save_settings(&s).unwrap();
        assert_eq!(db.get_settings().unwrap().server_port, 9000);
    }
}

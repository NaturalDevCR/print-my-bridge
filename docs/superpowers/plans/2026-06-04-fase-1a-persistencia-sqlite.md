# Fase 1A — Persistencia (SQLite) — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Reemplazar el estado en memoria (`HashMap`) por una base de datos SQLite durable, de modo que tokens, dominios CORS, jobs, settings y un audit log sobrevivan reinicios.

**Architecture:** Una capa `db` con una conexión SQLite (`rusqlite` con feature `bundled`, sin dependencias de sistema) protegida por `Arc<Mutex<Connection>>`, un runner de migraciones versionadas, y repositorios por agregado. `AppState` deja de guardar datos de negocio en memoria volátil y delega en `Db`. Los repos son síncronos y se llaman desde los wrappers `async` existentes.

**Tech Stack:** Rust, `rusqlite` (bundled, chrono, serde_json), `parking_lot::Mutex`, `cargo test` con DB `:memory:`.

**Spec de referencia:** [../specs/2026-06-04-print-my-bridge-redesign-design.md](../specs/2026-06-04-print-my-bridge-redesign-design.md) §5.2 — resuelve **F2** (y habilita F5).

**Precondición:** Fase 0 mergeada. Trabajar en rama `fase-1a-persistencia`.

---

## Mapa de archivos

- `src-tauri/Cargo.toml` — añadir `rusqlite`.
- `src-tauri/src/db/mod.rs` — `Db`, apertura, migraciones, helper `:memory:`.
- `src-tauri/src/db/migrations.rs` — SQL versionado + runner.
- `src-tauri/src/db/repo_tokens.rs` — CRUD de tokens.
- `src-tauri/src/db/repo_cors.rs` — CRUD de dominios CORS.
- `src-tauri/src/db/repo_jobs.rs` — CRUD de jobs.
- `src-tauri/src/db/repo_settings.rs` — get/set de settings.
- `src-tauri/src/db/repo_audit.rs` — append/listar audit log.
- `src-tauri/src/state.rs` — `AppState` usa `Db` en vez de HashMaps de negocio.
- `src-tauri/src/{auth,cors,jobs}.rs` — usar repos en vez de HashMaps.
- `src-tauri/src/main.rs` — abrir DB en `setup`.
- `src-tauri/src/settings.rs` — eliminar (lógica migrada a `repo_settings`).

---

### Task 1: Añadir dependencia `rusqlite`

**Files:**
- Modify: `src-tauri/Cargo.toml`

- [ ] **Step 1: Añadir la dependencia**

En `[dependencies]` de `src-tauri/Cargo.toml`, añadir:

```toml
rusqlite = { version = "0.32", features = ["bundled", "chrono", "serde_json"] }
```

- [ ] **Step 2: Verificar que compila**

Run: `cd src-tauri && cargo build`
Expected: descarga y compila `rusqlite` con SQLite embebido (sin error de `libsqlite3`).

- [ ] **Step 3: Commit**

```bash
git add src-tauri/Cargo.toml src-tauri/Cargo.lock
git commit -m "build: add rusqlite (bundled) for persistence"
```

---

### Task 2: Módulo `db` con apertura y migraciones

**Files:**
- Create: `src-tauri/src/db/mod.rs`
- Create: `src-tauri/src/db/migrations.rs`
- Modify: `src-tauri/src/main.rs` (declarar `mod db;`)

- [ ] **Step 1: Escribir el test que falla**

Crear `src-tauri/src/db/mod.rs` con el esqueleto y el test:

```rust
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
    pub fn open_in_memory() -> rusqlite::Result<Self> {
        let conn = Connection::open_in_memory()?;
        Self::from_conn(conn)
    }

    fn from_conn(conn: Connection) -> rusqlite::Result<Self> {
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
        migrations::run(&conn)?;
        Ok(Self { conn: Arc::new(Mutex::new(conn)) })
    }

    pub(crate) fn with<T>(&self, f: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> rusqlite::Result<T> {
        let guard = self.conn.lock();
        f(&guard)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_apply_and_set_version() {
        let db = Db::open_in_memory().unwrap();
        let v: i64 = db
            .with(|c| c.query_row("SELECT MAX(version) FROM schema_version", [], |r| r.get(0)))
            .unwrap();
        assert!(v >= 1);
    }
}
```

- [ ] **Step 2: Crear el runner de migraciones**

Crear `src-tauri/src/db/migrations.rs`:

```rust
//! Migraciones versionadas. Para añadir una, agregar una entrada a MIGRATIONS.

use rusqlite::Connection;

const MIGRATIONS: &[(i64, &str)] = &[(1, include_str!("migrations/0001_init.sql"))];

pub fn run(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_version (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL);",
    )?;
    let current: i64 = conn
        .query_row("SELECT COALESCE(MAX(version), 0) FROM schema_version", [], |r| r.get(0))?;
    for (version, sql) in MIGRATIONS {
        if *version > current {
            conn.execute_batch(sql)?;
            conn.execute(
                "INSERT INTO schema_version (version, applied_at) VALUES (?1, datetime('now'))",
                rusqlite::params![version],
            )?;
        }
    }
    Ok(())
}
```

- [ ] **Step 3: Crear el SQL inicial**

Crear `src-tauri/src/db/migrations/0001_init.sql`:

```sql
CREATE TABLE tokens (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  token_hash TEXT NOT NULL UNIQUE,
  permissions TEXT NOT NULL,        -- JSON array
  created_at TEXT NOT NULL,
  expires_at TEXT,
  is_active INTEGER NOT NULL DEFAULT 1,
  last_used_at TEXT
);

CREATE TABLE cors_domains (
  id TEXT PRIMARY KEY,
  domain TEXT NOT NULL UNIQUE,
  description TEXT,
  is_active INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL,
  last_used TEXT
);

CREATE TABLE jobs (
  id TEXT PRIMARY KEY,
  token_id TEXT NOT NULL,
  printer_id TEXT NOT NULL,
  document_type TEXT NOT NULL,
  status TEXT NOT NULL,
  options TEXT,                     -- JSON
  progress REAL NOT NULL DEFAULT 0,
  pages_printed INTEGER NOT NULL DEFAULT 0,
  total_pages INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  started_at TEXT,
  completed_at TEXT,
  error_message TEXT,
  document_ref TEXT                 -- ruta al blob para retry
);
CREATE INDEX idx_jobs_created_at ON jobs (created_at);
CREATE INDEX idx_jobs_status ON jobs (status);

CREATE TABLE settings (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);

CREATE TABLE audit_log (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  ts TEXT NOT NULL,
  actor TEXT NOT NULL,
  action TEXT NOT NULL,
  detail TEXT
);
```

- [ ] **Step 4: Declarar el módulo**

En `src-tauri/src/main.rs`, añadir junto a los otros `mod`:

```rust
mod db;
```

- [ ] **Step 5: Ejecutar el test**

Run: `cd src-tauri && cargo test migrations_apply_and_set_version`
Expected: PASA.

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/db src-tauri/src/main.rs
git commit -m "feat(db): SQLite connection + versioned migrations (F2)"
```

---

### Task 3: Repositorio de tokens

**Files:**
- Create: `src-tauri/src/db/repo_tokens.rs`

- [ ] **Step 1: Escribir el test que falla**

Crear `src-tauri/src/db/repo_tokens.rs`:

```rust
//! CRUD de tokens.

use crate::db::Db;
use crate::types::Token;

impl Db {
    pub fn insert_token(&self, t: &Token) -> rusqlite::Result<()> {
        let perms = serde_json::to_string(&t.permissions).unwrap();
        self.with(|c| {
            c.execute(
                "INSERT INTO tokens (id,name,token_hash,permissions,created_at,expires_at,is_active,last_used_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
                rusqlite::params![
                    t.id, t.name, t.token_hash, perms, t.created_at, t.expires_at, t.is_active as i64, Option::<String>::None
                ],
            )?;
            Ok(())
        })
    }

    pub fn list_tokens(&self) -> rusqlite::Result<Vec<Token>> {
        self.with(|c| {
            let mut stmt = c.prepare(
                "SELECT id,name,token_hash,permissions,created_at,expires_at,is_active FROM tokens ORDER BY created_at DESC",
            )?;
            let rows = stmt.query_map([], |r| {
                let perms: String = r.get(3)?;
                Ok(Token {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    token: None,
                    token_hash: r.get(2)?,
                    permissions: serde_json::from_str(&perms).unwrap_or_default(),
                    created_at: r.get(4)?,
                    expires_at: r.get(5)?,
                    is_active: r.get::<_, i64>(6)? != 0,
                })
            })?;
            rows.collect()
        })
    }

    pub fn find_token_by_hash(&self, hash: &str) -> rusqlite::Result<Option<Token>> {
        let all = self.list_tokens()?;
        Ok(all.into_iter().find(|t| t.token_hash == hash))
    }

    pub fn delete_token(&self, id: &str) -> rusqlite::Result<usize> {
        self.with(|c| c.execute("DELETE FROM tokens WHERE id=?1", rusqlite::params![id]))
    }

    pub fn set_token_active(&self, id: &str, active: bool) -> rusqlite::Result<usize> {
        self.with(|c| c.execute("UPDATE tokens SET is_active=?2 WHERE id=?1", rusqlite::params![id, active as i64]))
    }

    pub fn set_token_permissions(&self, id: &str, perms: &[String]) -> rusqlite::Result<usize> {
        let json = serde_json::to_string(perms).unwrap();
        self.with(|c| c.execute("UPDATE tokens SET permissions=?2 WHERE id=?1", rusqlite::params![id, json]))
    }

    pub fn update_token_hash(&self, id: &str, hash: &str, created_at: chrono::DateTime<chrono::Utc>) -> rusqlite::Result<usize> {
        self.with(|c| c.execute("UPDATE tokens SET token_hash=?2, created_at=?3 WHERE id=?1", rusqlite::params![id, hash, created_at]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn mk(id: &str, hash: &str) -> Token {
        Token { id: id.into(), name: "t".into(), token: None, token_hash: hash.into(),
            permissions: vec!["print".into()], created_at: Utc::now(), expires_at: None, is_active: true }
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
```

- [ ] **Step 2: Ejecutar el test (falla y luego pasa)**

Run: `cd src-tauri && cargo test insert_list_find_delete`
Expected: PASA (si falla compilación por `mod repo_tokens` ya declarado en Task 2, confirmar el `pub mod repo_tokens;` en `db/mod.rs`).

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/db/repo_tokens.rs
git commit -m "feat(db): tokens repository (F2)"
```

---

### Task 4: Repositorio de dominios CORS

**Files:**
- Create: `src-tauri/src/db/repo_cors.rs`

- [ ] **Step 1: Escribir repo + test**

Crear `src-tauri/src/db/repo_cors.rs` siguiendo el patrón de Task 3, con métodos:
`insert_domain(&CorsDomain)`, `list_domains() -> Vec<CorsDomain>`, `find_domain_by_name(&str) -> Option<CorsDomain>`, `delete_domain(id)`, `set_domain_active(id, bool)`, `update_domain_description(id, Option<String>)`, `touch_domain_last_used(id)` (UPDATE `last_used=datetime('now')`), `clear_domains()`.

Incluir test `insert_list_toggle_delete` análogo al de tokens que verifique insertar 2 dominios, listarlos, desactivar uno y borrar otro.

```rust
//! CRUD de dominios CORS.
use crate::db::Db;
use crate::types::CorsDomain;

impl Db {
    pub fn insert_domain(&self, d: &CorsDomain) -> rusqlite::Result<()> {
        self.with(|c| {
            c.execute(
                "INSERT INTO cors_domains (id,domain,description,is_active,created_at,last_used)
                 VALUES (?1,?2,?3,?4,?5,?6)",
                rusqlite::params![d.id, d.domain, d.description, d.is_active as i64, d.created_at, d.last_used],
            )?;
            Ok(())
        })
    }

    pub fn list_domains(&self) -> rusqlite::Result<Vec<CorsDomain>> {
        self.with(|c| {
            let mut stmt = c.prepare(
                "SELECT id,domain,description,is_active,created_at,last_used FROM cors_domains ORDER BY domain",
            )?;
            let rows = stmt.query_map([], |r| Ok(CorsDomain {
                id: r.get(0)?, domain: r.get(1)?, description: r.get(2)?,
                is_active: r.get::<_, i64>(3)? != 0, created_at: r.get(4)?, last_used: r.get(5)?,
            }))?;
            rows.collect()
        })
    }

    pub fn find_domain_by_name(&self, name: &str) -> rusqlite::Result<Option<CorsDomain>> {
        Ok(self.list_domains()?.into_iter().find(|d| d.domain == name))
    }
    pub fn delete_domain(&self, id: &str) -> rusqlite::Result<usize> {
        self.with(|c| c.execute("DELETE FROM cors_domains WHERE id=?1", rusqlite::params![id]))
    }
    pub fn set_domain_active(&self, id: &str, active: bool) -> rusqlite::Result<usize> {
        self.with(|c| c.execute("UPDATE cors_domains SET is_active=?2 WHERE id=?1", rusqlite::params![id, active as i64]))
    }
    pub fn update_domain_description(&self, id: &str, desc: Option<String>) -> rusqlite::Result<usize> {
        self.with(|c| c.execute("UPDATE cors_domains SET description=?2 WHERE id=?1", rusqlite::params![id, desc]))
    }
    pub fn touch_domain_last_used(&self, id: &str) -> rusqlite::Result<usize> {
        self.with(|c| c.execute("UPDATE cors_domains SET last_used=datetime('now') WHERE id=?1", rusqlite::params![id]))
    }
    pub fn clear_domains(&self) -> rusqlite::Result<usize> {
        self.with(|c| c.execute("DELETE FROM cors_domains", []))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    fn mk(id: &str, dom: &str) -> CorsDomain {
        CorsDomain { id: id.into(), domain: dom.into(), description: None, is_active: true, created_at: Utc::now(), last_used: None }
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
```

- [ ] **Step 2: Ejecutar el test**

Run: `cd src-tauri && cargo test -p print-my-bridge insert_list_toggle_delete`
Expected: PASA.

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/db/repo_cors.rs
git commit -m "feat(db): cors domains repository (F2, fixes last_used H4/H5)"
```

---

### Task 5: Repositorios de jobs, settings y audit

**Files:**
- Create: `src-tauri/src/db/repo_jobs.rs`
- Create: `src-tauri/src/db/repo_settings.rs`
- Create: `src-tauri/src/db/repo_audit.rs`

- [ ] **Step 1: `repo_jobs.rs`**

Implementar con métodos `insert_job(&PrintJob, document_ref: Option<&str>)`, `list_jobs()`, `get_job(id)`, `update_job<F: FnOnce(&mut PrintJob)>` (leer, mutar, persistir) o métodos finos `set_job_status(id, status, started_at, completed_at, error)`, `set_job_progress(id, progress, pages_printed)`, `delete_job(id)`, `get_document_ref(id)`, `cleanup_jobs_older_than(cutoff)`. Serializar `options` con `serde_json`. Test `insert_get_update_status` que inserte un job `Queued`, lo lea, lo pase a `Completed` y verifique persistencia.

- [ ] **Step 2: `repo_settings.rs`**

Modelo clave-valor con una sola fila JSON: `get_settings() -> AppSettings` (si no existe, `AppSettings::default()` y la persiste) y `save_settings(&AppSettings)`. Guardar como `('app', json)`. Test `defaults_then_roundtrip`.

```rust
//! Settings persistidos como una fila JSON.
use crate::db::Db;
use crate::types::AppSettings;

impl Db {
    pub fn get_settings(&self) -> rusqlite::Result<AppSettings> {
        let json: Option<String> = self.with(|c| {
            c.query_row("SELECT value FROM settings WHERE key='app'", [], |r| r.get(0))
                .ok().map_or(Ok(None), |v: String| Ok(Some(v)))
        })?;
        Ok(json.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
    }
    pub fn save_settings(&self, s: &AppSettings) -> rusqlite::Result<()> {
        let json = serde_json::to_string(s).unwrap();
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
```

- [ ] **Step 3: `repo_audit.rs`**

`append_audit(actor, action, detail: Option<&str>)` (INSERT con `ts=datetime('now')`) y `list_audit(limit)`. Test `append_then_list`.

- [ ] **Step 4: Ejecutar todos los tests de repos**

Run: `cd src-tauri && cargo test`
Expected: pasan los tests de jobs/settings/audit.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/db/repo_jobs.rs src-tauri/src/db/repo_settings.rs src-tauri/src/db/repo_audit.rs
git commit -m "feat(db): jobs, settings, audit repositories (F2)"
```

---

### Task 6: `AppState` usa `Db` (cableado)

**Files:**
- Modify: `src-tauri/src/state.rs`
- Modify: `src-tauri/src/main.rs`

- [ ] **Step 1: Cambiar `AppState`**

En `state.rs`, reemplazar los campos `tokens`, `jobs`, `cors_domains` (HashMaps) por:

```rust
    pub db: crate::db::Db,
```

Conservar `printers` en memoria (cache de estado del sistema), `server_handle`, `server_start_time`, `active_connections`, `default_printer_id`. Cambiar `AppState::new()` por `AppState::new(db: Db)` que reciba la DB ya abierta. Mover la siembra de dominios CORS por defecto a "si `db.list_domains()` está vacío, insertar localhost/127.0.0.1/*.localhost". **No** sembrar el token admin hardcodeado (eso se resuelve en Plan 1C con first-run).

- [ ] **Step 2: Abrir la DB en `main.rs`**

En el `setup` de `main.rs`, antes de `app.manage(...)`:

```rust
let data_dir = dirs::data_dir()
    .expect("no data dir")
    .join("print-my-bridge");
std::fs::create_dir_all(&data_dir).expect("create data dir");
let db = db::Db::open(&data_dir.join("printbridge.db")).expect("open db");
let app_state = AppState::new(db);
```

- [ ] **Step 3: Compilar (esperar errores en auth/cors/jobs)**

Run: `cd src-tauri && cargo build`
Expected: FALLA en `auth.rs`, `cors.rs`, `jobs.rs`, `commands.rs` por referencias a los HashMaps eliminados. Se arreglan en Task 7.

- [ ] **Step 4: Commit (WIP permitido aquí porque la build se cierra en Task 7)**

No commitear roto. Continuar a Task 7 y commitear junto.

---

### Task 7: Migrar `auth.rs`, `cors.rs`, `jobs.rs` a repos

**Files:**
- Modify: `src-tauri/src/auth.rs`
- Modify: `src-tauri/src/cors.rs`
- Modify: `src-tauri/src/jobs.rs`
- Modify: `src-tauri/src/state.rs` (métodos `validate_token`, `get_default_printer` ya no leen HashMap de tokens; `validate_token` usa `db.find_token_by_hash`)

- [ ] **Step 1: Reescribir las funciones para usar `state.db`**

Sustituir cada `state.tokens.read()/write()` por las llamadas equivalentes de `repo_tokens` (`state.db.list_tokens()`, `insert_token`, `delete_token`, etc.); igual para `cors` y `jobs`. Mapear errores `rusqlite::Error` a `AppError` (añadir `#[from] rusqlite::Error` en `types.rs::AppError`). `state.validate_token` pasa a:

```rust
pub fn validate_token(&self, token: &str) -> Option<Vec<String>> {
    let hash = Self::hash_token(token);
    let t = self.db.find_token_by_hash(&hash).ok().flatten()?;
    if !t.is_active { return None; }
    if let Some(exp) = t.expires_at { if Utc::now() > exp { return None; } }
    Some(t.permissions)
}
```

- [ ] **Step 2: Añadir conversión de error**

En `types.rs`, dentro de `enum AppError`, añadir:

```rust
    #[error("Database error: {0}")]
    Db(#[from] rusqlite::Error),
```

- [ ] **Step 3: Eliminar `settings.rs`**

Borrar `src-tauri/src/settings.rs` y su `mod settings;` en `main.rs` (su funcionalidad vive en `repo_settings` + `commands.rs`). Ajustar `state.get_settings`/`update_settings` para delegar en `db.get_settings`/`save_settings`.

- [ ] **Step 4: Compilar**

Run: `cd src-tauri && cargo build`
Expected: compila sin errores.

- [ ] **Step 5: Tests**

Run: `cd src-tauri && cargo test`
Expected: pasan.

- [ ] **Step 6: Commit**

```bash
git add -A
git commit -m "refactor: back tokens/cors/jobs/settings with SQLite repos (F2)"
```

---

### Task 8: Verificación de durabilidad y export/import

**Files:**
- Modify: `src-tauri/src/commands.rs` (`export_config`/`import_config` ya usan repos vía auth/cors)

- [ ] **Step 1: Prueba manual de durabilidad**

Run: `npm run tauri dev`. Crear un dominio CORS, cerrar la app, reabrir.
Expected: el dominio sigue ahí (antes desaparecía).

- [ ] **Step 2: Verificar export/import**

En Settings, exportar config; reset; importar. Confirmar que settings y dominios se restauran.

- [ ] **Step 3: Commit (si hubo ajustes)**

```bash
git add -A
git commit -m "test: verify SQLite durability across restarts (F2)"
```

---

## Self-review (cobertura)

| Requisito spec §5.2 | Tarea |
|---|---|
| SQLite bundled | 1 |
| Migraciones versionadas | 2 |
| Repos tokens/cors/jobs/settings/audit | 3,4,5 |
| AppState sin datos volátiles | 6,7 |
| `last_used` CORS persistente (H4/H5) | 4,7 |
| Settings persistente (F2) | 5,7 |
| `document_ref` para retry (habilita F5) | 5 (columna), usado en 1B |
| Sin token admin hardcodeado sembrado | 6 (la creación segura va en 1C) |

> Nota: el manejo de `expires_at`/`created_at` como `DateTime<Utc>` usa la feature `chrono` de rusqlite (TEXT ISO-8601). Verificar en implementación que el formato round-trip es consistente; si surge un desajuste, normalizar a `.to_rfc3339()` en bind y `DateTime::parse_from_rfc3339` en lectura.

# Fase 1C — Seguridad y reactividad — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Eliminar el backdoor y endurecer el servidor (sin credenciales por defecto, CORS estricto, límites de recursos, CSP), volver la UI reactiva por eventos y honesta ante errores.

**Architecture:** First-run que genera el token admin una sola vez (hash en DB). CORS con parseo y match exacto de origen en una única implementación. Middlewares Axum para límite de body y rate-limit. CSP estricta + fuentes locales. Backend emite eventos Tauri; el frontend deja de hacer polling y deja de fingir éxito.

**Tech Stack:** Rust/Axum (`tower-http`, `tower_governor`), Tauri events, Vue/Pinia, Vitest.

**Spec de referencia:** [../specs/2026-06-04-print-my-bridge-redesign-design.md](../specs/2026-06-04-print-my-bridge-redesign-design.md) §5.4–5.7 — resuelve **S1, S2, S3, S4, S5, F6, F7, H4, H5, H6, H7, B2**.

**Precondición:** Fases 1A y 1B mergeadas. Rama `fase-1c-seguridad`.

---

## Mapa de archivos

- `src-tauri/src/state.rs` — quitar siembra del token hardcodeado; `is_first_run()`.
- `src-tauri/src/auth.rs` — `create_admin_token_if_first_run()`, compare constante.
- `src-tauri/src/cors.rs` — `origin_allowed()` único y estricto (lógica pura testeable).
- `src-tauri/src/security.rs` — middlewares (body limit, rate limit, headers).
- `src-tauri/src/api.rs` — montar capas de seguridad; CORS estricto; quitar duplicado.
- `src-tauri/src/events.rs` — emisión de eventos.
- `src-tauri/src/{jobs,printers,commands}.rs` — emitir eventos en cambios.
- `src-tauri/tauri.conf.json` — CSP estricta.
- `src/style.css` — fuentes locales (quitar @import remoto).
- `src/assets/fonts/` — Inter empaquetada.
- `src/stores/*.ts` — quitar fallbacks que fingen éxito; suscribir eventos.
- `src/stores/cors.ts` — `updateDomain` correcto.
- `src/types/index.ts` — alinear con Rust.
- `vitest.config.ts`, `package.json` — arnés de tests frontend.

---

### Task 1: Arnés de tests frontend (Vitest)

**Files:**
- Modify: `package.json`
- Create: `vitest.config.ts`
- Create: `src/stores/__tests__/smoke.test.ts`

- [ ] **Step 1: Instalar dependencias**

Run: `npm i -D vitest @vue/test-utils jsdom @pinia/testing`
Expected: instala sin error.

- [ ] **Step 2: Config + script**

Crear `vitest.config.ts`:

```ts
import { defineConfig } from "vitest/config";
import vue from "@vitejs/plugin-vue";

export default defineConfig({
  plugins: [vue()],
  test: { environment: "jsdom", globals: true },
});
```

En `package.json` `"scripts"`, añadir: `"test": "vitest run"`.

- [ ] **Step 3: Test smoke**

Crear `src/stores/__tests__/smoke.test.ts`:

```ts
import { describe, it, expect } from "vitest";
describe("vitest harness", () => {
  it("runs", () => { expect(1 + 1).toBe(2); });
});
```

- [ ] **Step 4: Ejecutar**

Run: `npm test`
Expected: 1 test pasa.

- [ ] **Step 5: Commit**

```bash
git add package.json package-lock.json vitest.config.ts src/stores/__tests__/smoke.test.ts
git commit -m "test: add Vitest harness for frontend (B5)"
```

---

### Task 2: Eliminar el token admin hardcodeado + first-run (S1)

**Files:**
- Modify: `src-tauri/src/state.rs`
- Modify: `src-tauri/src/auth.rs`
- Modify: `src-tauri/src/main.rs`
- Modify: `src-tauri/src/commands.rs` (comando `complete_first_run`)

- [ ] **Step 1: Quitar la siembra del token**

En `state.rs::AppState::new`, eliminar TODO el bloque que crea el `admin_token` con `pk_admin_default_token_12345`. Añadir:

```rust
pub fn is_first_run(&self) -> bool {
    self.db.list_tokens().map(|t| t.is_empty()).unwrap_or(true)
}
```

- [ ] **Step 2: Test del flujo de creación inicial (lógica pura)**

En `auth.rs`, añadir y testear la creación del token admin inicial sobre una DB `:memory:`:

```rust
/// Crea el token admin inicial (valor en claro devuelto una sola vez).
pub fn create_initial_admin(db: &crate::db::Db) -> AppResult<(String, Token)> {
    let value = AppState::generate_token();
    let token = Token {
        id: Uuid::new_v4().to_string(),
        name: "Admin".into(),
        token: Some(value.clone()),
        token_hash: AppState::hash_token(&value),
        permissions: vec!["admin".into(), "print".into(), "query".into()],
        created_at: Utc::now(),
        expires_at: None,
        is_active: true,
    };
    db.insert_token(&token)?;
    Ok((value, token))
}
```

Test:

```rust
#[test]
fn first_run_creates_one_admin_token() {
    let db = crate::db::Db::open_in_memory().unwrap();
    assert!(db.list_tokens().unwrap().is_empty());
    let (value, _t) = create_initial_admin(&db).unwrap();
    assert!(value.starts_with("pk_live_"));
    let stored = db.list_tokens().unwrap();
    assert_eq!(stored.len(), 1);
    assert!(stored[0].token.is_none()); // nunca se persiste el valor en claro
}
```

- [ ] **Step 3: Comando para el frontend**

En `commands.rs`, añadir `#[tauri::command] async fn complete_first_run(state) -> Result<Token,String>` que llame `create_initial_admin` y devuelva el token (con `token` en claro para mostrarlo una vez). Registrar en `invoke_handler`. Añadir `get_first_run_status` que devuelva `state.is_first_run()`.

- [ ] **Step 4: Tests + build**

Run: `cd src-tauri && cargo test first_run_creates_one_admin_token && cargo build`
Expected: pasa / compila.

- [ ] **Step 5: Commit**

```bash
git add -A
git commit -m "security: remove hardcoded admin token; first-run token generation (S1)"
```

---

### Task 3: CORS estricto y único (S2, H4, H5, H7-cors)

**Files:**
- Modify: `src-tauri/src/cors.rs`
- Modify: `src-tauri/src/state.rs` (quitar `is_origin_allowed`/`matches_domain_pattern` duplicados)
- Modify: `src-tauri/src/api.rs` (predicado CORS usa la versión única)

- [ ] **Step 1: Escribir tests de match de origen (incluye el bypass)**

En `cors.rs`, añadir función pura y tests:

```rust
/// ¿El `origin` (p.ej. "https://app.example.com") está permitido por `pattern`?
/// Hace match exacto de host; `*.dominio` cubre subdominios; loopback solo exacto.
pub fn origin_matches(origin: &str, pattern: &str) -> bool {
    let host = match url::Url::parse(origin) {
        Ok(u) => match u.host_str() { Some(h) => h.to_lowercase(), None => return false },
        Err(_) => return false, // un Origin válido siempre es una URL absoluta
    };
    let pat = pattern.trim().to_lowercase();
    if pat == "*" { return true; }
    if let Some(base) = pat.strip_prefix("*.") {
        return host == base || host.ends_with(&format!(".{base}"));
    }
    host == pat
}

#[cfg(test)]
mod origin_tests {
    use super::origin_matches;
    #[test] fn exact_host() { assert!(origin_matches("https://app.example.com", "app.example.com")); }
    #[test] fn wildcard_sub() {
        assert!(origin_matches("https://a.example.com", "*.example.com"));
        assert!(origin_matches("https://example.com", "*.example.com"));
    }
    #[test] fn localhost_exact_only() {
        assert!(origin_matches("http://localhost:3000", "localhost"));
        // el bypass clásico queda BLOQUEADO:
        assert!(!origin_matches("https://localhost.evil.com", "localhost"));
        assert!(!origin_matches("https://notexample.com", "example.com"));
    }
    #[test] fn rejects_garbage() { assert!(!origin_matches("not a url", "example.com")); }
}
```

- [ ] **Step 2: Una sola función de autorización que toca `last_used`**

Reemplazar la lógica viva por una única `pub fn is_origin_allowed(origin: &str, state: &AppState) -> bool` en `cors.rs` que: itera dominios activos de `state.db.list_domains()`, usa `origin_matches`, y al hacer match llama `state.db.touch_domain_last_used(id)` (resuelve H4/H5). Eliminar `state::is_origin_allowed` y `state::matches_domain_pattern` (duplicados, H8) y el `cors::matches_domain_pattern` antiguo.

- [ ] **Step 3: Usarla en el layer CORS de Axum**

En `api.rs`, el predicado de `AllowOrigin::predicate` llama `cors::is_origin_allowed(origin_str, &state)` sin el atajo `contains("localhost")`. Acotar `allow_headers` a `[AUTHORIZATION, CONTENT_TYPE]` en vez de `Any`.

- [ ] **Step 4: Tests + build**

Run: `cd src-tauri && cargo test origin && cargo build`
Expected: pasa (incluye `localhost.evil.com` bloqueado).

- [ ] **Step 5: Commit**

```bash
git add -A
git commit -m "security: strict single-source CORS origin matching (S2,H4,H5,H8)"
```

---

### Task 4: Límite de body, rate-limit y headers (S3, S4)

**Files:**
- Modify: `src-tauri/Cargo.toml` (`tower_governor`)
- Create: `src-tauri/src/security.rs`
- Modify: `src-tauri/src/api.rs`

- [ ] **Step 1: Dependencia**

En `Cargo.toml`: `tower_governor = "0.4"` (verificar versión compatible con tower-http/axum en docs.rs).

- [ ] **Step 2: Capa de seguridad**

Crear `security.rs` con: `DefaultBodyLimit::max(25 * 1024 * 1024)` (configurable desde settings), un `GovernorLayer` con cuota por IP (p.ej. burst 30, refill 1/seg), y headers de seguridad (`X-Content-Type-Options: nosniff`). Exponer `pub fn layers() -> ...` o aplicarlas en `api.rs`.

- [ ] **Step 3: Quitar `usize::MAX` y montar capas**

En `api.rs::create_print_job_handler`, reemplazar `to_bytes(body, usize::MAX)` por un límite (p.ej. `to_bytes(body, 25*1024*1024)`), o confiar en `DefaultBodyLimit` del router y usar el extractor `Json`/`Bytes`. Montar `DefaultBodyLimit`, governor y headers en el `ServiceBuilder`.

- [ ] **Step 4: Build**

Run: `cd src-tauri && cargo build`
Expected: compila.

- [ ] **Step 5: Verificación manual**

Enviar un body > 25MB a `/api/print` → `413 Payload Too Large`. Ráfaga de requests → `429 Too Many Requests`.

- [ ] **Step 6: Commit**

```bash
git add -A
git commit -m "security: body size limit + per-IP rate limiting + headers (S3,S4)"
```

---

### Task 5: CSP estricta y fuentes locales (S5, B2)

**Files:**
- Modify: `src-tauri/tauri.conf.json`
- Modify: `src/style.css`
- Create: `src/assets/fonts/` (woff2 de Inter)

- [ ] **Step 1: Empaquetar Inter**

Descargar los `.woff2` de Inter a `src/assets/fonts/` y declarar `@font-face` en `style.css` (reemplazando el `@import url('https://fonts.googleapis.com...')`).

```css
@font-face {
  font-family: "Inter";
  font-style: normal;
  font-weight: 100 900;
  font-display: swap;
  src: url("./assets/fonts/Inter-Variable.woff2") format("woff2");
}
```

- [ ] **Step 2: CSP estricta**

En `tauri.conf.json` `app.security`, reemplazar `"csp": null` por:

```json
"csp": "default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; font-src 'self'; connect-src 'self' ipc: http://ipc.localhost"
```

(Ajustar `connect-src` a lo que Tauri 2 requiere para IPC; verificar en la doc de Tauri.)

- [ ] **Step 3: Verificación**

Run: `npm run tauri dev`
Expected: la app carga con la fuente local; sin peticiones de red a Google Fonts; sin violaciones de CSP en consola.

- [ ] **Step 4: Commit**

```bash
git add -A
git commit -m "security: strict CSP + bundle fonts locally (S5,B2)"
```

---

### Task 6: Eventos en lugar de polling (H6)

**Files:**
- Create: `src-tauri/src/events.rs`
- Modify: `src-tauri/src/{jobs,printers,api}.rs` (emitir)
- Modify: `src/stores/{system,jobs,printers}.ts` (suscribir; quitar `setInterval`)

- [ ] **Step 1: Emisión en backend**

`events.rs` con helpers que usan `AppHandle::emit`: `emit_job_updated(&app, &PrintJob)`, `emit_printer_changed(&app)`, `emit_server_status(&app, &SystemStatus)`. Para acceder al `AppHandle` desde tareas async, guardarlo en `AppState` (campo `app_handle: OnceCell<AppHandle>` seteado en `setup`). Emitir en: creación/transición de job, refresh de printers, start/stop server.

- [ ] **Step 2: Suscripción en frontend**

En los stores, reemplazar `setInterval(...)` por `listen('job://updated', ...)`, `listen('printer://changed', ...)`, `listen('server://status', ...)` (de `@tauri-apps/api/event`), actualizando el estado. Guardar las funciones `unlisten` y limpiarlas en un `dispose()` invocado en `onUnmounted` del layout raíz. Eliminar `startStatusMonitoring`/`startPrinterMonitoring` con intervalos.

- [ ] **Step 3: Build + verificación**

Run: `npm run tauri dev`
Expected: el estado del servidor y los jobs se actualizan al instante (sin esperar 5s) y no hay timers duplicados tras navegar.

- [ ] **Step 4: Commit**

```bash
git add -A
git commit -m "perf: event-driven updates, remove polling intervals (H6)"
```

---

### Task 7: Stores honestos + `updateDomain` + tipos alineados (F6, F7, H7)

**Files:**
- Modify: `src/stores/{tokens,jobs,cors,system,printers}.ts`
- Modify: `src/types/index.ts`
- Create: `src/stores/__tests__/{tokens,cors}.test.ts`

- [ ] **Step 1: Test que fija el comportamiento honesto**

Crear `src/stores/__tests__/tokens.test.ts` que, con `invoke` mockeado para **rechazar**, verifique que `createToken` **propaga el error** y **no** añade un token `pk_dev_*`:

```ts
import { setActivePinia, createPinia } from "pinia";
import { describe, it, expect, vi, beforeEach } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(() => Promise.reject(new Error("backend down"))),
}));

import { useTokenStore } from "../tokens";

describe("token store honesty", () => {
  beforeEach(() => setActivePinia(createPinia()));
  it("propagates create errors and does not fabricate tokens", async () => {
    const store = useTokenStore();
    await expect(store.createToken("X", ["print"])).rejects.toThrow();
    expect(store.tokens.find(t => t.token?.startsWith("pk_dev_"))).toBeUndefined();
  });
});
```

- [ ] **Step 2: Quitar los fallbacks que fingen éxito**

En `tokens.ts` y `jobs.ts`, eliminar las ramas `catch` que mutan estado local / fabrican tokens `pk_dev_*` / aplican cambios al fallar. El patrón pasa a: en error → `error.value = msg; throw err;`. Quitar también las ramas "Development mode" del camino de producción (mover datos de prueba detrás de un flag explícito si se desea, fuera del flujo normal).

- [ ] **Step 3: Arreglar `updateDomain` (F7)**

En `cors.ts::updateDomain`, dejar de pasar el dominio como `description`. Como el backend actual solo edita descripción, exponer dos acciones claras: `updateDomainDescription(id, description)` → `invoke("update_cors_domain",{domainId:id,description})`. La edición del nombre del dominio se modela como remove+add (o se añade un comando backend `rename_domain`); documentar la elegida. Test en `cors.test.ts` que verifique que `updateDomainDescription` llama al comando con `description` (no con el dominio).

- [ ] **Step 4: Alinear tipos (H7)**

En `types/index.ts`: `PrintJob.documentType` → `'pdf' | 'html' | 'image' | 'text' | 'raw'`; añadir `pagesPrinted`, `totalPages`, `startedAt?`; `CorsDomain` → añadir `description?`, `lastUsed?`; `Token` ya alineado. Verificar contra `types.rs`.

- [ ] **Step 5: Tests + build**

Run: `npm test && npm run build`
Expected: tests pasan; build limpio.

- [ ] **Step 6: Commit**

```bash
git add -A
git commit -m "fix: honest stores (no fake success), correct updateDomain, aligned types (F6,F7,H7)"
```

---

### Task 8: Compare en tiempo constante (S6)

**Files:**
- Modify: `src-tauri/src/state.rs` o `auth.rs`

- [ ] **Step 1: Comparación constante de hash**

Al validar token, en vez de `==` sobre el hash, usar comparación en tiempo constante (p.ej. `subtle::ConstantTimeEq` o comparar bytes con un acumulador). Como `find_token_by_hash` usa igualdad de String, cambiar a iterar y comparar con función constante. Añadir dep `subtle = "2"` si se usa.

- [ ] **Step 2: Build + test auth**

Run: `cd src-tauri && cargo test && cargo build`
Expected: pasan.

- [ ] **Step 3: Commit**

```bash
git add -A
git commit -m "security: constant-time token hash comparison (S6)"
```

---

## Self-review (cobertura)

| Requisito spec §5.4–5.7 | Tarea |
|---|---|
| Sin token hardcodeado + first-run (S1) | 2 |
| CORS estricto único + last_used (S2,H4,H5,H8) | 3 |
| Body limit (S3) | 4 |
| Rate limit (S4) | 4 |
| CSP + fuentes locales (S5,B2) | 5 |
| Eventos en vez de polling (H6) | 6 |
| Stores honestos (F6) | 7 |
| updateDomain correcto (F7) | 7 |
| Tipos alineados (H7) | 7 |
| Compare constante (S6) | 8 |
| Arnés de tests frontend (B5) | 1 |

Al terminar 1A+1B+1C, **la Fase 1 está completa**: el producto imprime de verdad, persiste, no tiene backdoor, valida CORS correctamente, limita recursos y la UI es reactiva y honesta.

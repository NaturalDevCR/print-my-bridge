# Fase 0 — Saneamiento — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Dejar el proyecto en una base limpia, commiteada y sin bugs triviales ni ruido de debug, sin cambios de arquitectura.

**Architecture:** Cambios de bajo riesgo: limpieza de git, eliminación de dependencias y logs muertos, correcciones puntuales de bugs (con tests `cargo` donde aplica), branding mínimo y arreglo de modales para Tailwind v4. Cada tarea es autocontenida y termina en commit.

**Tech Stack:** Tauri 2 / Rust (`cargo test`), Vue 3 + Vite + Tailwind v4, npm.

**Spec de referencia:** [docs/superpowers/specs/2026-06-04-print-my-bridge-redesign-design.md](../specs/2026-06-04-print-my-bridge-redesign-design.md) — Fase 0 (§10) y hallazgos B3, B6, U10, U6, U9, F3, F8, U3.

**Nota sobre TDD:** Los bugfixes de Rust (F3, F8) se hacen con `cargo test` (sin infra nueva). El arnés de tests del frontend (Vitest) se instala al inicio de la Fase 1; en Fase 0 los cambios de frontend son de bajo riesgo (limpieza, branding, una entrada de mapa, clases CSS) y se verifican con `npm run build` + revisión visual.

---

## Mapa de archivos

- `package.json` — quitar deps muertas (`axios`, `atemporal`); fuente única de versión.
- `vite.config.ts` — inyectar `__APP_VERSION__` desde `package.json`.
- `src/vite-env.d.ts` — declarar `__APP_VERSION__`.
- `index.html` — `<title>`.
- `src-tauri/tauri.conf.json` — `productName`, título de ventana.
- `src/App.vue`, `src/utils/tauri.ts`, `src/stores/system.ts` — quitar `console.log` de debug.
- `src/components/Header.vue` — fix título `/jobs`.
- `src/components/Sidebar.vue`, `src/pages/Settings.vue` — versión desde `__APP_VERSION__`.
- `src/pages/{Printers,Tokens,Cors,Settings,Jobs}.vue`, `src/components/Sidebar.vue` — modales Tailwind v4.
- `src-tauri/src/commands.rs` — fix `reset_to_defaults` (F3) vía predicado testeable.
- `src-tauri/src/api.rs` — fix `document_type:"text"` (F8) vía función testeable.

---

### Task 1: Baseline — rama y commit del estado actual

El working tree está mid-refactor y sin commitear (B3). Antes de tocar nada, fijar una línea base.

**Files:**
- (todo el árbol)

- [ ] **Step 1: Crear rama de trabajo**

```bash
git checkout -b fase-0-saneamiento
```

- [ ] **Step 2: Revisar qué se va a commitear**

Run: `git status`
Expected: lista de archivos modificados/nuevos del refactor actual (nueva estructura `src/`, `src-tauri/src/*.rs`, etc.).

- [ ] **Step 3: Commit de baseline**

```bash
git add -A
git commit -m "chore: baseline commit of current working state before Fase 0"
```

- [ ] **Step 4: Verificar árbol limpio**

Run: `git status`
Expected: `nothing to commit, working tree clean`

---

### Task 2: Eliminar dependencias muertas (B6)

`axios` y `atemporal` no se usan (el código usa `fetch` y `Date` nativo).

**Files:**
- Modify: `package.json`

- [ ] **Step 1: Confirmar que no hay imports**

Run: `grep -rn "axios\|atemporal" src/`
Expected: sin coincidencias en código (solo comentarios tipo "Using native Date instead of atemporal", que también se quitan).

- [ ] **Step 2: Quitar las dependencias de `package.json`**

En `package.json`, eliminar de `"dependencies"` las líneas:

```json
    "atemporal": "^0.1.8",
    "axios": "^1.11.0",
```

- [ ] **Step 3: Quitar comentarios residuales**

En `src/pages/Tokens.vue`, `src/pages/Cors.vue`, `src/pages/Settings.vue`, eliminar la línea:

```ts
// Using native Date instead of atemporal
```

- [ ] **Step 4: Reinstalar y regenerar lockfile**

Run: `npm install`
Expected: termina sin error; `package-lock.json` actualizado sin `axios`/`atemporal`.

- [ ] **Step 5: Verificar build**

Run: `npm run build`
Expected: build exitoso.

- [ ] **Step 6: Commit**

```bash
git add package.json package-lock.json src/pages/Tokens.vue src/pages/Cors.vue src/pages/Settings.vue
git commit -m "chore: remove unused deps (axios, atemporal)"
```

---

### Task 3: Quitar `console.log` de debug (U10)

**Files:**
- Modify: `src/App.vue`
- Modify: `src/utils/tauri.ts`
- Modify: `src/stores/system.ts`

- [ ] **Step 1: Simplificar `onMounted` en `App.vue`**

Reemplazar todo el bloque `onMounted(async () => { ... })` (actualmente con el bloque "=== TAURI DEBUG INFO ===") por:

```ts
onMounted(async () => {
  try {
    await systemStore.initializeSystem();
  } catch (error) {
    console.error('System initialization failed; UI will still render:', error);
  }
});
```

- [ ] **Step 2: Quitar el bloque de debug en `utils/tauri.ts`**

Dentro de la IIFE `export const isTauri = (() => { ... })()`, eliminar el bloque `console.log('DEBUG Tauri Detection:', { ... })` completo (las ~9 líneas), dejando el `return hasTauriInternals || ...`.

- [ ] **Step 3: Quitar logs de debug en `stores/system.ts`**

Eliminar todas las líneas que empiezan con `console.log('DEBUG` o `console.log('Starting system initialization...')` y el bloque `if (typeof window !== 'undefined') { console.log('DEBUG: Window globals:', {...}) }` en `initializeSystem`, `loadSettings` y `updateStatus`. Conservar `console.warn`/`console.error` de fallos reales. Conservar el `console.log('Development mode: ...')` solo si está detrás de la rama no-Tauri (se limpiará del todo en Fase 1).

- [ ] **Step 4: Verificar build**

Run: `npm run build`
Expected: build exitoso.

- [ ] **Step 5: Commit**

```bash
git add src/App.vue src/utils/tauri.ts src/stores/system.ts
git commit -m "chore: remove debug console.log noise from production paths"
```

---

### Task 4: Fix `reset_to_defaults` borra el token admin (F3)

`commands.rs` conserva tokens cuyo `name == "admin"`, pero el token por defecto se llama `"Default Admin Token"` → se borra todo. Fix: conservar tokens con permiso `admin`, vía un predicado testeable.

**Files:**
- Modify: `src-tauri/src/commands.rs:563-598` (función `reset_to_defaults`)
- Test: `src-tauri/src/commands.rs` (módulo `#[cfg(test)]`)

- [ ] **Step 1: Escribir el test que falla**

Añadir al final de `src-tauri/src/commands.rs`:

```rust
#[cfg(test)]
mod tests {
    use crate::types::Token;
    use chrono::Utc;

    fn token_with(name: &str, perms: &[&str]) -> Token {
        Token {
            id: "t".into(),
            name: name.into(),
            token: None,
            token_hash: "h".into(),
            permissions: perms.iter().map(|s| s.to_string()).collect(),
            created_at: Utc::now(),
            expires_at: None,
            is_active: true,
        }
    }

    #[test]
    fn admin_token_survives_reset_regardless_of_name() {
        let admin = token_with("Default Admin Token", &["admin", "print"]);
        let normal = token_with("Web App", &["print"]);
        assert!(super::token_survives_reset(&admin));
        assert!(!super::token_survives_reset(&normal));
    }
}
```

- [ ] **Step 2: Ejecutar el test para ver que falla**

Run: `cd src-tauri && cargo test token_survives_reset`
Expected: FALLA con "cannot find function `token_survives_reset`".

- [ ] **Step 3: Implementar el predicado y usarlo**

Añadir la función (a nivel de módulo en `commands.rs`):

```rust
/// Un token sobrevive a reset_to_defaults si concede permiso admin.
fn token_survives_reset(token: &Token) -> bool {
    token.permissions.iter().any(|p| p == "admin")
}
```

En `reset_to_defaults`, reemplazar el bloque:

```rust
    for token in tokens {
        if token.name != "admin" {
            auth::delete_token(token.id, &state)
                .await
                .map_err(|e| e.to_string())?;
        }
    }
```

por:

```rust
    for token in tokens {
        if !token_survives_reset(&token) {
            auth::delete_token(token.id, &state)
                .await
                .map_err(|e| e.to_string())?;
        }
    }
```

- [ ] **Step 4: Ejecutar el test para ver que pasa**

Run: `cd src-tauri && cargo test token_survives_reset`
Expected: PASA.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/commands.rs
git commit -m "fix: reset_to_defaults preserves admin tokens by permission, not name (F3)"
```

---

### Task 5: Aceptar `document_type:"text"` en la API (F8)

El handler de `/api/print` mapea solo pdf/html/image; "text" → 400, aunque `DocumentType::Text` existe. Extraer el parseo a una función testeable.

**Files:**
- Modify: `src-tauri/src/api.rs:286-291` (dentro de `create_print_job_handler`)
- Test: `src-tauri/src/api.rs` (módulo `#[cfg(test)]`)

- [ ] **Step 1: Escribir el test que falla**

Añadir al final de `src-tauri/src/api.rs`:

```rust
#[cfg(test)]
mod tests {
    use crate::types::DocumentType;

    #[test]
    fn parses_all_supported_document_types() {
        assert!(matches!(super::parse_document_type("pdf"), Some(DocumentType::Pdf)));
        assert!(matches!(super::parse_document_type("html"), Some(DocumentType::Html)));
        assert!(matches!(super::parse_document_type("image"), Some(DocumentType::Image)));
        assert!(matches!(super::parse_document_type("text"), Some(DocumentType::Text)));
        assert!(super::parse_document_type("bogus").is_none());
    }
}
```

- [ ] **Step 2: Ejecutar el test para ver que falla**

Run: `cd src-tauri && cargo test parses_all_supported_document_types`
Expected: FALLA con "cannot find function `parse_document_type`".

- [ ] **Step 3: Implementar la función y usarla**

Añadir a nivel de módulo en `api.rs`:

```rust
/// Mapea el string `document_type` de la API al enum interno.
fn parse_document_type(s: &str) -> Option<DocumentType> {
    match s {
        "pdf" => Some(DocumentType::Pdf),
        "html" => Some(DocumentType::Html),
        "image" => Some(DocumentType::Image),
        "text" => Some(DocumentType::Text),
        _ => None,
    }
}
```

En `create_print_job_handler`, reemplazar:

```rust
    let document_type = match payload.document_type.as_str() {
        "pdf" => DocumentType::Pdf,
        "html" => DocumentType::Html,
        "image" => DocumentType::Image,
        _ => return Err(StatusCode::BAD_REQUEST),
    };
```

por:

```rust
    let document_type =
        parse_document_type(&payload.document_type).ok_or(StatusCode::BAD_REQUEST)?;
```

- [ ] **Step 4: Ejecutar el test para ver que pasa**

Run: `cd src-tauri && cargo test parses_all_supported_document_types`
Expected: PASA.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/api.rs
git commit -m "fix: accept document_type=text in print API (F8)"
```

---

### Task 6: Fix título del header en `/jobs` (U9)

El mapa de títulos no incluye `/jobs`, así que muestra "Print My Bridge".

**Files:**
- Modify: `src/components/Header.vue:23-33`

- [ ] **Step 1: Añadir la entrada `/jobs` al mapa**

En `pageTitle`, dentro del objeto `titles`, añadir tras la línea de `"/printers"`:

```ts
    "/jobs": "Print Jobs",
```

- [ ] **Step 2: Verificar build**

Run: `npm run build`
Expected: build exitoso.

- [ ] **Step 3: Verificación manual**

Run: `npm run tauri dev` (o `npm run dev`), navegar a Jobs.
Expected: el header muestra "Print Jobs".

- [ ] **Step 4: Commit**

```bash
git add src/components/Header.vue
git commit -m "fix: header title for /jobs route (U9)"
```

---

### Task 7: Arreglar scrim de modales para Tailwind v4 (U3)

Las utilidades `bg-opacity-*` se eliminaron en Tailwind v4; el fondo oscuro de los modales no se renderiza. Migrar a la sintaxis de opacidad por slash.

**Files:**
- Modify: `src/components/Sidebar.vue:78`
- Modify: `src/pages/Printers.vue:302`
- Modify: `src/pages/Tokens.vue:378,484`
- Modify: `src/pages/Cors.vue:439,499`
- Modify: `src/pages/Settings.vue:473,519`
- Modify: `src/pages/Jobs.vue:202`

- [ ] **Step 1: Reemplazos en cada archivo**

Aplicar estos reemplazos exactos (todas las ocurrencias):

- `bg-gray-600 bg-opacity-75` → `bg-gray-600/75`  (Sidebar.vue)
- `bg-gray-500 bg-opacity-75` → `bg-gray-500/75`  (Printers, Tokens, Cors, Settings)
- `bg-gray-900 bg-opacity-50` → `bg-gray-900/50`  (Jobs.vue)

- [ ] **Step 2: Confirmar que no quedan ocurrencias**

Run: `grep -rn "bg-opacity-" src/`
Expected: sin coincidencias.

- [ ] **Step 3: Verificar build y revisión visual**

Run: `npm run build`
Expected: build exitoso. En `tauri dev`, abrir un modal (p.ej. crear token): el fondo se oscurece correctamente.

- [ ] **Step 4: Commit**

```bash
git add src/components/Sidebar.vue src/pages/Printers.vue src/pages/Tokens.vue src/pages/Cors.vue src/pages/Settings.vue src/pages/Jobs.vue
git commit -m "fix: modal backdrop opacity for Tailwind v4 (U3)"
```

---

### Task 8: Branding mínimo — título y versión única (U6)

Título de ventana/app correcto y una sola fuente de versión (desde `package.json`).

**Files:**
- Modify: `index.html:7`
- Modify: `src-tauri/tauri.conf.json:3,15`
- Modify: `vite.config.ts`
- Modify: `src/vite-env.d.ts`
- Modify: `src/components/Sidebar.vue:141`
- Modify: `src/pages/Settings.vue:438`

- [ ] **Step 1: Título del documento**

En `index.html`, reemplazar:

```html
    <title>Tauri + Vue + Typescript App</title>
```

por:

```html
    <title>Print My Bridge</title>
```

- [ ] **Step 2: `productName` y título de ventana**

En `src-tauri/tauri.conf.json`, cambiar `"productName": "print-my-bridge"` → `"productName": "Print My Bridge"`, y en `app.windows[0].title` cambiar `"print-my-bridge"` → `"Print My Bridge"`.

- [ ] **Step 3: Inyectar la versión desde `package.json`**

En `vite.config.ts`, añadir al inicio del archivo:

```ts
import pkg from "./package.json";
```

y dentro del objeto devuelto por `defineConfig`, añadir la clave:

```ts
  define: {
    __APP_VERSION__: JSON.stringify(pkg.version),
  },
```

- [ ] **Step 4: Declarar el global en TypeScript**

En `src/vite-env.d.ts`, añadir:

```ts
declare const __APP_VERSION__: string;
```

- [ ] **Step 5: Usar la versión en la UI**

En `src/components/Sidebar.vue`, reemplazar el texto `Print My Bridge v1.0.0` por:

```html
        <p>Print My Bridge v{{ version }}</p>
```

y en el `<script setup>` de `Sidebar.vue` añadir:

```ts
const version = __APP_VERSION__;
```

En `src/pages/Settings.vue`, reemplazar el `<dd class="text-gray-600">1.0.0</dd>` (Application Version) por:

```html
            <dd class="text-gray-600">{{ version }}</dd>
```

y en el `<script setup>` de `Settings.vue` añadir:

```ts
const version = __APP_VERSION__;
```

- [ ] **Step 6: Verificar build**

Run: `npm run build`
Expected: build exitoso; sin errores de tipo por `__APP_VERSION__`.

- [ ] **Step 7: Commit**

```bash
git add index.html src-tauri/tauri.conf.json vite.config.ts src/vite-env.d.ts src/components/Sidebar.vue src/pages/Settings.vue
git commit -m "chore: single-source app version + proper product title (U6)"
```

---

### Task 9: Verificación final de la Fase 0

- [ ] **Step 1: Tests de Rust**

Run: `cd src-tauri && cargo test`
Expected: todos los tests pasan (incluye `token_survives_reset`, `parses_all_supported_document_types`).

- [ ] **Step 2: Build de frontend**

Run: `npm run build`
Expected: build exitoso, sin warnings de deps muertas.

- [ ] **Step 3: Sin restos**

Run: `grep -rn "bg-opacity-\|DEBUG Tauri\|=== TAURI DEBUG" src/` y `grep -rn "axios\|atemporal" src/ package.json`
Expected: sin coincidencias.

- [ ] **Step 4: Árbol limpio**

Run: `git status`
Expected: `working tree clean` en la rama `fase-0-saneamiento`.

---

## Self-review (cobertura de Fase 0 del spec)

| Hallazgo Fase 0 | Tarea |
|---|---|
| B3 Working tree sucio | Task 1 |
| B6 Deps muertas | Task 2 |
| U10 console.log | Task 3 |
| F3 reset_to_defaults | Task 4 |
| F8 document_type text | Task 5 |
| U9 Título /jobs | Task 6 |
| U3 Modales v4 | Task 7 |
| U6 Branding (título/versión) | Task 8 |

Branding de logo/favicon (resto de U6) queda en Fase 2 (rediseño), según el spec.

---

## Índice de planes siguientes (a generar con writing-plans)

La Fase 1 es grande (varios subsistemas) y se divide en sub-planes; cada uno produce
software funcional y testeable por sí solo:

- **Plan 1A — Persistencia (SQLite):** pool + migraciones + repos (tokens, jobs, cors,
  settings, audit); arranque que carga de DB; export/import migrado. (F2)
- **Plan 1B — Motor de impresión real:** `PrintBackend` trait + CUPS + Windows + raw;
  formatos pdf/raw/imagen/texto; ciclo de vida real del job; `retry_job` con blob;
  capacidades reales; printer por defecto robusto. (F1, F4, F5, H3)
- **Plan 1C — Seguridad y reactividad:** first-run sin token hardcodeado; CORS estricto
  único; body limit; rate limit; CSP + fuentes locales; eventos en vez de polling;
  eliminar fallbacks que fingen éxito; `updateDomain` correcto; tipos alineados; arnés
  Vitest. (S1, S2, S3, S4, S5, F6, F7, H4, H5, H6, H7, B2)
- **Plan 2 — Rediseño UI/UX:** design system + dark mode; librería de componentes;
  Toast/Dialog reemplazando alert/confirm/prompt; rediseño de páginas + onboarding;
  accesibilidad AA; branding completo. (U1, U2, U4, U5, U7, U8, B1, U6-logo)
- **Plan 3 — Enterprise/multiplataforma:** tray + single-instance + autostart + updater;
  HTML→PDF; audit log en UI; packaging firmado; tests E2E; docs. (H1, H2, B4, B7)

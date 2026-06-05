# Fase 3 — Enterprise / multiplataforma — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Convertir la app en un servicio de escritorio "siempre disponible" y distribuible: vive en la bandeja, arranca con el sistema, se actualiza solo, imprime HTML, expone su audit log, y se empaqueta firmado por plataforma con docs al día.

**Architecture:** Plugins oficiales de Tauri (single-instance, tray, autostart, updater). HTML se imprime renderizando en una `WebviewWindow` oculta y exportando a PDF que entra al pipeline de Fase 1B. El audit log de Fase 1A se expone en la UI. Packaging por plataforma vía CI de GitHub Actions ya presente, con firma/notarización.

**Tech Stack:** Tauri 2 plugins, Rust, Vue, GitHub Actions.

**Spec de referencia:** [../specs/2026-06-04-print-my-bridge-redesign-design.md](../specs/2026-06-04-print-my-bridge-redesign-design.md) §7,§8 — resuelve **H1, H2, B4, B7** y completa D3/D6.

**Precondición:** Fases 1 y 2 completas. Rama `fase-3-enterprise`.

---

## Mapa de archivos

- `src-tauri/Cargo.toml`, `src-tauri/capabilities/default.json` — plugins + permisos.
- `src-tauri/src/main.rs` — registrar plugins; lógica de tray y cierre-a-bandeja.
- `src-tauri/src/printing/html.rs` — HTML→PDF vía webview oculto.
- `src-tauri/src/printing/{mod,windows,cups}.rs` — enchufar HTML.
- `src/pages/Audit.vue` (o sección en Settings) — ver audit log.
- `src-tauri/tauri.conf.json` — config del updater + bundle.
- `.github/workflows/*` — firma/notarización.
- `README.md` — alinear con la realidad (B4).

---

### Task 1: Single-instance (H2)

**Files:**
- Modify: `src-tauri/Cargo.toml`, `src-tauri/src/main.rs`

- [ ] **Step 1: Añadir el plugin**

`Cargo.toml`: `tauri-plugin-single-instance = "2"`.

- [ ] **Step 2: Registrar (primero en la cadena de plugins)**

En `main.rs`, `.plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| { /* enfocar ventana existente */ }))`. Verificar API en la doc del plugin.

- [ ] **Step 3: Verificación**

Run: lanzar la app dos veces.
Expected: la segunda instancia no arranca otro servidor; enfoca la ventana existente.

- [ ] **Step 4: Commit**

```bash
git add -A && git commit -m "feat: single-instance guard (H2)"
```

---

### Task 2: System tray + cerrar a bandeja (H1)

**Files:**
- Modify: `src-tauri/src/main.rs`, `src-tauri/capabilities/default.json`

- [ ] **Step 1: Tray con menú**

Crear `TrayIcon` con menú: "Abrir", "Estado del servidor" (etiqueta dinámica), "Salir". Click izquierdo abre/enfoca la ventana. (API `tauri::tray` de Tauri 2.)

- [ ] **Step 2: Cerrar a bandeja**

Interceptar el evento de cierre de ventana: si `settings.minimize_to_tray`, `event.prevent_close()` y ocultar la ventana en vez de salir (resuelve el setting que hoy no hace nada). "Salir" del tray cierra de verdad.

- [ ] **Step 3: Permisos**

Añadir los permisos de tray/menu necesarios en `capabilities/default.json`.

- [ ] **Step 4: Verificación**

Run: `npm run tauri dev`, cerrar ventana con `minimize_to_tray` activo.
Expected: la app sigue en bandeja con el servidor corriendo; "Salir" la cierra.

- [ ] **Step 5: Commit**

```bash
git add -A && git commit -m "feat: system tray + close-to-tray (H1)"
```

---

### Task 3: Autostart al iniciar sesión

**Files:**
- Modify: `src-tauri/Cargo.toml`, `src-tauri/src/main.rs`, `src/pages/Settings.vue`, `src/stores/system.ts`

- [ ] **Step 1: Plugin**

`Cargo.toml`: `tauri-plugin-autostart = "2"`. Registrar en `main.rs`.

- [ ] **Step 2: Setting en UI**

Añadir toggle "Iniciar con el sistema" en Settings, cableado a `enable()/disable()/isEnabled()` del plugin vía comando Tauri.

- [ ] **Step 3: Verificación + Commit**

Run: activar el toggle, reiniciar sesión (manual).
Expected: la app arranca sola.

```bash
git add -A && git commit -m "feat: launch-on-login autostart"
```

---

### Task 4: Updater (D6)

**Files:**
- Modify: `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/src/main.rs`, `src/stores/system.ts`

- [ ] **Step 1: Plugin + config**

`tauri-plugin-updater = "2"`. Configurar `plugins.updater` en `tauri.conf.json` (endpoints, pubkey). Generar par de claves de firma del updater y documentarlo.

- [ ] **Step 2: Hacer real "check for updates"**

Cablear el setting `checkForUpdates`: al arrancar (y bajo demanda) consultar updates; mostrar un toast/diálogo si hay versión nueva. Verificar API del plugin.

- [ ] **Step 3: Verificación + Commit**

```bash
git add -A && git commit -m "feat: auto-updater wired to settings (D6)"
```

---

### Task 5: Impresión HTML (D3)

**Files:**
- Create: `src-tauri/src/printing/html.rs`
- Modify: `src-tauri/src/printing/{mod,cups,windows}.rs`

- [ ] **Step 1: Render HTML→PDF en webview oculto**

`html.rs`: crear una `WebviewWindow` oculta, cargar el HTML (data URL), esperar `load`, y exportar a PDF. **Verificar la API de exportación a PDF disponible en Tauri 2/WRY**; si no hay print-to-PDF nativo cross-platform, documentar la alternativa (motor de render embebido) y, mientras, mantener HTML detrás de un flag. El PDF resultante entra al pipeline PDF de Fase 1B.

- [ ] **Step 2: Enchufar en los backends**

En `cups.rs`/`windows.rs`, el brazo `DocumentType::Html` llama a `html::render_to_pdf(...)` y luego imprime el PDF. Quitar el error "not supported" de Fase 1B.

- [ ] **Step 3: Verificación**

Imprimir un HTML simple a "Print to PDF".
Expected: salida correcta.

- [ ] **Step 4: Commit**

```bash
git add -A && git commit -m "feat(printing): HTML via hidden-webview render to PDF (D3)"
```

---

### Task 6: Audit log en la UI (§8)

**Files:**
- Modify: `src-tauri/src/commands.rs` (comando `get_audit_log`)
- Create: `src/pages/Audit.vue` (o sección en Settings) + ruta

- [ ] **Step 1: Comando**

`#[tauri::command] get_audit_log(limit) -> Vec<AuditEntry>` usando `repo_audit` (Fase 1A). Asegurar que las acciones sensibles ya escriben al log (crear/borrar token, imprimir, cambios CORS).

- [ ] **Step 2: Vista**

Tabla (componente `Table` de Fase 2) con timestamp/actor/acción/detalle, filtrable.

- [ ] **Step 3: Build + Commit**

```bash
git add -A && git commit -m "feat: audit log viewer in UI (§8)"
```

---

### Task 7: Observabilidad — logging real (§8)

**Files:**
- Modify: `src-tauri/src/main.rs`

- [ ] **Step 1: Logging configurable a archivo**

Hacer que `settings.log_level`/`enable_logging` tengan efecto: configurar `tracing_subscriber` con nivel dinámico y salida a archivo rotado en el data dir (además de consola en dev).

- [ ] **Step 2: Verificación + Commit**

```bash
git add -A && git commit -m "feat: configurable tracing to rotating file (§8)"
```

---

### Task 8: Packaging firmado por plataforma + CI

**Files:**
- Modify: `.github/workflows/*`, `src-tauri/tauri.conf.json` (`bundle`)

- [ ] **Step 1: Revisar/actualizar workflows**

Confirmar matriz Windows/macOS/Linux; añadir pasos de firma (Windows code signing), notarización (macOS), targets AppImage/deb (Linux). Documentar los secrets requeridos. Si no hay credenciales, dejar el pipeline preparado y los pasos de firma como opcionales/guardados tras condición.

- [ ] **Step 2: Build de release local**

Run: `npm run tauri build`
Expected: genera el bundle de la plataforma actual sin error.

- [ ] **Step 3: Commit**

```bash
git add -A && git commit -m "build: signed cross-platform packaging in CI"
```

---

### Task 9: Alinear README y docs con la realidad (B4)

**Files:**
- Modify: `README.md`
- Modify: `src/pages/Docs.vue` (si no se generó desde OpenAPI en Fase 1)

- [ ] **Step 1: Actualizar README**

Reflejar lo realmente soportado (impresión real pdf/raw/imagen/texto/html; persistencia SQLite; first-run sin credenciales por defecto; tray/autostart/updater; plataformas). Quitar promesas no cumplidas; aclarar que mobile está fuera de alcance (B7).

- [ ] **Step 2: Docs de API**

Asegurar que la página Docs refleja `/api/v1`, ejemplos correctos (camelCase real), y `document_type` incluye `text`/`raw`.

- [ ] **Step 3: Commit**

```bash
git add -A && git commit -m "docs: align README and API docs with shipped features (B4,B7)"
```

---

## Self-review (cobertura)

| Requisito spec §7,§8 | Tarea |
|---|---|
| Single-instance (H2) | 1 |
| Tray + close-to-tray (H1) | 2 |
| Autostart | 3 |
| Updater (D6) | 4 |
| HTML→PDF (D3) | 5 |
| Audit log UI | 6 |
| Logging configurable | 7 |
| Packaging firmado | 8 |
| README/docs (B4,B7) | 9 |

Con la Fase 3 completa, el proyecto cumple la definición de "listo" del spec: seguro, funcional, eficiente, multiplataforma y con calidad enterprise visible.

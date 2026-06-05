# Print My Bridge — Rediseño profesional y auditoría de remediación

**Fecha:** 2026-06-04
**Estado:** Diseño propuesto (pendiente de revisión del usuario)
**Autor:** Auditoría técnica + diseño
**Tipo:** Spec maestro (visión completa, entregable por fases)

---

## 1. Contexto y objetivo

Print My Bridge es una app de escritorio (Tauri 2 + Rust/Axum + Vue 3) que expone un
servidor HTTP local en `127.0.0.1` para que aplicaciones web puedan imprimir en
impresoras del sistema, con autenticación por token y control de CORS. Es el modelo
"local print bridge" (estilo QZ Tray / PrintNode Client).

**Objetivo del proyecto:** convertir Print My Bridge en la opción **más profesional,
enterprise, segura, eficiente y multiplataforma** para imprimir desde la web.

Hoy el proyecto **no cumple su promesa central**: no imprime de verdad y no persiste
estado. Este documento define el estado objetivo y un plan de remediación + rediseño
por fases, cada una entregable de forma independiente.

## 2. Estado actual (resumen de la auditoría)

Detalle completo en la auditoría de la sesión. Bloqueadores y riesgos principales:

- **Bloqueante F1 — No imprime:** `print_document()` es un stub (`sleep(100ms)`).
- **Bloqueante F2 — Sin persistencia:** todo en `HashMap` en memoria; las funciones de
  guardado existen pero nunca se llaman.
- **Seguridad S1 — Backdoor:** token admin hardcodeado `pk_admin_default_token_12345`.
- **Seguridad S2 — Bypass CORS:** match por substring (`contains("localhost")`).
- **Seguridad S3/S4/S5:** body sin límite, sin rate-limit, CSP nula, tokens en
  `localStorage`.
- **Funcionalidad F3–F8:** `reset_to_defaults` borra el admin; printer por defecto puede
  no existir; `retry_job` no puede reimprimir; los stores fingen éxito al fallar el
  backend; "editar dominio" roto; `document_type:"text"` rechazado.
- **UI/UX U1–U10:** estética genérica, `alert/confirm/prompt` nativos, modales rotos en
  Tailwind v4 (`bg-opacity-*`), sin dark mode, sin librería de componentes, branding
  inexistente, `console.log` en producción.
- **Build B1–B7:** `tailwind.config.js` ignorado en v4, fuentes por red, working tree
  sucio, README con features inexistentes, cero tests, deps muertas (`axios`,
  `atemporal`), `lib.rs` mobile vacío.

La tabla de trazabilidad hallazgo → fase está en §13.

## 3. Principios de diseño y definición de "listo"

1. **Honestidad de estado:** la UI nunca finge éxito. Un fallo del backend se muestra
   como fallo. Se eliminan todos los "fallbacks de modo desarrollo" que mutan estado
   local al fallar.
2. **Una sola fuente de verdad:** el backend (SQLite) es la autoridad. El frontend no
   persiste datos de negocio en `localStorage` (solo preferencias de UI: tema, densidad).
3. **Seguro por defecto:** sin credenciales por defecto; allowlist explícita; límites de
   recursos; CSP estricta; binding solo a loopback.
4. **Eficiente y reactivo:** eventos en lugar de polling; operaciones de impresión
   asíncronas y no bloqueantes.
5. **Multiplataforma real:** comportamiento equivalente en Windows, macOS y Linux,
   con una abstracción de impresión por plataforma.
6. **Calidad enterprise visible:** design system propio, accesible (WCAG AA), con
   identidad de marca, dark mode y componentes consistentes.
7. **Verificable:** tests automatizados en backend (lógica crítica) y frontend
   (stores/componentes), más smoke tests de impresión.

**"Listo" =** un usuario instala la app firmada, completa el setup inicial (token
generado y mostrado una vez), registra el origen de su web, y desde el navegador imprime
un PDF y una etiqueta ZPL que **salen físicamente** en la impresora seleccionada; el
estado sobrevive reinicios; no hay credenciales por defecto; la UI es coherente, accesible
y con dark mode.

## 4. Decisiones tomadas (ajustables)

Como se pidió proceder sin ronda de preguntas, se fijan estos defaults razonables.
Cualquiera puede revertirse antes de implementar.

| # | Decisión | Default elegido | Alternativa |
|---|----------|-----------------|-------------|
| D1 | **Persistencia** | **SQLite** (`rusqlite` con feature `bundled`, sin dependencia de sistema) con capa de repositorios + migraciones | Archivos JSON en config dir |
| D2 | **Formatos de impresión Fase 1** | **Raw (ZPL/EPL/ESC-POS), PDF, imagen y texto** como first-class | Solo PDF |
| D3 | **HTML** | Fase 3 (render en webview oculto → PDF → imprimir); es el caso más difícil cross-platform | Excluir HTML |
| D4 | **Compatibilidad de API** | Mantener endpoints actuales **y** añadir `/api/v1/*` versionado y mejorado; deprecación gradual | Romper y rediseñar limpio |
| D5 | **Identidad / nombre** | Mantener "Print My Bridge"; crear logo e identidad; `productName` con mayúsculas correctas | Renombrar |
| D6 | **Updates** | `tauri-plugin-updater` (hace real el setting "check for updates") | Manual |
| D7 | **Tema** | Light + Dark con preferencia del sistema + override manual | Solo light |
| D8 | **Transporte** | HTTP en loopback (como hoy). TLS/`https://localhost` con cert local = futuro | TLS desde Fase 1 |
| D9 | **Stack** | Sin cambios: Tauri 2, Rust, Axum, Vue 3, Pinia, Tailwind v4 | — |

## 5. Arquitectura objetivo (backend)

### 5.1 Módulos

Se mantiene la separación actual y se añaden capas de persistencia, impresión real y
seguridad. Estructura propuesta de `src-tauri/src/`:

```
main.rs            # bootstrap: tray, single-instance, autostart, setup, server
lib.rs             # (desktop) — mobile queda explícitamente fuera de alcance
state.rs           # AppState: handles, no datos de negocio en memoria volátil
db/                # NUEVO
  mod.rs           # pool de conexión, runner de migraciones
  migrations/      # SQL versionado
  repo_tokens.rs   # repositorios (CRUD) por agregado
  repo_jobs.rs
  repo_cors.rs
  repo_settings.rs
  repo_audit.rs    # NUEVO: registro de auditoría
printing/          # NUEVO (reemplaza al stub)
  mod.rs           # PrintBackend trait + selección por OS
  cups.rs          # macOS/Linux (CUPS)
  windows.rs       # Windows (spooler/PDFium)
  raw.rs           # passthrough ZPL/ESC-POS vía printers crate
  render.rs        # imagen/HTML→PDF (fases posteriores)
jobs.rs            # ciclo de vida del job sobre el motor real
printers.rs        # discovery real + capacidades reales
auth.rs            # tokens (hash en reposo, compare constante)
cors.rs            # match de origen estricto y único (sin duplicado)
security.rs        # NUEVO: middlewares (body limit, rate limit, headers)
api.rs             # router Axum, /api/v1, eventos
commands.rs        # comandos Tauri (sin lógica de negocio duplicada)
events.rs          # NUEVO: emisión de eventos al frontend
types.rs           # tipos compartidos (alineados 1:1 con TS)
```

### 5.2 Persistencia (SQLite)

- **Motor:** `rusqlite` con feature `bundled` (compila SQLite, cero dependencia de
  sistema → multiplataforma sin fricción). Acceso serializado vía pool ligero
  (`r2d2_sqlite`) o `Mutex<Connection>` dado el bajo nivel de concurrencia.
- **Ubicación:** `dirs::data_dir()/print-my-bridge/printbridge.db` (reusar `get_app_data_dir`).
- **Migraciones:** runner simple versionado (tabla `schema_version`) o `refinery`.
- **Esquema inicial (v1):**

  ```sql
  tokens(id TEXT PK, name TEXT, token_hash TEXT UNIQUE, permissions TEXT, /* JSON */
         created_at TEXT, expires_at TEXT NULL, is_active INTEGER, last_used_at TEXT NULL)
  cors_domains(id TEXT PK, domain TEXT UNIQUE, description TEXT NULL, is_active INTEGER,
               created_at TEXT, last_used TEXT NULL)
  jobs(id TEXT PK, token_id TEXT, printer_id TEXT, document_type TEXT, status TEXT,
       options TEXT /*JSON*/, progress REAL, pages_printed INTEGER, total_pages INTEGER,
       created_at TEXT, started_at TEXT NULL, completed_at TEXT NULL, error_message TEXT NULL,
       document_ref TEXT NULL /* ruta a blob temporal para retry */)
  settings(key TEXT PK, value TEXT)  -- o fila única JSON
  audit_log(id INTEGER PK AUTOINCREMENT, ts TEXT, actor TEXT, action TEXT, detail TEXT)
  ```

- **Datos de documento:** los bytes del documento NO van en la fila del job. Se guardan
  como blob temporal en disco (`.../jobs/<id>.bin`) referenciado por `document_ref`, con
  retención configurable y limpieza. Esto habilita `retry_job` real (resuelve F5).
- **Tokens en reposo:** solo `token_hash`. El valor en claro existe únicamente en la
  respuesta de creación/regeneración y nunca se persiste ni en backend ni en frontend
  (resuelve S5).

### 5.3 Motor de impresión real (resuelve F1)

Abstracción por plataforma:

```rust
trait PrintBackend {
    fn list_printers(&self) -> Result<Vec<SystemPrinter>>;      // discovery real
    fn capabilities(&self, id: &PrinterId) -> Result<Caps>;     // reales, no heurística
    fn submit(&self, job: &PrintPayload) -> Result<SpoolHandle>; // envía al spooler
    fn poll(&self, h: &SpoolHandle) -> Result<SpoolState>;       // estado real
}
```

- **Raw (ZPL/EPL/ESC-POS/bytes) — first-class, fácil y de alto valor enterprise:** se
  pasan los bytes directo al spooler con la crate `printers` (`print`/`print_file`). Es
  exactamente lo que requieren impresoras de etiquetas y de tickets (D2).
- **macOS / Linux:** CUPS. CUPS imprime PDF, PostScript, imagen y texto de forma nativa
  vía sus filtros (`lp`/`lpr`), que es lo que la crate `printers` usa por debajo.
- **Windows:** el spooler no rasteriza PDF por sí solo. Camino recomendado: rasterizar
  PDF con **PDFium** (`pdfium-render`) y enviar a GDI, o como alternativa documentada un
  helper de impresión silenciosa empaquetado. Raw/texto/imagen van directo al spooler.
- **Imagen:** rasterizado y envío (CUPS nativo en Unix; GDI en Windows).
- **HTML (Fase 3):** render en una `WebviewWindow` oculta → exportar a PDF → pipeline PDF.
- **Capacidades reales:** consultar color/dúplex/tamaños desde el driver/IPP en vez de
  adivinar por el nombre (mejora la heurística actual de `printers.rs`).
- **Ciclo de vida del job:** `Queued → Printing → Completed | Failed | Cancelled`, con
  progreso derivado del estado real del spooler cuando esté disponible (mejora H3); si la
  plataforma no expone progreso fino, se reportan transiciones honestas (no 0→100 ficticio).

### 5.4 Seguridad

- **Sin credenciales por defecto (S1):** en primer arranque se genera un token admin
  aleatorio, se muestra **una sola vez** en la pantalla de setup, y se guarda solo el
  hash. Nada hardcodeado. Si la DB no tiene tokens, la app entra en modo "first-run".
- **CORS estricto (S2):** parseo real del `Origin` (esquema + host + puerto), match exacto
  contra la allowlist; wildcard de subdominio (`*.example.com`) seguro; `localhost`/IP
  loopback permitidos solo como host exacto, no por substring. Una única implementación
  (se elimina la duplicada de `state.rs`/`cors.rs`). `allow_headers` acotado a los
  necesarios (no `Any`). `last_used` se actualiza en la ruta real (resuelve H4/H5).
- **Límite de body (S3):** `DefaultBodyLimit` configurable (default 25 MB) en `/api/*`.
- **Rate limiting (S4):** capa por IP (`tower_governor` o token-bucket propio) + tope de
  jobs concurrentes y de cola por token.
- **CSP estricta (S4/S5):** CSP explícita en `tauri.conf.json` (`default-src 'self'`,
  sin remoto); fuentes empaquetadas localmente (resuelve B2).
- **Hashing:** SHA-256 con comparación en tiempo constante; evaluar HMAC-SHA256 con clave
  de dispositivo. Documentar la decisión.
- **Audit log:** toda acción sensible (crear/borrar token, imprimir, cambiar CORS) se
  registra en `audit_log` con timestamp y actor.
- **Binding:** se mantiene `127.0.0.1` únicamente (documentado).

### 5.5 API HTTP (`/api/v1`)

- Se conservan los endpoints actuales por compatibilidad (D4) y se añade `/api/v1`:
  - `POST /api/v1/auth/validate`
  - `GET  /api/v1/printers`, `GET /api/v1/printers/{id}/capabilities`
  - `POST /api/v1/print` (acepta `pdf|image|text|raw`; `html` en Fase 3)
  - `GET  /api/v1/jobs/{id}`, `DELETE /api/v1/jobs/{id}`
  - `GET  /health` (sin auth)
- Respuestas con envelope `ApiResponse` consistente y códigos HTTP correctos.
- `document_type: "text"` y `"raw"` soportados (resuelve F8).
- Esquema OpenAPI generado para la página de Docs (deja de estar hardcodeada/obsoleta).

### 5.6 IPC Tauri + eventos (resuelve H6)

- El backend emite eventos: `server://status`, `printer://changed`, `job://updated`,
  `setup://required`. El frontend se suscribe con `listen()` y actualiza stores de forma
  reactiva. Se elimina el polling por `setInterval` y sus fugas.
- Los comandos Tauri quedan como wrappers finos sobre la capa de servicios (sin lógica
  duplicada con `settings.rs`, que se elimina o se reduce a repos).

### 5.7 Frontend (stores y manejo de error)

- **Eliminar todos los fallbacks que fingen éxito** (resuelve F6): los stores propagan el
  error; no se fabrican tokens `pk_dev_*` ni se muta estado local al fallar. El "modo
  desarrollo" se maneja con datos de prueba explícitos detrás de un flag, no mezclado en
  el camino de producción.
- **Sin persistencia de negocio en `localStorage`** (resuelve S5): solo se persisten
  preferencias de UI (tema, densidad, sidebar). Tokens/jobs/cors/printers se leen del
  backend.
- **Tipos alineados 1:1 con Rust** (resuelve H7): generar/auditar `types/index.ts` contra
  `types.rs` (incluye `text`/`raw`, `pagesPrinted`, `totalPages`, `startedAt`,
  `description`, `lastUsed`).
- **Arreglar `updateDomain`** para que actualice el dominio (resuelve F7).
- **Quitar `console.log` de debug** (resuelve U10) y usar un logger condicionado a dev.

## 6. Rediseño UI/UX

### 6.1 Design system (Tailwind v4 nativo)

- Tokens definidos en CSS con `@theme` (no en `tailwind.config.js`, que se elimina por
  estar ignorado en v4 — resuelve B1): paleta, tipografía, espaciado, radios, sombras,
  z-index, duraciones.
- **Paleta:** abandonar el `blue-600` genérico. Primario considerado (p.ej. índigo/azul
  acero profundo) + un acento preciso + grises neutros con contraste AA. Colores
  semánticos (success/warning/danger/info) consistentes.
- **Tipografía:** Inter (u otro par editorial) **empaquetada localmente** (resuelve B2),
  con escala tipográfica definida.
- **Dark + Light** (D7): variables por tema, `prefers-color-scheme` + override manual
  persistido en preferencias de UI. `prefers-reduced-motion` respetado.

### 6.2 Librería de componentes

Construir primitivas compartidas en `src/components/ui/` para eliminar la inconsistencia
(resuelve U2/U3/U4):

- `Button`, `IconButton`, `Card`, `Modal` (focus-trap, `Esc`, scrim que funciona en v4),
  `Drawer`, `Toast`/`useToast` (reemplaza **todos** los `alert()`), `ConfirmDialog`
  (reemplaza `confirm()`), `PromptDialog` (reemplaza `prompt()`), `Table` (con
  paginación/orden), `Badge`/`StatusDot`, `Input`/`Select`/`Toggle`/`Checkbox`,
  `EmptyState`, `Skeleton`/`Spinner`, `Tooltip`, `CodeBlock` (para Docs).

### 6.3 Arquitectura de información y páginas

Se mantienen las 7 secciones, refinadas, más flujos nuevos:

- **First-run / Setup (NUEVO):** al no haber tokens, onboarding que genera y muestra el
  token admin una vez, ayuda a registrar el primer origen y verifica una impresión de
  prueba.
- **Dashboard:** vista de operación real — salud del servidor, throughput, jobs recientes,
  alertas accionables (sin métricas duplicadas/ficticias como hoy).
- **Printers:** lista con estado real, capacidades reales, test print real, default.
- **Jobs:** tabla con filtros/orden/paginación, detalle de job, progreso honesto, retry
  real.
- **Tokens:** crear/rotar/revocar; mostrar valor solo una vez; permisos; expiración.
- **CORS:** allowlist con edición real de dominio; test de origen como diálogo (no
  `prompt`); import/export.
- **Docs:** generada desde OpenAPI; ejemplos `fetch`/cURL correctos y al día.
- **Settings:** puerto, autostart, tray, updates, logging, retención, tema/densidad.
- **Layout/Header/Sidebar:** corregir título de `/jobs` (U9), branding real, indicadores
  de estado por evento.

### 6.4 Accesibilidad (objetivo WCAG 2.1 AA)

- Foco visible y `focus-trap` en modales; navegación por teclado completa; `Esc` cierra.
- Roles/ARIA en componentes; estados no solo por color (icono + texto).
- Contraste AA en ambos temas; `prefers-reduced-motion`.
- Targets táctiles/click adecuados; labels en botones solo-icono (resuelve U8).

### 6.5 Branding (resuelve U6)

- Nombre de producto, logo e iconografía propios; `productName`/título de ventana/`<title>`
  coherentes; favicon real (no el de Vite); una sola fuente de versión (desde
  `package.json`/Cargo, mostrada en UI).

## 7. Multiplataforma y packaging (resuelve H1/H2, B7)

- **Single-instance:** `tauri-plugin-single-instance` (evita doble bind del puerto).
- **System tray:** `tauri-plugin-tray` con menú (mostrar/ocultar, estado del servidor,
  salir); "cerrar a bandeja" real cuando `minimize_to_tray` está activo (hace real el
  setting actual).
- **Autostart:** `tauri-plugin-autostart` (lanzar al iniciar sesión — el bridge debe estar
  siempre disponible).
- **Updater:** `tauri-plugin-updater` (D6).
- **Ventana:** tamaño mínimo (p.ej. 1024×700), default mayor, recordando tamaño/posición
  (resuelve U5).
- **Empaquetado/firma:** Windows (code signing), macOS (notarización), Linux
  (AppImage/deb); revisar CI de GitHub Actions ya existente.
- **Mobile:** explícitamente fuera de alcance; `lib.rs` se documenta como no-objetivo o se
  retira el andamiaje engañoso (resuelve B7).

## 8. Observabilidad y logging

- `tracing` con niveles configurables (el setting `log_level` pasa a tener efecto real),
  salida a archivo rotado en el data dir + consola en dev.
- `audit_log` consultable desde la UI (vista mínima en Settings o sección dedicada).
- Sin `console.log` de debug en el frontend de producción.

## 9. Estrategia de testing (resuelve B5)

- **Rust unit/integration:** auth (hash/compare, expiración), CORS (match de origen y
  bypass), jobs (ciclo de vida, retry con blob), repos SQLite (migración + CRUD),
  límites de seguridad (body/rate). `axum-test` para handlers.
- **Frontend:** Vitest para stores (sin fallbacks, manejo de error), componentes UI
  críticos (Modal/Toast/Table), y validaciones.
- **Smoke de impresión:** prueba manual documentada + impresora virtual (CUPS-PDF / "Print
  to PDF") en CI donde sea posible.

## 10. Fases de entrega

Cada fase es entregable y deja la app en estado coherente. Cada una tendrá su propio plan
de implementación (writing-plans).

### Fase 0 — Saneamiento (bajo riesgo, base limpia)
Working tree limpio y commiteado; quitar `console.log`; quitar deps muertas (`axios`,
`atemporal`); branding mínimo (título, favicon, versión única); corregir bugs triviales:
título `/jobs` (U9), `reset_to_defaults` (F3), `document_type:"text"` en API (F8),
modales Tailwind v4 (`bg-opacity-*` → sintaxis v4, U3). Sin cambios de arquitectura.
**Aceptación:** build limpio, sin warnings de deps muertas, modales con scrim correcto,
no hay credenciales mostradas en título; trabajo commiteado.

### Fase 1 — Núcleo funcional + seguridad (vuelve el producto real)
Persistencia SQLite (D1); motor de impresión real raw+PDF+imagen+texto (D2); first-run
sin token hardcodeado (S1); CORS estricto único (S2/H4/H5); body limit (S3); rate limit
(S4); CSP + fuentes locales (S5/B2); eventos en vez de polling (H6); eliminar fallbacks
que fingen éxito (F6); `updateDomain` correcto (F7); printer por defecto robusto (F4);
`retry_job` real con blob (F5); tipos alineados (H7).
**Aceptación:** imprimir PDF y ZPL reales desde el navegador; estado sobrevive reinicio;
sin token por defecto; CORS bloquea `localhost.evil.com`; tests verdes de auth/cors/jobs.

### Fase 2 — Rediseño UI/UX
Design system con dark mode (U1/D7); librería de componentes (U4); reemplazo total de
`alert/confirm/prompt` por Toast/Dialog (U2); rediseño de las 7 páginas + first-run/
onboarding; accesibilidad AA (U8); branding completo (U6).
**Aceptación:** todas las páginas usan los componentes nuevos; sin diálogos nativos;
dark mode funcional; auditoría de accesibilidad AA pasa en las vistas clave.

### Fase 3 — Enterprise / multiplataforma
Tray + single-instance + autostart + updater (H1/H2/D6); HTML→PDF (D3); audit log en UI;
observabilidad; packaging firmado por plataforma; tests E2E; README/Docs al día (B4).
**Aceptación:** la app vive en bandeja, arranca con el sistema, se actualiza sola;
HTML imprime; binarios firmados por plataforma; docs coinciden con la realidad.

## 11. No-goals / YAGNI

- App móvil (iOS/Android).
- Impresión en la nube / relay remoto (se mantiene loopback).
- Multiusuario / RBAC complejo más allá de permisos `print|query|admin`.
- Editor/preview de documentos dentro de la app.
- HTML avanzado con CSS de impresión complejo en Fase 1 (se difiere a Fase 3).

## 12. Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Impresión de PDF en Windows es la parte más frágil | Aislar tras `PrintBackend`; PDFium con fallback documentado; smoke tests por OS |
| HTML→PDF cross-platform complejo | Diferido a Fase 3; usar webview oculto del propio Tauri |
| Migración a SQLite puede romper formato de export/import actual | Mantener import/export con versión y migrar formato; tests de round-trip |
| Compatibilidad de API al introducir `/api/v1` | Mantener endpoints viejos hasta Fase 3; documentar deprecación |
| Firma/notarización requiere credenciales del usuario | Documentar requisitos; CI preparado pero opcional |

## 13. Trazabilidad hallazgo → fase

| Hallazgo | Severidad | Fase |
|----------|-----------|------|
| F1 No imprime | Crítico | 1 |
| F2 Sin persistencia | Crítico | 1 |
| S1 Token hardcodeado | Crítico | 1 |
| S2 Bypass CORS | Crítico | 1 |
| S3 Body sin límite | Crítico | 1 |
| S4 Sin rate-limit | Alto | 1 |
| S5 CSP nula / tokens en localStorage | Alto | 1 |
| F3 reset_to_defaults borra admin | Alto | 0 |
| F4 Default printer inexistente | Alto | 1 |
| F5 retry_job no reimprime | Alto | 1 |
| F6 Stores fingen éxito | Crítico | 1 |
| F7 updateDomain roto | Medio | 1 |
| F8 document_type text rechazado | Medio | 0 |
| H1 Sin tray | Alto | 3 |
| H2 Sin single-instance | Alto | 3 |
| H3 Métricas/progreso ficticios | Medio | 1 |
| H4/H5 CORS last_used / duplicado | Medio | 1 |
| H6 Polling con fugas | Alto | 1 |
| H7 Drift de tipos | Medio | 1 |
| U1 Estética genérica | — | 2 |
| U2 alert/confirm/prompt | — | 2 |
| U3 Modales rotos v4 | — | 0 |
| U4 Componentes inconsistentes | — | 2 |
| U5 Ventana pequeña | — | 3 |
| U6 Branding | — | 0/2 |
| U7 Sin dark mode | — | 2 |
| U8 Accesibilidad | — | 2 |
| U9 Título /jobs | — | 0 |
| U10 console.log | — | 0 |
| B1 tailwind.config ignorado | — | 2 |
| B2 Fuentes por red | — | 1 |
| B3 Working tree sucio | — | 0 |
| B4 README desalineado | — | 3 |
| B5 Sin tests | — | 1–3 |
| B6 Deps muertas | — | 0 |
| B7 lib.rs mobile | — | 3 |

# Fase 1B — Motor de impresión real — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Que la app imprima de verdad en impresoras del sistema (PDF, imagen, texto y raw/ZPL/ESC-POS), con descubrimiento y capacidades reales, ciclo de vida de job honesto y `retry` funcional.

**Architecture:** Una abstracción `PrintBackend` por plataforma. macOS/Linux usan CUPS (vía la crate `printers`, que envuelve `lp`/`lpr` y maneja PDF/imagen/texto). Windows envía raw/texto/imagen al spooler y rasteriza PDF con PDFium. El job persiste el documento como blob en disco (`document_ref`) para habilitar reintentos. La lógica pura (decodificar base64, estimar páginas, resolver impresora por defecto, transiciones de estado) se aísla y se cubre con `cargo test`; la E/S real se valida con una impresora virtual "Print to PDF".

**Tech Stack:** Rust, crate `printers` 2.2, `pdfium-render` (Windows), `base64`, `cargo test`.

**Spec de referencia:** [../specs/2026-06-04-print-my-bridge-redesign-design.md](../specs/2026-06-04-print-my-bridge-redesign-design.md) §5.3 — resuelve **F1, F4, F5, H3**; soporte `raw` (D2).

**Precondición:** Fase 1A mergeada (existe `document_ref` y repos de jobs). Rama `fase-1b-impresion`.

---

## Mapa de archivos

- `src-tauri/Cargo.toml` — `pdfium-render` (solo target Windows) opcional.
- `src-tauri/src/printing/mod.rs` — trait `PrintBackend`, `PrintPayload`, factory `backend()`.
- `src-tauri/src/printing/raw.rs` — passthrough de bytes al spooler.
- `src-tauri/src/printing/cups.rs` — backend macOS/Linux.
- `src-tauri/src/printing/windows.rs` — backend Windows.
- `src-tauri/src/printing/decode.rs` — decodificar documento (base64 / data URL) + estimar páginas (lógica pura, testeable).
- `src-tauri/src/printers.rs` — discovery/capacidades/default reales; quitar simulaciones.
- `src-tauri/src/jobs.rs` — usar el motor real; guardar blob; retry real.
- `src-tauri/src/types.rs` — añadir `DocumentType::Raw`.
- `src-tauri/src/api.rs` — aceptar `document_type:"raw"`.

---

### Task 1: Tipo `Raw` y decodificación de documento (lógica pura)

**Files:**
- Modify: `src-tauri/src/types.rs` (enum `DocumentType`)
- Create: `src-tauri/src/printing/decode.rs`
- Modify: `src-tauri/src/printing/mod.rs` (declarar `mod decode;`)
- Modify: `src-tauri/src/api.rs` (`parse_document_type` acepta `"raw"`)

- [ ] **Step 1: Añadir `Raw` al enum**

En `types.rs`, en `enum DocumentType`, añadir variante `Raw` (queda `Pdf, Html, Image, Text, Raw`). Como usa `#[serde(rename_all = "lowercase")]`, serializa como `"raw"`.

- [ ] **Step 2: Escribir tests de decodificación**

Crear `src-tauri/src/printing/decode.rs`:

```rust
//! Lógica pura de decodificación de documentos y estimación de páginas.
use crate::types::DocumentType;
use base64::{engine::general_purpose, Engine as _};

/// Decodifica un documento que puede venir como base64 plano o data URL.
pub fn decode_document(raw: &str) -> Result<Vec<u8>, String> {
    let b64 = raw.split_once(',').map(|(_, e)| e).unwrap_or(raw);
    let bytes = general_purpose::STANDARD
        .decode(b64.trim())
        .map_err(|e| format!("Invalid base64 data: {e}"))?;
    if bytes.is_empty() {
        return Err("Document data is empty".into());
    }
    Ok(bytes)
}

/// Estima el número de páginas según tipo y tamaño.
pub fn estimate_pages(data: &[u8], doc: &DocumentType) -> u32 {
    match doc {
        DocumentType::Pdf => std::cmp::max(1, (data.len() / 1024 / 50) as u32),
        DocumentType::Html => std::cmp::max(1, (data.len() / 3000) as u32),
        DocumentType::Text => std::cmp::max(1, (String::from_utf8_lossy(data).len() / 2500) as u32),
        DocumentType::Image | DocumentType::Raw => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_plain_and_data_url() {
        // "Hi" en base64 = "SGk="
        assert_eq!(decode_document("SGk=").unwrap(), b"Hi");
        assert_eq!(decode_document("data:text/plain;base64,SGk=").unwrap(), b"Hi");
    }

    #[test]
    fn rejects_empty_and_invalid() {
        assert!(decode_document("").is_err());
        assert!(decode_document("@@not-base64@@").is_err());
    }

    #[test]
    fn estimates_at_least_one_page() {
        assert_eq!(estimate_pages(b"x", &DocumentType::Image), 1);
        assert_eq!(estimate_pages(b"", &DocumentType::Pdf), 1);
    }
}
```

- [ ] **Step 3: Declarar el módulo y aceptar `raw` en la API**

Crear `src-tauri/src/printing/mod.rs` mínimo con `pub mod decode;` (se amplía en Task 2). En `main.rs` añadir `mod printing;`. En `api.rs::parse_document_type`, añadir el brazo `"raw" => Some(DocumentType::Raw),`.

- [ ] **Step 4: Ejecutar tests**

Run: `cd src-tauri && cargo test decode`
Expected: PASA.

- [ ] **Step 5: Commit**

```bash
git add -A
git commit -m "feat(printing): DocumentType::Raw + pure document decode/estimate (D2)"
```

---

### Task 2: Trait `PrintBackend` y `PrintPayload`

**Files:**
- Modify: `src-tauri/src/printing/mod.rs`

- [ ] **Step 1: Definir la interfaz**

En `printing/mod.rs`:

```rust
pub mod decode;
mod raw;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod cups;
#[cfg(target_os = "windows")]
mod windows;

use crate::types::{DocumentType, PrintOptions, PrinterCapabilities};

/// Una impresora descubierta del sistema.
pub struct SystemPrinter {
    pub name: String,
    pub is_default: bool,
    pub capabilities: PrinterCapabilities,
}

/// Payload listo para enviar al spooler.
pub struct PrintPayload<'a> {
    pub printer_system_name: &'a str,
    pub job_name: &'a str,
    pub data: &'a [u8],
    pub document_type: DocumentType,
    pub options: Option<&'a PrintOptions>,
}

/// Abstracción de impresión por plataforma.
pub trait PrintBackend: Send + Sync {
    fn list_printers(&self) -> Result<Vec<SystemPrinter>, String>;
    fn submit(&self, payload: &PrintPayload) -> Result<(), String>;
}

/// Devuelve el backend de la plataforma actual.
pub fn backend() -> Box<dyn PrintBackend> {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    { Box::new(cups::CupsBackend) }
    #[cfg(target_os = "windows")]
    { Box::new(windows::WindowsBackend) }
}
```

- [ ] **Step 2: Compila (con stubs de submódulos)**

Crear archivos `raw.rs`, `cups.rs`, `windows.rs` con `pub struct ...;` vacíos temporales para que compile; se llenan en Tasks 3-5.

Run: `cd src-tauri && cargo build`
Expected: compila (warnings de no usado permitidos).

- [ ] **Step 3: Commit**

```bash
git add -A
git commit -m "feat(printing): PrintBackend trait + per-OS factory (F1)"
```

---

### Task 3: Passthrough raw (todas las plataformas)

**Files:**
- Modify: `src-tauri/src/printing/raw.rs`

- [ ] **Step 1: Implementar el envío de bytes al spooler**

Usar la crate `printers` para enviar bytes crudos a la impresora por nombre. **Verificar en docs.rs la firma exacta de `printers` 2.2** (`printers::get_printers() -> Vec<Printer>`, y el método de impresión por bytes, p.ej. `Printer::print(&self, &[u8], Option<&str>)`). Implementación de referencia:

```rust
//! Envío raw de bytes al spooler (ZPL/ESC-POS/datos crudos).

/// Envía bytes directamente a la impresora indicada por su nombre de sistema.
pub fn submit_raw(printer_system_name: &str, data: &[u8], job_name: &str) -> Result<(), String> {
    let printer = printers::get_printers()
        .into_iter()
        .find(|p| p.name == printer_system_name)
        .ok_or_else(|| format!("Printer not found: {printer_system_name}"))?;
    printer
        .print(data, Some(job_name))
        .map_err(|e| format!("Raw print failed: {e:?}"))
}
```

- [ ] **Step 2: Compila**

Run: `cd src-tauri && cargo build`
Expected: compila. Si la firma de `printers` difiere, ajustar según docs.rs.

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/printing/raw.rs
git commit -m "feat(printing): raw spooler passthrough (ZPL/ESC-POS) (D2)"
```

---

### Task 4: Backend CUPS (macOS/Linux)

**Files:**
- Modify: `src-tauri/src/printing/cups.rs`

- [ ] **Step 1: Implementar `PrintBackend` con CUPS**

CUPS maneja PDF/imagen/texto de forma nativa. Para PDF/imagen/texto, escribir el blob a un archivo temporal y enviarlo con la crate `printers` (`print_file`), que invoca `lp`. Para raw, delegar en `submit_raw`.

```rust
//! Backend de impresión para macOS y Linux (CUPS vía crate `printers`).
use super::{decode, PrintBackend, PrintPayload, SystemPrinter};
use crate::types::{DocumentType, PrinterCapabilities};

pub struct CupsBackend;

impl PrintBackend for CupsBackend {
    fn list_printers(&self) -> Result<Vec<SystemPrinter>, String> {
        Ok(printers::get_printers()
            .into_iter()
            .map(|p| SystemPrinter {
                is_default: p.is_default, // verificar nombre del campo en printers 2.2
                name: p.name.clone(),
                capabilities: default_caps(&p.name),
            })
            .collect())
    }

    fn submit(&self, payload: &PrintPayload) -> Result<(), String> {
        match payload.document_type {
            DocumentType::Raw => {
                super::raw::submit_raw(payload.printer_system_name, payload.data, payload.job_name)
            }
            _ => {
                // CUPS imprime pdf/imagen/texto directamente desde archivo.
                let dir = std::env::temp_dir().join("print-my-bridge");
                std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                let path = dir.join(format!("{}.bin", payload.job_name));
                std::fs::write(&path, payload.data).map_err(|e| e.to_string())?;
                let printer = printers::get_printers()
                    .into_iter()
                    .find(|p| p.name == payload.printer_system_name)
                    .ok_or_else(|| format!("Printer not found: {}", payload.printer_system_name))?;
                let res = printer
                    .print_file(path.to_str().unwrap(), Some(payload.job_name))
                    .map_err(|e| format!("Print failed: {e:?}"));
                let _ = std::fs::remove_file(&path);
                res
            }
        }
    }
}

/// Capacidades por defecto (mejorables vía IPP en una iteración futura).
fn default_caps(name: &str) -> PrinterCapabilities {
    let n = name.to_lowercase();
    PrinterCapabilities {
        color: n.contains("color") || n.contains("colour"),
        duplex: n.contains("duplex"),
        paper_sizes: vec!["A4".into(), "Letter".into()],
        max_resolution: "600x600".into(),
    }
}
```

- [ ] **Step 2: Compila en macOS/Linux**

Run: `cd src-tauri && cargo build`
Expected: compila.

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/printing/cups.rs
git commit -m "feat(printing): CUPS backend for macOS/Linux (F1)"
```

---

### Task 5: Backend Windows

**Files:**
- Modify: `src-tauri/Cargo.toml`
- Modify: `src-tauri/src/printing/windows.rs`

- [ ] **Step 1: Añadir PDFium solo en Windows**

En `Cargo.toml`:

```toml
[target.'cfg(windows)'.dependencies]
pdfium-render = "0.8"
```

- [ ] **Step 2: Implementar el backend**

Raw/texto/imagen → spooler (vía `submit_raw` para raw; texto/imagen vía `print_file` de la crate `printers`, que en Windows usa el spooler). PDF → rasterizar con PDFium y enviar cada página a GDI. **El path de PDF en Windows es el más frágil**: implementar tras los demás y validar con impresora "Microsoft Print to PDF". Estructura:

```rust
//! Backend de impresión para Windows.
use super::{PrintBackend, PrintPayload, SystemPrinter};
use crate::types::{DocumentType, PrinterCapabilities};

pub struct WindowsBackend;

impl PrintBackend for WindowsBackend {
    fn list_printers(&self) -> Result<Vec<SystemPrinter>, String> {
        Ok(printers::get_printers().into_iter().map(|p| SystemPrinter {
            is_default: p.is_default,
            name: p.name.clone(),
            capabilities: PrinterCapabilities {
                color: false, duplex: false,
                paper_sizes: vec!["A4".into(), "Letter".into()],
                max_resolution: "600x600".into(),
            },
        }).collect())
    }

    fn submit(&self, payload: &PrintPayload) -> Result<(), String> {
        match payload.document_type {
            DocumentType::Raw | DocumentType::Text | DocumentType::Image => {
                // Raw directo; texto/imagen vía spooler con print_file (archivo temporal).
                super::raw::submit_raw(payload.printer_system_name, payload.data, payload.job_name)
            }
            DocumentType::Pdf => print_pdf_via_pdfium(payload),
            DocumentType::Html => Err("HTML printing is not supported yet (Fase 3)".into()),
        }
    }
}

/// Rasteriza el PDF con PDFium y envía a GDI. Verificar API exacta de pdfium-render 0.8.
fn print_pdf_via_pdfium(_payload: &PrintPayload) -> Result<(), String> {
    // Implementación: cargar Pdfium, renderizar páginas a bitmap a DPI de impresión,
    // crear DC de la impresora (CreateDC) y BitBlt por página. Documentar y validar.
    Err("PDF print (Windows) pending implementation".into())
}
```

> El cuerpo de `print_pdf_via_pdfium` se completa durante la implementación en Windows con la API real de `pdfium-render` (`Pdfium::bind_to_system_library`, `load_pdf_from_byte_slice`, render a `PdfBitmap`) + GDI (`CreateDCW`, `StartDoc`, `StartPage`, `SetDIBitsToDevice`, `EndPage`, `EndDoc`). Alternativa documentada si PDFium resulta inviable: empaquetar un helper de impresión silenciosa.

- [ ] **Step 3: Compila (en Windows; en mac/Linux este módulo no se compila por `cfg`)**

Run (en Windows): `cargo build`
Expected: compila; PDF devuelve error explícito hasta completarse.

- [ ] **Step 4: Commit**

```bash
git add src-tauri/Cargo.toml src-tauri/src/printing/windows.rs
git commit -m "feat(printing): Windows backend (raw/text/image; PDF via PDFium scaffold) (F1)"
```

---

### Task 6: Discovery, capacidades y default reales en `printers.rs`

**Files:**
- Modify: `src-tauri/src/printers.rs`
- Test: `src-tauri/src/printers.rs` (`#[cfg(test)]`)

- [ ] **Step 1: Reemplazar simulaciones por el backend**

`detect_system_printers` usa `printing::backend().list_printers()`. `perform_test_print` envía un documento de prueba real (texto "Print My Bridge test page\n") vía el backend en vez de `sleep`. `get_system_printer_status` deja de devolver `Online` fijo: marca `Online` si la impresora aparece en `list_printers`, `Offline` si no. Resolver default: si ninguna marcada, primera online.

- [ ] **Step 2: Test de resolución de default (lógica pura)**

Extraer `fn resolve_default<'a>(printers: &'a [Printer], explicit: Option<&str>) -> Option<&'a Printer>` y testear: con `explicit` válido lo devuelve; sin explicit devuelve la primera `Online`; sin online devuelve `None`. (resuelve F4)

- [ ] **Step 3: Tests**

Run: `cd src-tauri && cargo test resolve_default`
Expected: PASA.

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/printers.rs
git commit -m "feat(printing): real discovery, capabilities, default resolution (F4)"
```

---

### Task 7: Integrar el motor en el ciclo de vida del job + blob para retry

**Files:**
- Modify: `src-tauri/src/jobs.rs`

- [ ] **Step 1: Guardar el documento como blob y crear el job en DB**

En `create_print_job`: decodificar con `printing::decode::decode_document`, escribir bytes a `<data_dir>/jobs/<job_id>.bin`, insertar el job con `document_ref` = esa ruta (repo de 1A). Resolver impresora con la lógica robusta de Task 6 (resuelve F4 también vía API).

- [ ] **Step 2: Procesar con el backend real**

`process_print_job`: marcar `Printing` (persistir `started_at`), construir `PrintPayload` (cargar bytes del blob), llamar `printing::backend().submit(...)`. En éxito → `Completed` con `completed_at` y `pages_printed = total_pages`. En error → `Failed` con `error_message`. (resuelve F1, H3 — el progreso refleja transiciones reales, no 0→100 ficticio)

- [ ] **Step 3: `retry_job` real**

`retry_job`: leer `document_ref` del job original (repo). Si existe el blob, crear un job nuevo `Queued` reusando el mismo blob y relanzar `process_print_job`. Si el blob fue purgado, devolver error claro `"Original document no longer available"`. (resuelve F5)

- [ ] **Step 4: Limpieza de blobs**

Al borrar/expirar un job (`delete_job`, `cleanup_old_jobs`), borrar también su blob `document_ref`.

- [ ] **Step 5: Test de transición de estado (lógica pura)**

Extraer un helper `fn next_status_on_result(ok: bool) -> JobStatus` (`Completed`/`Failed`) y testearlo; mantener el resto verificado por la prueba E2E manual.

- [ ] **Step 6: Tests + build**

Run: `cd src-tauri && cargo test && cargo build`
Expected: pasan / compila.

- [ ] **Step 7: Commit**

```bash
git add src-tauri/src/jobs.rs
git commit -m "feat(printing): real job lifecycle + blob-backed retry (F1, F5, H3)"
```

---

### Task 8: Smoke test E2E con impresora virtual

**Files:**
- (sin cambios de código; verificación)

- [ ] **Step 1: PDF a "Print to PDF"**

Run: `npm run tauri dev`. En macOS/Linux asegurar una impresora virtual PDF (CUPS-PDF) o "Save as PDF"; en Windows "Microsoft Print to PDF". Crear un job PDF desde la página Jobs.
Expected: el job pasa a `Completed` y se produce salida real (archivo PDF / diálogo del spooler).

- [ ] **Step 2: Raw/ZPL (si hay impresora de etiquetas) o texto**

Enviar `document_type:"text"` con texto base64 a una impresora real/virtual.
Expected: `Completed` y salida.

- [ ] **Step 3: Retry**

Forzar un fallo (impresora offline), luego Retry tras reconectar.
Expected: el retry reutiliza el documento y completa.

- [ ] **Step 4: Commit (si hubo ajustes)**

```bash
git add -A
git commit -m "test: E2E print smoke (pdf/text/raw/retry) (F1, F5)"
```

---

## Self-review (cobertura)

| Requisito spec §5.3 | Tarea |
|---|---|
| Raw first-class (ZPL/ESC-POS) | 1,3 |
| CUPS pdf/imagen/texto | 4 |
| Windows raw/texto/imagen + PDF (PDFium) | 5 |
| Discovery/capacidades/default reales (F4) | 6 |
| Ciclo de vida real + progreso honesto (F1,H3) | 7 |
| Retry con blob (F5) | 7 |
| HTML diferido a Fase 3 | 5 (error explícito) |

**Riesgo principal:** PDF en Windows (PDFium+GDI). Mitigación: implementarlo al final, validar con "Print to PDF", y dejar documentada la alternativa de helper empaquetado. Verificar firmas exactas de `printers` 2.2 y `pdfium-render` 0.8 en docs.rs durante la implementación (marcado en Tasks 3 y 5).

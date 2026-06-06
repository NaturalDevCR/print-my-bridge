//! HTML print rendering.
//!
//! Tauri 2 / WRY exposes `window.print()`, but not a cross-platform API that
//! returns PDF bytes from a hidden webview. Keep HTML printing behind this
//! renderer boundary so a future engine can feed the existing PDF pipeline.

const HTML_RENDERER_MESSAGE: &str = "HTML printing requires an HTML-to-PDF renderer. \
Tauri 2/WRY exposes window.print(), but does not expose cross-platform print-to-PDF bytes for backend print jobs. \
Enable the html-printing feature only after wiring a renderer such as a bundled Chromium/WebKit PDF exporter.";

/// Render HTML bytes into PDF bytes for the platform backends.
pub fn render_to_pdf(_html: &[u8]) -> Result<Vec<u8>, String> {
    Err(HTML_RENDERER_MESSAGE.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn reports_renderer_requirement() {
        let error = super::render_to_pdf(b"<html><body>Hello</body></html>").unwrap_err();
        assert!(error.contains("HTML-to-PDF renderer"));
    }
}

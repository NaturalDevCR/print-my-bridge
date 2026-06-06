//! Pure document decoding and page estimation helpers.

use crate::types::DocumentType;
use base64::{engine::general_purpose, Engine as _};

/// Decode a document supplied as plain base64 or a data URL.
pub fn decode_document(raw: &str) -> Result<Vec<u8>, String> {
    let b64 = raw
        .split_once(',')
        .map(|(_, encoded)| encoded)
        .unwrap_or(raw);
    let bytes = general_purpose::STANDARD
        .decode(b64.trim())
        .map_err(|e| format!("Invalid base64 data: {e}"))?;
    if bytes.is_empty() {
        return Err("Document data is empty".to_string());
    }
    Ok(bytes)
}

/// Estimate page count from document bytes and type.
pub fn estimate_pages(data: &[u8], document_type: &DocumentType) -> u32 {
    match document_type {
        DocumentType::Pdf => std::cmp::max(1, (data.len() / 1024 / 50) as u32),
        DocumentType::Html => std::cmp::max(1, (data.len() / 3000) as u32),
        DocumentType::Text => {
            std::cmp::max(1, (String::from_utf8_lossy(data).len() / 2500) as u32)
        }
        DocumentType::Image | DocumentType::Raw => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_plain_and_data_url() {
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
        assert_eq!(estimate_pages(b"^XA^XZ", &DocumentType::Raw), 1);
    }
}

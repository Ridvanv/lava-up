//! Validated attachment values: the file name, the content type detected
//! from the bytes, and the checksum.

use sha2::{Digest, Sha256};

const MAX_FILENAME_CHARS: usize = 255;

/// The name a file was uploaded with: trimmed, 1 to 255 characters, no
/// control characters and no path separators (it is only ever shown and used
/// as the download name, never as a storage path).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileName(String);

impl FileName {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let name = raw.trim();
        if !(1..=MAX_FILENAME_CHARS).contains(&name.chars().count()) {
            return Err(format!(
                "must be between 1 and {MAX_FILENAME_CHARS} characters"
            ));
        }
        if name
            .chars()
            .any(|character| character.is_control() || matches!(character, '/' | '\\'))
        {
            return Err("must not contain control characters, / or \\".into());
        }
        if matches!(name, "." | "..") {
            return Err("must be a file name".into());
        }
        Ok(Self(name.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The content type of a file, from its first bytes, never from what the
/// client claims. Only types a browser will not run as a page are returned:
/// HTML, SVG and other markup are reported as `text/plain` (if UTF-8) or
/// `application/octet-stream`.
pub fn detect_content_type(content: &[u8]) -> &'static str {
    const SIGNATURES: [(&[u8], &str); 8] = [
        (b"\x89PNG\r\n\x1a\n", "image/png"),
        (b"\xff\xd8\xff", "image/jpeg"),
        (b"GIF87a", "image/gif"),
        (b"GIF89a", "image/gif"),
        (b"%PDF-", "application/pdf"),
        (b"PK\x03\x04", "application/zip"),
        (b"\x1f\x8b", "application/gzip"),
        (b"\x00\x00\x00\x18ftypmp4", "video/mp4"),
    ];
    if content.len() >= 12 && &content[..4] == b"RIFF" && &content[8..12] == b"WEBP" {
        return "image/webp";
    }
    if let Some((_, content_type)) = SIGNATURES
        .iter()
        .find(|(signature, _)| content.starts_with(signature))
    {
        return content_type;
    }
    match std::str::from_utf8(content) {
        Ok(text) if !text.contains('\0') => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// Lowercase hex SHA-256 of the content.
pub fn sha256_hex(content: &[u8]) -> String {
    Sha256::digest(content)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_are_plain_names() {
        assert_eq!(
            FileName::parse(" report v2.pdf ").map(|name| name.0),
            Ok("report v2.pdf".into())
        );
        assert_eq!(
            FileName::parse("Übersicht.xlsx").map(|name| name.0),
            Ok("Übersicht.xlsx".into())
        );
        for invalid in ["", "  ", "../etc/passwd", "a\\b", "line\nbreak", ".."] {
            assert!(FileName::parse(invalid).is_err(), "{invalid:?}");
        }
        assert!(FileName::parse(&"x".repeat(256)).is_err());
    }

    #[test]
    fn content_types_come_from_the_bytes_and_markup_is_never_trusted() {
        assert_eq!(detect_content_type(b"\x89PNG\r\n\x1a\nrest"), "image/png");
        assert_eq!(detect_content_type(b"%PDF-1.7"), "application/pdf");
        assert_eq!(
            detect_content_type(b"RIFF\x00\x00\x00\x00WEBPVP8 "),
            "image/webp"
        );
        assert_eq!(
            detect_content_type(b"<html><script>alert(1)</script>"),
            "text/plain; charset=utf-8"
        );
        assert_eq!(
            detect_content_type(b"<svg onload=alert(1)>"),
            "text/plain; charset=utf-8"
        );
        assert_eq!(
            detect_content_type(b"\x00\x01\x02\xff"),
            "application/octet-stream"
        );
    }

    #[test]
    fn checksums_are_lowercase_sha256() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}

//! Pure parsing for GitHub webhooks: the HMAC signature and task keys in text.

use sha2::Sha256;

pub(super) fn verify_signature(secret: &str, body: &[u8], signature_header: &str) -> bool {
    use hmac::{Hmac, KeyInit, Mac};
    let Some(expected) = signature_header
        .strip_prefix("sha256=")
        .and_then(decode_hex)
    else {
        return false;
    };
    let Ok(mut mac) = <Hmac<Sha256> as KeyInit>::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(body);
    // Constant-time comparison.
    mac.verify_slice(&expected).is_ok()
}

/// Lowercase or uppercase hex to bytes; `None` for odd lengths or non-hex input.
fn decode_hex(hex: &str) -> Option<Vec<u8>> {
    if !hex.len().is_multiple_of(2) || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    hex.as_bytes()
        .chunks(2)
        .map(|pair| {
            let digits = std::str::from_utf8(pair).ok()?;
            u8::from_str_radix(digits, 16).ok()
        })
        .collect()
}

pub(super) fn extract_task_keys(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_uppercase() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_uppercase() {
                i += 1;
            }
            if i < bytes.len() && bytes[i] == b'-' {
                i += 1;
                let num_start = i;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                if i > num_start && (i - start) <= 32 {
                    let key = &text[start..i];
                    if !out.iter().any(|k: &String| k == key) {
                        out.push(key.to_owned());
                    }
                }
                continue;
            }
        }
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use hmac::{Hmac, KeyInit, Mac};
    use sha2::Sha256;

    use super::{extract_task_keys, verify_signature};

    fn sign(secret: &str, body: &[u8]) -> String {
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(body);
        let digest = mac.finalize().into_bytes();
        let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        format!("sha256={hex}")
    }

    #[test]
    fn a_correct_signature_verifies() {
        let header = sign("hook-secret", b"{}");
        assert!(verify_signature("hook-secret", b"{}", &header));
        assert!(verify_signature(
            "hook-secret",
            b"{}",
            &header.to_uppercase().replace("SHA256=", "sha256=")
        ));
    }

    #[test]
    fn wrong_secret_or_body_is_refused() {
        let header = sign("hook-secret", b"{}");
        assert!(!verify_signature("other-secret", b"{}", &header));
        assert!(!verify_signature("hook-secret", b"{\"a\":1}", &header));
    }

    /// Regression: an odd-length hex digest used to panic the handler.
    #[test]
    fn malformed_headers_are_refused_without_panicking() {
        for header in [
            "",
            "sha256=",
            "sha256=abc",
            "sha256=zz",
            "sha1=00",
            "sha256=+f",
            "sha256=é1",
        ] {
            assert!(!verify_signature("hook-secret", b"{}", header), "{header}");
        }
    }

    #[test]
    fn task_keys_are_found_once_each() {
        assert_eq!(
            extract_task_keys("Fix WEB-12 and API-3, again WEB-12; not lower-1 or WEB-"),
            vec!["WEB-12".to_owned(), "API-3".to_owned()]
        );
    }
}

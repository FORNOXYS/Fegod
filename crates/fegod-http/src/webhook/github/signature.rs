//! GitHub webhook signature verification.
//!
//! GitHub signs each delivery with HMAC-SHA256 over the raw request body, sent
//! in the `X-Hub-Signature-256` header as `sha256=<hex digest>`. This module
//! isolates that security-sensitive logic so it can be unit-tested in one place.

use hmac::{Hmac, Mac};
use sha2::Sha256;

/// Verify an `X-Hub-Signature-256` header against the request body and secret.
///
/// Returns `false` for a missing header, a missing `sha256=` prefix, malformed
/// hex, or a digest that doesn't match — anything other than a valid signature.
pub(super) fn verify_signature(body: &[u8], secret: &str, header: Option<&str>) -> bool {
    let Some(hex_sig) = header.and_then(|h| h.strip_prefix("sha256=")) else {
        return false;
    };
    let Ok(sig_bytes) = decode_hex(hex_sig) else {
        return false;
    };
    let mut mac =
        Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key size");
    mac.update(body);
    mac.verify_slice(&sig_bytes).is_ok()
}

/// Decode a lowercase/uppercase hex string into bytes. Returns `Err(())` on odd
/// length or any non-hex character.
fn decode_hex(s: &str) -> Result<Vec<u8>, ()> {
    if !s.len().is_multiple_of(2) {
        return Err(());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|_| ()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compute the `sha256=<hex>` header GitHub would send for `body`/`secret`.
    fn sign(body: &[u8], secret: &str) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(body);
        let digest = mac.finalize().into_bytes();
        let hex: String = digest.iter().map(|b| format!("{:02x}", b)).collect();
        format!("sha256={}", hex)
    }

    // ── decode_hex ──────────────────────────────────────────────────────────

    #[test]
    fn decode_hex_valid() {
        assert_eq!(decode_hex("00ff10"), Ok(vec![0x00, 0xff, 0x10]));
        assert_eq!(decode_hex(""), Ok(vec![]));
    }

    #[test]
    fn decode_hex_odd_length_fails() {
        assert_eq!(decode_hex("abc"), Err(()));
    }

    #[test]
    fn decode_hex_non_hex_fails() {
        assert_eq!(decode_hex("zz"), Err(()));
        assert_eq!(decode_hex("0g"), Err(()));
    }

    // ── verify_signature ────────────────────────────────────────────────────

    #[test]
    fn verify_signature_accepts_valid() {
        let body = b"hello world";
        let secret = "s3cr3t";
        let header = sign(body, secret);
        assert!(verify_signature(body, secret, Some(&header)));
    }

    #[test]
    fn verify_signature_rejects_wrong_secret() {
        let body = b"hello world";
        let header = sign(body, "right-secret");
        assert!(!verify_signature(body, "wrong-secret", Some(&header)));
    }

    #[test]
    fn verify_signature_rejects_tampered_body() {
        let header = sign(b"original", "s3cr3t");
        assert!(!verify_signature(b"tampered", "s3cr3t", Some(&header)));
    }

    #[test]
    fn verify_signature_rejects_missing_header() {
        assert!(!verify_signature(b"body", "s3cr3t", None));
    }

    #[test]
    fn verify_signature_rejects_missing_prefix() {
        // Valid hex, but without the required `sha256=` prefix.
        let mut mac = Hmac::<Sha256>::new_from_slice(b"s3cr3t").unwrap();
        mac.update(b"body");
        let hex: String = mac
            .finalize()
            .into_bytes()
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect();
        assert!(!verify_signature(b"body", "s3cr3t", Some(&hex)));
    }

    #[test]
    fn verify_signature_rejects_malformed_hex() {
        assert!(!verify_signature(b"body", "s3cr3t", Some("sha256=nothex")));
        assert!(!verify_signature(b"body", "s3cr3t", Some("sha256=abc"))); // odd length
    }

    #[test]
    fn verify_signature_rejects_wrong_length_digest() {
        // Well-formed hex but too short to be a SHA-256 digest.
        assert!(!verify_signature(b"body", "s3cr3t", Some("sha256=00ff")));
    }
}

//! Time-based one-time passwords (RFC 6238) as authenticator apps expect them:
//! HMAC-SHA1, 6 digits, 30-second steps, one step of clock drift either way.

use std::fmt;

use anyhow::anyhow;
use totp_rs::{Algorithm, Builder, Totp};

/// Shown in authenticator apps next to the account name.
pub const ISSUER: &str = "Lava Up";
/// 160 bits, as RFC 4226 recommends.
const SECRET_BYTES: usize = 20;

/// A raw TOTP secret. Kept encrypted at rest; `Debug` never prints it.
pub struct TotpSecret(Vec<u8>);

impl TotpSecret {
    pub fn generate() -> anyhow::Result<Self> {
        let mut bytes = vec![0u8; SECRET_BYTES];
        getrandom::fill(&mut bytes)
            .map_err(|error| anyhow!("OS random number generator failed: {error}"))?;
        Ok(Self(bytes))
    }

    /// A secret decrypted from storage.
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

impl fmt::Debug for TotpSecret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("TotpSecret(<redacted>)")
    }
}

/// What the user needs to add the account to an authenticator app.
pub struct Enrollment {
    /// Base32, for typing in by hand.
    pub secret: String,
    /// `otpauth://totp/...`; clients render it as a QR code.
    pub otpauth_uri: String,
}

pub fn enrollment(secret: &TotpSecret, account_name: &str) -> anyhow::Result<Enrollment> {
    let totp = build(secret, account_name)?;
    let otpauth_uri = totp
        .to_url()
        .map_err(|error| anyhow!("cannot build otpauth URI: {error}"))?;
    Ok(Enrollment {
        secret: totp.secret().to_base32(),
        otpauth_uri,
    })
}

/// Returns the time step `code` belongs to if it is valid at `unix_time` and newer
/// than `last_used_step`, so the same code is never accepted twice (RFC 6238 §5.2).
pub fn verify_code(
    secret: &TotpSecret,
    code: &str,
    unix_time: i64,
    last_used_step: Option<i64>,
) -> anyhow::Result<Option<i64>> {
    let Ok(time) = u64::try_from(unix_time) else {
        return Ok(None);
    };
    let Some(step) = build(secret, "")?.check(code, time) else {
        return Ok(None);
    };
    let step = i64::try_from(step)?;
    Ok(last_used_step
        .is_none_or(|last| step > last)
        .then_some(step))
}

fn build(secret: &TotpSecret, account_name: &str) -> anyhow::Result<Totp> {
    Builder::new()
        .with_algorithm(Algorithm::SHA1)
        .with_digits(6)
        .with_skew(1)
        .with_step_duration(30)
        .with_secret(secret.as_bytes())
        .with_issuer(Some(ISSUER))
        .with_account_name(account_name)
        .build()
        .map_err(|error| anyhow!("invalid TOTP parameters: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 6238 Appendix B test secret (ASCII "12345678901234567890"), SHA-1.
    fn rfc_secret() -> TotpSecret {
        TotpSecret::from_bytes(b"12345678901234567890".to_vec())
    }

    #[test]
    fn matches_the_rfc_6238_test_vectors() {
        // The RFC lists 8-digit codes; the 6-digit code is their last 6 digits.
        for (time, eight_digits) in [
            (59, "94287082"),
            (1_111_111_109, "07081804"),
            (1_234_567_890, "89005924"),
            (2_000_000_000, "69279037"),
        ] {
            let code = &eight_digits[2..];
            assert!(
                verify_code(&rfc_secret(), code, time, None)
                    .unwrap()
                    .is_some(),
                "code {code} at {time}"
            );
        }
    }

    #[test]
    fn accepts_one_step_of_drift_and_rejects_replays() {
        let secret = rfc_secret();
        let step = verify_code(&secret, "287082", 59 + 30, None).unwrap();
        assert_eq!(step, Some(1), "previous step still accepted");
        assert_eq!(verify_code(&secret, "287082", 59 + 60, None).unwrap(), None);
        assert_eq!(verify_code(&secret, "287082", 59, Some(1)).unwrap(), None);
        assert_eq!(verify_code(&secret, "000000", 59, None).unwrap(), None);
    }

    #[test]
    fn enrollment_uri_names_the_issuer_and_account() {
        let secret = TotpSecret::generate().unwrap();
        let enrollment = enrollment(&secret, "jane@example.com").unwrap();
        assert!(
            enrollment
                .otpauth_uri
                .starts_with("otpauth://totp/Lava%20Up:jane%40example.com?")
        );
        assert!(enrollment.otpauth_uri.contains("issuer=Lava%20Up"));
        assert_eq!(enrollment.secret.len(), 32, "160 bits in base32");
        assert_eq!(format!("{secret:?}"), "TotpSecret(<redacted>)");
    }
}

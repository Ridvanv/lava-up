//! Password policy (NIST SP 800-63B): length matters, composition rules don't.

use std::fmt;

pub const MIN_CHARS: usize = 12;
pub const MAX_CHARS: usize = 128;

/// A new password that satisfies the policy. `Debug` never prints the value.
pub struct Password(String);

impl Password {
    pub fn parse(raw: String) -> Result<Self, String> {
        let len = raw.chars().count();
        if len < MIN_CHARS {
            return Err(format!("must be at least {MIN_CHARS} characters"));
        }
        if len > MAX_CHARS {
            return Err(format!("must be at most {MAX_CHARS} characters"));
        }
        Ok(Self(raw))
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Password {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Password(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_length_and_redacts_debug() {
        assert!(Password::parse("short".into()).is_err());
        assert!(Password::parse("x".repeat(MAX_CHARS + 1)).is_err());
        let ok = Password::parse("long enough passphrase".into());
        assert!(ok.is_ok());
        assert_eq!(format!("{ok:?}"), "Ok(Password(<redacted>))");
    }
}

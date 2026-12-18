//! Configuration value types.

use std::{fmt, str::FromStr, time::Duration};

use base64::{Engine, engine::general_purpose::STANDARD};
use lettre::message::Mailbox;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Environment {
    Development,
    Production,
}

impl FromStr for Environment {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input.to_ascii_lowercase().as_str() {
            "development" | "dev" => Ok(Self::Development),
            "production" | "prod" => Ok(Self::Production),
            other => Err(format!(
                "expected 'development' or 'production', got '{other}'"
            )),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmtpTls {
    /// Plain connection. Only for local development (Mailpit).
    None,
    StartTls,
    Tls,
}

impl SmtpTls {
    pub fn default_port(self) -> u16 {
        match self {
            Self::None => 1025,
            Self::StartTls => 587,
            Self::Tls => 465,
        }
    }
}

impl FromStr for SmtpTls {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input.to_ascii_lowercase().as_str() {
            "none" => Ok(Self::None),
            "starttls" => Ok(Self::StartTls),
            "tls" => Ok(Self::Tls),
            other => Err(format!(
                "expected 'none', 'starttls' or 'tls', got '{other}'"
            )),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SessionConfig {
    /// Lifetime of an access session. Short: the client refreshes it.
    pub access_ttl: Duration,
    /// Lifetime of a refresh token. Slides forward on every refresh.
    pub refresh_ttl: Duration,
    /// Hard limit after login; the user must log in again after this.
    pub max_lifetime: Duration,
    /// Send cookies with the `Secure` flag (HTTPS only). Always on in production.
    pub cookie_secure: bool,
}

#[derive(Clone)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<String>,
    pub tls: SmtpTls,
    pub from: Mailbox,
}

impl fmt::Debug for SmtpConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SmtpConfig")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("username", &self.username)
            .field("password", &self.password.as_ref().map(|_| "<redacted>"))
            .field("tls", &self.tls)
            .field("from", &self.from.to_string())
            .finish()
    }
}

/// A 256-bit key for encrypting secrets at rest, given as base64 in the environment.
/// `Debug` never prints it.
#[derive(Clone)]
pub struct EncryptionKey([u8; 32]);

impl EncryptionKey {
    pub fn bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// A key read back from storage (it was validated when it was saved).
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

impl FromStr for EncryptionKey {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let bytes = STANDARD
            .decode(input)
            .map_err(|_| "expected base64 (e.g. `openssl rand -base64 32`)".to_owned())?;
        let key = <[u8; 32]>::try_from(bytes.as_slice())
            .map_err(|_| format!("expected 32 bytes, got {}", bytes.len()))?;
        Ok(Self(key))
    }
}

impl fmt::Debug for EncryptionKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("EncryptionKey(<redacted>)")
    }
}

/// A ready-to-use admin account created at startup in development, so API tools
/// (Postman, the desktop app during development) have a known login.
/// Refused in production. `Debug` never prints the password.
#[derive(Clone)]
pub struct DevAdmin {
    /// Normalized (trimmed, lowercase).
    pub email: String,
    pub password: String,
}

impl fmt::Debug for DevAdmin {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DevAdmin")
            .field("email", &self.email)
            .field("password", &"<redacted>")
            .finish()
    }
}

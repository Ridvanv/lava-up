use std::collections::HashMap;

use super::{Config, ConfigError, Environment, SmtpTls};

fn load(pairs: &[(&str, &str)]) -> Result<Config, ConfigError> {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect();
    Config::from_lookup(|key| map.get(key).cloned())
}

#[test]
fn development_defaults_apply_when_only_database_url_is_set() {
    let cfg = load(&[("DATABASE_URL", "postgres://u:p@localhost/db")]).unwrap();
    assert_eq!(cfg.environment, Environment::Development);
    assert_eq!(cfg.port, 8080);
    assert_eq!(cfg.database_max_connections, 10);
    assert!(!cfg.session.cookie_secure);
    assert_eq!(cfg.smtp.tls, SmtpTls::None);
    assert_eq!(cfg.smtp.port, 1025);
}

#[test]
fn missing_database_url_is_rejected() {
    let error = load(&[]).unwrap_err();
    assert!(
        error
            .0
            .iter()
            .any(|message| message.contains("DATABASE_URL is required"))
    );
}

#[test]
fn all_errors_are_reported_together() {
    let error = load(&[
        ("APP_ENV", "staging"),
        ("APP_PORT", "not-a-port"),
        ("DATABASE_URL", "mysql://x"),
    ])
    .unwrap_err();
    assert_eq!(error.0.len(), 3, "{error}");
}

#[test]
fn production_requires_secure_settings() {
    let error = load(&[
        ("APP_ENV", "production"),
        ("DATABASE_URL", "postgres://u:p@db/x"),
        ("COOKIE_SECURE", "false"),
        ("SMTP_TLS", "none"),
    ])
    .unwrap_err();
    let all = error.0.join("\n");
    assert!(all.contains("APP_PUBLIC_URL is required"), "{all}");
    assert!(all.contains("COOKIE_SECURE cannot be false"), "{all}");
    assert!(all.contains("SMTP_HOST is required"), "{all}");
    assert!(all.contains("SMTP_TLS cannot be 'none'"), "{all}");
    assert!(all.contains("REDIS_URL is required"), "{all}");
    assert!(
        all.contains("TWO_FACTOR_ENCRYPTION_KEY is required"),
        "{all}"
    );
}

#[test]
fn debug_output_redacts_secrets() {
    let cfg = load(&[
        (
            "DATABASE_URL",
            "postgres://u:database-password@localhost/db",
        ),
        ("SMTP_PASSWORD", "smtp-password"),
        ("STORAGE_SECRET_ACCESS_KEY", "storage-secret-key"),
    ])
    .unwrap();
    let debug = format!("{cfg:?}");
    for value in ["database-password", "smtp-password", "storage-secret-key"] {
        assert!(!debug.contains(value), "{value} leaked: {debug}");
    }
}

#[test]
fn redis_url_defaults_in_development_and_is_validated() {
    let config = load(&[("DATABASE_URL", "postgres://u:p@localhost/db")]).unwrap();
    assert_eq!(config.redis_url, "redis://localhost:6379");
    assert!(
        !format!("{config:?}").contains("redis://"),
        "redacted in logs"
    );

    let error = load(&[
        ("DATABASE_URL", "postgres://u:p@localhost/db"),
        ("REDIS_URL", "http://cache"),
    ])
    .unwrap_err();
    assert!(error.0.iter().any(|message| message.contains("REDIS_URL")));
}

#[test]
fn two_factor_key_must_be_32_bytes_of_base64_and_is_redacted() {
    let base = ("DATABASE_URL", "postgres://u:p@localhost/db");
    for invalid in ["not base64!", "c2hvcnQ="] {
        let error = load(&[base, ("TWO_FACTOR_ENCRYPTION_KEY", invalid)]).unwrap_err();
        assert!(
            error
                .0
                .iter()
                .any(|message| message.starts_with("TWO_FACTOR_ENCRYPTION_KEY:")),
            "{error}"
        );
    }
    let key = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=";
    let config = load(&[base, ("TWO_FACTOR_ENCRYPTION_KEY", key)]).unwrap();
    assert_eq!(config.two_factor_key.bytes()[31], 31);
    assert!(format!("{config:?}").contains("EncryptionKey(<redacted>)"));
}

#[test]
fn dev_admin_needs_both_values_and_is_refused_in_production() {
    let base = ("DATABASE_URL", "postgres://u:p@localhost/db");
    let config = load(&[
        base,
        ("DEV_ADMIN_EMAIL", " Admin@LavaUp.local "),
        ("DEV_ADMIN_PASSWORD", "development admin password"),
    ])
    .unwrap();
    let admin = config.dev_admin.unwrap();
    assert_eq!(admin.email, "admin@lavaup.local");
    assert!(!format!("{admin:?}").contains("development admin password"));

    let half = load(&[base, ("DEV_ADMIN_EMAIL", "admin@lavaup.local")]).unwrap_err();
    assert!(
        half.0
            .iter()
            .any(|message| message.contains("must be set together"))
    );
    let short = load(&[
        base,
        ("DEV_ADMIN_EMAIL", "admin@lavaup.local"),
        ("DEV_ADMIN_PASSWORD", "short"),
    ])
    .unwrap_err();
    assert!(
        short
            .0
            .iter()
            .any(|message| message.starts_with("DEV_ADMIN_PASSWORD"))
    );

    let production = load(&[
        ("APP_ENV", "production"),
        base,
        ("DEV_ADMIN_EMAIL", "admin@lavaup.local"),
        ("DEV_ADMIN_PASSWORD", "development admin password"),
    ])
    .unwrap_err();
    assert!(
        production
            .0
            .iter()
            .any(|message| message.contains("not allowed in production"))
    );
}

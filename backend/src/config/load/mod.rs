//! Reading and validating configuration values.

use std::net::IpAddr;

use super::{
    Config, ConfigError, EncryptionKey, Environment, reader::Reader, storage::load_storage,
};

mod extra;
mod extra_push;
use extra::{load_dev_admin, load_github, load_onedrive_backup, load_session, load_smtp};
use extra_push::load_push;

const DEV_TWO_FACTOR_KEY: &str = "bGF2YS11cC1kZXZlbG9wbWVudC1vbmx5LTJmYS1rZXk=";

pub(super) fn load(lookup: impl Fn(&str) -> Option<String>) -> Result<Config, ConfigError> {
    let mut reader = Reader::new(lookup);
    let environment = reader.parse_or("APP_ENV", Environment::Development);
    let production = environment == Environment::Production;
    let host = reader.parse_or("APP_HOST", IpAddr::from([0, 0, 0, 0]));
    let port = reader.parse_or("APP_PORT", 8080u16);
    let database_url = reader.raw("DATABASE_URL").unwrap_or_default();
    reader.check(!database_url.is_empty(), "DATABASE_URL is required");
    reader.check(
        database_url.is_empty()
            || database_url.starts_with("postgres://")
            || database_url.starts_with("postgresql://"),
        "DATABASE_URL must start with postgres:// or postgresql://",
    );
    let database_max_connections = reader.parse_or("DATABASE_MAX_CONNECTIONS", 10u32);
    reader.check(
        database_max_connections > 0,
        "DATABASE_MAX_CONNECTIONS must be at least 1",
    );
    let redis_url =
        reader.required_in_production("REDIS_URL", production, "redis://localhost:6379");
    reader.check(
        redis_url.is_empty() || redis_url.starts_with("redis://"),
        "REDIS_URL must start with redis://",
    );
    let public_url = reader
        .required_in_production("APP_PUBLIC_URL", production, "http://localhost:3000")
        .trim_end_matches('/')
        .to_owned();
    reader.check(
        public_url.is_empty()
            || public_url.starts_with("http://")
            || public_url.starts_with("https://"),
        "APP_PUBLIC_URL must start with http:// or https://",
    );
    let trust_proxy = reader.parse_or("TRUST_PROXY", false);
    let session = load_session(&mut reader, production);
    let smtp = load_smtp(&mut reader, production);
    let two_factor_key_text =
        reader.required_in_production("TWO_FACTOR_ENCRYPTION_KEY", production, DEV_TWO_FACTOR_KEY);
    let two_factor_key = two_factor_key_text
        .parse::<EncryptionKey>()
        .map_err(|parse_error| {
            if !two_factor_key_text.is_empty() {
                reader
                    .errors
                    .push(format!("TWO_FACTOR_ENCRYPTION_KEY: {parse_error}"));
            }
        });
    let dev_admin = load_dev_admin(&mut reader, production);
    let (storage, attachments) = load_storage(&mut reader, production);
    let github = load_github(&mut reader);
    let onedrive_backup = load_onedrive_backup(&mut reader);
    let push = load_push(&mut reader);
    let (true, Ok(two_factor_key)) = (reader.errors.is_empty(), two_factor_key) else {
        return Err(ConfigError(reader.errors));
    };
    Ok(Config {
        environment,
        host,
        port,
        database_url,
        database_max_connections,
        redis_url,
        public_url,
        trust_proxy,
        session,
        smtp,
        two_factor_key,
        dev_admin,
        storage,
        attachments,
        github,
        onedrive_backup,
        push,
    })
}

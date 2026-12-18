use super::super::{
    DevAdmin, EncryptionKey, GitHubConfig, OneDriveBackupConfig, SessionConfig, SmtpConfig, SmtpTls,
};
use super::Reader;
use crate::{auth::password::Password, users::values::Email};
use lettre::message::Mailbox;

const DEFAULT_FROM: &str = "Lava Up <no-reply@lavaup.local>";
const SECONDS_PER_MINUTE: u64 = 60;
const SECONDS_PER_DAY: u64 = 24 * 3600;

pub(super) fn load_session<F: Fn(&str) -> Option<String>>(
    reader: &mut Reader<F>,
    production: bool,
) -> SessionConfig {
    let access_minutes = reader.parse_or("SESSION_ACCESS_TTL_MINUTES", 15u64);
    let refresh_days = reader.parse_or("SESSION_REFRESH_TTL_DAYS", 7u64);
    let max_lifetime_days = reader.parse_or("SESSION_MAX_LIFETIME_DAYS", 30u64);
    reader.check(
        access_minutes > 0 && refresh_days > 0 && max_lifetime_days > 0,
        "session lifetimes must be greater than zero",
    );
    reader.check(
        access_minutes * SECONDS_PER_MINUTE <= refresh_days * SECONDS_PER_DAY,
        "SESSION_ACCESS_TTL_MINUTES cannot exceed SESSION_REFRESH_TTL_DAYS",
    );
    reader.check(
        refresh_days <= max_lifetime_days,
        "SESSION_REFRESH_TTL_DAYS cannot exceed SESSION_MAX_LIFETIME_DAYS",
    );
    let cookie_secure = reader.parse_or("COOKIE_SECURE", production);
    reader.check(
        !production || cookie_secure,
        "COOKIE_SECURE cannot be false in production",
    );
    SessionConfig {
        access_ttl: std::time::Duration::from_secs(access_minutes * SECONDS_PER_MINUTE),
        refresh_ttl: std::time::Duration::from_secs(refresh_days * SECONDS_PER_DAY),
        max_lifetime: std::time::Duration::from_secs(max_lifetime_days * SECONDS_PER_DAY),
        cookie_secure,
    }
}

pub(super) fn load_smtp<F: Fn(&str) -> Option<String>>(
    reader: &mut Reader<F>,
    production: bool,
) -> SmtpConfig {
    let host = reader.required_in_production("SMTP_HOST", production, "localhost");
    let default_tls = if production {
        SmtpTls::StartTls
    } else {
        SmtpTls::None
    };
    let tls = reader.parse_or("SMTP_TLS", default_tls);
    reader.check(
        !production || tls != SmtpTls::None,
        "SMTP_TLS cannot be 'none' in production",
    );
    let port = reader.parse_or("SMTP_PORT", tls.default_port());
    let default_from: Mailbox = DEFAULT_FROM
        .parse()
        .unwrap_or_else(|_parse_error| unreachable!("default sender address is valid"));
    let from = reader.parse_or("EMAIL_FROM", default_from);

    SmtpConfig {
        host,
        port,
        username: reader.raw("SMTP_USERNAME"),
        password: reader.raw("SMTP_PASSWORD"),
        tls,
        from,
    }
}

/// `DEV_ADMIN_EMAIL` + `DEV_ADMIN_PASSWORD`: both or neither, development only.
pub(super) fn load_dev_admin<F: Fn(&str) -> Option<String>>(
    reader: &mut Reader<F>,
    production: bool,
) -> Option<DevAdmin> {
    let (email, password) = match (
        reader.raw("DEV_ADMIN_EMAIL"),
        reader.raw("DEV_ADMIN_PASSWORD"),
    ) {
        (None, None) => return None,
        (Some(email), Some(password)) => (email, password),
        _ => {
            reader.check(
                false,
                "DEV_ADMIN_EMAIL and DEV_ADMIN_PASSWORD must be set together",
            );
            return None;
        }
    };
    if production {
        reader.check(
            false,
            "DEV_ADMIN_EMAIL/DEV_ADMIN_PASSWORD are not allowed in production",
        );
        return None;
    }
    let email = Email::parse(&email)
        .map_err(|message| reader.check(false, &format!("DEV_ADMIN_EMAIL {message}")))
        .ok()?;
    Password::parse(password.clone())
        .map_err(|message| reader.check(false, &format!("DEV_ADMIN_PASSWORD {message}")))
        .ok()?;
    Some(DevAdmin {
        email: email.into_inner(),
        password,
    })
}

pub(super) fn load_github<F: Fn(&str) -> Option<String>>(r: &mut Reader<F>) -> GitHubConfig {
    let (token, webhook_secret, default_owner, default_repo) = (
        r.raw("GITHUB_TOKEN"),
        r.raw("GITHUB_WEBHOOK_SECRET"),
        r.raw("GITHUB_DEFAULT_OWNER"),
        r.raw("GITHUB_DEFAULT_REPO"),
    );
    if default_repo.is_some() && default_owner.is_none() {
        r.check(
            false,
            "GITHUB_DEFAULT_OWNER is required when GITHUB_DEFAULT_REPO is set",
        );
    }
    GitHubConfig {
        token,
        webhook_secret,
        default_owner,
        default_repo,
    }
}
pub(super) fn load_onedrive_backup<F: Fn(&str) -> Option<String>>(
    r: &mut Reader<F>,
) -> OneDriveBackupConfig {
    let (access_token, folder, key_text) = (
        r.raw("ONEDRIVE_ACCESS_TOKEN"),
        r.raw("ONEDRIVE_BACKUP_FOLDER"),
        r.raw("ONEDRIVE_BACKUP_ENCRYPTION_KEY"),
    );
    let interval_hours = r.parse_or("ONEDRIVE_BACKUP_INTERVAL_HOURS", 24u64);
    let any = access_token.is_some()
        || folder.is_some()
        || key_text.is_some()
        || r.raw("ONEDRIVE_BACKUP_INTERVAL_HOURS").is_some();
    let encryption_key = key_text.as_deref().and_then(|raw| {
        raw.parse::<EncryptionKey>()
            .map_err(|e| {
                r.errors
                    .push(format!("ONEDRIVE_BACKUP_ENCRYPTION_KEY: {e}"))
            })
            .ok()
    });
    if any {
        for (ok, msg) in [
            (
                access_token.is_some(),
                "ONEDRIVE_ACCESS_TOKEN is required when OneDrive backup is configured",
            ),
            (
                folder.is_some(),
                "ONEDRIVE_BACKUP_FOLDER is required when OneDrive backup is configured",
            ),
            (
                key_text.is_some(),
                "ONEDRIVE_BACKUP_ENCRYPTION_KEY is required when OneDrive backup is configured",
            ),
        ] {
            r.check(ok, msg);
        }
    }
    OneDriveBackupConfig {
        access_token,
        folder: folder.unwrap_or_default(),
        encryption_key,
        interval_hours,
    }
}

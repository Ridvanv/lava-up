//! Building the encrypted backup archive: database dump plus attachment contents.

use std::{path::Path, process::Stdio, sync::Arc};

use ring::{
    aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey},
    rand::{SecureRandom, SystemRandom},
};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    config::EncryptionKey,
    error::{AppError, AppResult},
    infra::storage::FileStore,
};

/// `pg_dump --format=custom` of the database. The password goes through
/// `PGPASSWORD`, never the command line, so it does not show up in `ps`.
pub(super) async fn pg_dump(database_url: &str) -> AppResult<Vec<u8>> {
    let mut url = reqwest::Url::parse(database_url).map_err(|_| {
        tracing::error!("pg_dump: DATABASE_URL is not a URL");
        AppError::ServiceUnavailable
    })?;
    let password = url.password().map(str::to_owned);
    if url.set_password(None).is_err() {
        return Err(AppError::ServiceUnavailable);
    }
    let mut command = tokio::process::Command::new("pg_dump");
    command
        .arg("--format=custom")
        .arg("--no-owner")
        .arg("--no-privileges")
        .arg(format!("--dbname={url}"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(password) = password {
        let decoded = percent_decode(&password);
        command.env("PGPASSWORD", decoded);
    }
    let output = command.output().await.map_err(|error| {
        tracing::error!(error = %error, "pg_dump failed to start");
        AppError::ServiceUnavailable
    })?;
    if !output.status.success() {
        tracing::error!(stderr = %String::from_utf8_lossy(&output.stderr), "pg_dump failed");
        return Err(AppError::ServiceUnavailable);
    }
    Ok(output.stdout)
}

/// A `.tar.gz` holding `db.dump`, `attachments/manifest.json` and every
/// attachment. Built in a private temporary directory that is always removed.
pub(super) async fn build_archive(
    db_dump: &[u8],
    manifest: &[(String, String)],
    files: &Arc<dyn FileStore>,
) -> AppResult<Vec<u8>> {
    let directory = std::env::temp_dir().join(format!("lavaup-backup-{}", Uuid::now_v7()));
    let result = write_archive(&directory, db_dump, manifest, files).await;
    if let Err(error) = tokio::fs::remove_dir_all(&directory).await {
        tracing::warn!(error = %error, "backup temporary directory not removed");
    }
    result
}

async fn write_archive(
    directory: &Path,
    db_dump: &[u8],
    manifest: &[(String, String)],
    files: &Arc<dyn FileStore>,
) -> AppResult<Vec<u8>> {
    let unavailable = |error: std::io::Error| {
        tracing::error!(error = %error, "backup archive write failed");
        AppError::ServiceUnavailable
    };
    tokio::fs::create_dir_all(directory.join("attachments"))
        .await
        .map_err(unavailable)?;
    tokio::fs::write(directory.join("db.dump"), db_dump)
        .await
        .map_err(unavailable)?;
    let entries: Vec<_> = manifest
        .iter()
        .map(|(key, name)| serde_json::json!({"storage_key": key, "file_name": name}))
        .collect();
    let manifest_json = serde_json::to_vec(&entries).map_err(|_| AppError::ServiceUnavailable)?;
    tokio::fs::write(directory.join("attachments/manifest.json"), manifest_json)
        .await
        .map_err(unavailable)?;
    for (key, _) in manifest {
        let contents = files.get(key).await.map_err(|error| {
            tracing::error!(error = %error, "backup read object failed");
            AppError::ServiceUnavailable
        })?;
        if let Some(bytes) = contents {
            let safe_name = key.replace(['/', '\\'], "_");
            tokio::fs::write(directory.join("attachments").join(safe_name), bytes)
                .await
                .map_err(unavailable)?;
        }
    }
    let archive_path = directory.join("backup.tar.gz");
    let status = tokio::process::Command::new("tar")
        .arg("-czf")
        .arg(&archive_path)
        .arg("-C")
        .arg(directory)
        .arg("db.dump")
        .arg("attachments")
        .status()
        .await
        .map_err(unavailable)?;
    if !status.success() {
        return Err(AppError::ServiceUnavailable);
    }
    tokio::fs::read(&archive_path).await.map_err(unavailable)
}

/// AES-256-GCM with a random 96-bit nonce, written as `nonce || ciphertext || tag`.
pub(super) fn encrypt_archive(key: &EncryptionKey, mut plaintext: Vec<u8>) -> AppResult<Vec<u8>> {
    let unbound =
        UnboundKey::new(&AES_256_GCM, key.bytes()).map_err(|_| AppError::ServiceUnavailable)?;
    let sealing = LessSafeKey::new(unbound);
    let mut nonce_bytes = [0u8; NONCE_LEN];
    SystemRandom::new()
        .fill(&mut nonce_bytes)
        .map_err(|_| AppError::ServiceUnavailable)?;
    sealing
        .seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce_bytes),
            Aad::empty(),
            &mut plaintext,
        )
        .map_err(|_| AppError::ServiceUnavailable)?;
    let mut sealed = Vec::with_capacity(NONCE_LEN + plaintext.len());
    sealed.extend_from_slice(&nonce_bytes);
    sealed.extend_from_slice(&plaintext);
    Ok(sealed)
}

pub(super) fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Decodes `%XX` escapes in a URL userinfo component.
fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let escape = bytes.get(index + 1..index + 3).and_then(|pair| {
            std::str::from_utf8(pair)
                .ok()
                .and_then(|hex| u8::from_str_radix(hex, 16).ok())
        });
        match (bytes[index], escape) {
            (b'%', Some(byte)) => {
                decoded.push(byte);
                index += 3;
            }
            (byte, _) => {
                decoded.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

#[cfg(test)]
mod tests {
    use super::{encrypt_archive, percent_decode};
    use crate::config::EncryptionKey;

    #[test]
    fn passwords_are_percent_decoded() {
        assert_eq!(percent_decode("p%40ss%2Fword"), "p@ss/word");
        assert_eq!(percent_decode("plain%zz%"), "plain%zz%");
    }

    /// Regression: the nonce came from a UUIDv7 (mostly a timestamp).
    #[test]
    fn every_archive_gets_a_fresh_nonce() {
        let key: EncryptionKey = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="
            .parse()
            .unwrap();
        let first = encrypt_archive(&key, b"same".to_vec()).unwrap();
        let second = encrypt_archive(&key, b"same".to_vec()).unwrap();
        assert_ne!(first[..12], second[..12]);
        assert_eq!(first.len(), 12 + 4 + 16);
    }
}

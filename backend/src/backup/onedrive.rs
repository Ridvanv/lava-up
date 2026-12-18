//! Uploading the encrypted archive to OneDrive (Microsoft Graph simple upload).

use crate::error::{AppError, AppResult};

const GRAPH_DRIVE_ROOT: &str = "https://graph.microsoft.com/v1.0/me/drive/root:";

pub(super) async fn upload(
    http: &reqwest::Client,
    token: &str,
    folder: &str,
    name: &str,
    bytes: Vec<u8>,
) -> AppResult<()> {
    let folder = folder.trim().trim_matches('/');
    let path = if folder.is_empty() {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    };
    let url = format!("{GRAPH_DRIVE_ROOT}/{}:/content", percent_encode_path(&path));
    let response = http
        .put(url)
        .bearer_auth(token)
        .header(reqwest::header::CONTENT_TYPE, "application/octet-stream")
        .body(bytes)
        .send()
        .await
        .map_err(|error| {
            tracing::error!(error = %error, "onedrive upload failed");
            AppError::ServiceUnavailable
        })?;
    if !response.status().is_success() {
        tracing::error!(status = %response.status(), "onedrive upload rejected");
        return Err(AppError::ServiceUnavailable);
    }
    Ok(())
}

fn percent_encode_path(input: &str) -> String {
    let mut encoded = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                encoded.push(char::from(byte));
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::percent_encode_path;

    #[test]
    fn paths_keep_slashes_and_escape_the_rest() {
        assert_eq!(
            percent_encode_path("Backups/lava up:1"),
            "Backups/lava%20up%3A1"
        );
    }
}

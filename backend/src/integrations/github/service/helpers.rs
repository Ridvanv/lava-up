use crate::error::{AppError, AppResult};

pub fn normalize_repo_ref(
    owner: &str,
    repo: &str,
    name: &str,
) -> AppResult<(String, String, String)> {
    let owner = owner.trim();
    let repo = repo.trim();
    let name = name.trim();
    if owner.is_empty() || owner.len() > 100 {
        return Err(AppError::field("repo_owner", "must be 1-100 chars"));
    }
    if repo.is_empty() || repo.len() > 100 {
        return Err(AppError::field("repo_name", "must be 1-100 chars"));
    }
    if name.is_empty() || name.len() > 255 {
        return Err(AppError::field("ref_name", "must be 1-255 chars"));
    }
    if !owner
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(AppError::field("repo_owner", "invalid characters"));
    }
    if !repo
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        return Err(AppError::field("repo_name", "invalid characters"));
    }
    Ok((owner.to_owned(), repo.to_owned(), name.to_owned()))
}

pub fn normalize_url(url: Option<&str>) -> AppResult<Option<String>> {
    let Some(url) = url.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if !(url.starts_with("https://github.com/") || url.starts_with("https://api.github.com/")) {
        return Err(AppError::field("ref_url", "must be a GitHub https URL"));
    }
    if url.len() > 2000 {
        return Err(AppError::field("ref_url", "too long"));
    }
    Ok(Some(url.to_owned()))
}

pub fn canonical_branch_name(key: &str, title: &str, custom: Option<&str>) -> String {
    if let Some(c) = custom.map(str::trim).filter(|s| !s.is_empty()) {
        return sanitize_branch(c);
    }
    let mut slug = String::new();
    for c in title.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            slug.push(c);
        } else if (c == ' ' || c == '-' || c == '_' || c == '/') && !slug.ends_with('-') {
            slug.push('-');
        }
        if slug.len() > 40 {
            break;
        }
    }
    let slug = slug.trim_matches('-');
    let key_slug = key.to_ascii_lowercase();
    if slug.is_empty() {
        format!("task/{key_slug}")
    } else {
        format!("task/{key_slug}-{slug}")
    }
}

fn sanitize_branch(raw: &str) -> String {
    let mut out = String::new();
    for c in raw.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '/' | '-' | '_' | '.') {
            out.push(c);
        } else if c == ' ' {
            out.push('-');
        }
        if out.len() >= 120 {
            break;
        }
    }
    let out = out.trim_matches('/').trim_matches('-').to_owned();
    if out.is_empty() {
        "task/branch".into()
    } else {
        out
    }
}

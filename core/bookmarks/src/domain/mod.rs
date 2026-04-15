use chrono::Utc;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub enum FetchStatus {
    Pending,
    Fetching,
    Fetched,
    Failed,
    Paywalled,
}

impl FetchStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            FetchStatus::Pending => "pending",
            FetchStatus::Fetching => "fetching",
            FetchStatus::Fetched => "fetched",
            FetchStatus::Failed => "failed",
            FetchStatus::Paywalled => "paywalled",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "pending" => FetchStatus::Pending,
            "fetching" => FetchStatus::Fetching,
            "fetched" => FetchStatus::Fetched,
            "failed" => FetchStatus::Failed,
            "paywalled" => FetchStatus::Paywalled,
            _ => FetchStatus::Pending,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Bookmark {
    pub id: String,
    pub url: String,
    pub slug: String,
    pub title: String,
    pub excerpt: Option<String>,
    pub author: Option<String>,
    pub published_at: Option<String>,
    pub source_domain: String,
    pub saved_at: String,
    pub read_at: Option<String>,
    pub fetch_status: FetchStatus,
    pub abf_path: Option<String>,
    pub tags: Vec<String>,
    pub note: Option<String>,
}

impl Bookmark {
    pub fn new(id: String, url: String, source_domain: String) -> Self {
        Self {
            id,
            slug: slug_from_url(&url),
            url: url.clone(),
            title: url,
            excerpt: None,
            author: None,
            published_at: None,
            source_domain,
            saved_at: Utc::now().to_rfc3339(),
            read_at: None,
            fetch_status: FetchStatus::Pending,
            abf_path: None,
            tags: vec![],
            note: None,
        }
    }
}

/// Derive a human-readable slug from a URL.
/// Takes the last non-empty path segment, slugifies it, and appends a 6-char
/// hex suffix from a new UUID to prevent collisions.
fn slug_from_url(url: &str) -> String {
    let base = url::Url::parse(url)
        .ok()
        .and_then(|u| {
            u.path_segments()
                .and_then(|segs| segs.filter(|s| !s.is_empty()).last().map(str::to_string))
        })
        .unwrap_or_default();

    let slugified: String = base
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-");

    let suffix = &Uuid::new_v4().to_string().replace('-', "")[..6];

    if slugified.is_empty() {
        suffix.to_string()
    } else {
        let base_truncated: String = slugified.chars().take(50).collect();
        format!("{}-{}", base_truncated, suffix)
    }
}

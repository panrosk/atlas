use chrono::Utc;
use serde::{Deserialize, Serialize};

// ============================================================================
// Manifest structs
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbfManifest {
    pub version: String,
    pub created_at: String,
    pub source: SourceInfo,
    pub book: BookInfo,
    pub format_data: FormatData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceInfo {
    pub format: String,
    pub filename: String,
    /// SHA-256 hex digest prefixed with "sha256:"
    pub hash: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookInfo {
    pub title: String,
    pub authors: Vec<String>,
    pub language: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormatData {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub epub: Option<EpubFormatData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pdf: Option<PdfFormatData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rss: Option<RssFormatData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub web: Option<WebFormatData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpineEntry {
    pub id: String,
    /// Path inside ABF zip, e.g. "content/ch-000.md"
    pub file: String,
    pub spine_order: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpubFormatData {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<String>,
    pub epub_version: String,
    /// All content files in reading order (matches the epub spine)
    #[serde(default)]
    pub spine: Vec<SpineEntry>,
    /// Navigable entries only (from NCX/nav)
    pub toc: Vec<TocEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfFormatData {
    pub page_count: usize,
    pub toc: Vec<TocEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RssFormatData {
    pub feed_url: String,
    pub feed_title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub home_url: Option<String>,
    /// ISO 8601 timestamp of when the feed was fetched
    pub fetched_at: String,
    /// "rss2" or "atom"
    pub feed_format: String,
    pub toc: Vec<TocEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebFormatData {
    pub source_url: String,
    pub saved_at: String,
    pub fetched_at: String,
    pub source_domain: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at: Option<String>,
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub toc: Vec<TocEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TocEntry {
    pub id: String,
    pub title: String,
    /// Path inside ABF zip, e.g. "content/ch-000.md"
    pub file: String,
    pub spine_order: usize,
    /// Nesting depth in the TOC hierarchy (0 = top-level)
    #[serde(default)]
    pub depth: usize,
}

impl AbfManifest {
    pub fn new_epub(source: SourceInfo, book: BookInfo, epub_data: EpubFormatData) -> Self {
        Self {
            version: "1.0".to_string(),
            created_at: Utc::now().to_rfc3339(),
            source,
            book,
            format_data: FormatData {
                epub: Some(epub_data),
                pdf: None,
                rss: None,
                web: None,
            },
        }
    }

    pub fn new_pdf(source: SourceInfo, book: BookInfo, pdf_data: PdfFormatData) -> Self {
        Self {
            version: "1.0".to_string(),
            created_at: Utc::now().to_rfc3339(),
            source,
            book,
            format_data: FormatData {
                epub: None,
                pdf: Some(pdf_data),
                rss: None,
                web: None,
            },
        }
    }

    pub fn new_rss(source: SourceInfo, book: BookInfo, rss_data: RssFormatData) -> Self {
        Self {
            version: "1.0".to_string(),
            created_at: Utc::now().to_rfc3339(),
            source,
            book,
            format_data: FormatData {
                epub: None,
                pdf: None,
                rss: Some(rss_data),
                web: None,
            },
        }
    }

    pub fn new_web(source: SourceInfo, book: BookInfo, web_data: WebFormatData) -> Self {
        Self {
            version: "1.0".to_string(),
            created_at: Utc::now().to_rfc3339(),
            source,
            book,
            format_data: FormatData {
                epub: None,
                pdf: None,
                rss: None,
                web: Some(web_data),
            },
        }
    }
}

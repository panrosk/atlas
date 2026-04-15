use std::collections::HashMap;

use crate::markdown::ConversionError;

/// Metadata extracted from a PDF document.
#[derive(Debug, Clone, Default)]
pub struct PdfMetadata {
    /// Document title.
    pub title: Option<String>,
    /// Document author.
    pub author: Option<String>,
    /// Document subject or description.
    pub subject: Option<String>,
    /// Application that created the document.
    pub creator: Option<String>,
    /// Document creation date in ISO 8601 format.
    pub creation_date: Option<String>,
    /// Number of pages in the document.
    pub page_count: usize,
}

impl PdfMetadata {
    /// Converts the metadata to YAML frontmatter format.
    ///
    /// Returns a string like:
    /// ```yaml
    /// ---
    /// title: My Document
    /// author: John Doe
    /// pages: 10
    /// ---
    /// ```
    pub fn to_frontmatter(&self) -> String {
        let mut lines = vec!["---".to_string()];

        if let Some(title) = &self.title {
            lines.push(format!("title: {}", escape_yaml_string(title)));
        }
        if let Some(author) = &self.author {
            lines.push(format!("author: {}", escape_yaml_string(author)));
        }
        if let Some(subject) = &self.subject {
            lines.push(format!("subject: {}", escape_yaml_string(subject)));
        }
        if let Some(creator) = &self.creator {
            lines.push(format!("creator: {}", escape_yaml_string(creator)));
        }
        if let Some(date) = &self.creation_date {
            lines.push(format!("date: {}", escape_yaml_string(date)));
        }
        if self.page_count > 0 {
            lines.push(format!("pages: {}", self.page_count));
        }

        lines.push("---".to_string());
        lines.join("\n")
    }
}

fn escape_yaml_string(s: &str) -> String {
    if s.contains(':') || s.contains('#') || s.contains('"') || s.contains('\'') || s.contains('\n')
    {
        format!("\"{}\"", s.replace('"', "\\\""))
    } else if s.trim().is_empty() {
        format!("\"{}\"", s)
    } else {
        s.to_string()
    }
}

fn convert_pdf_date(date_str: &str) -> Option<String> {
    if !date_str.starts_with("D:") {
        return Some(date_str.to_string());
    }

    let digits: String = date_str[2..]
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();

    if digits.len() >= 8 {
        let year = &digits[0..4];
        let month = &digits[4..6];
        let day = &digits[6..8];

        let mut iso_date = format!("{}-{}-{}", year, month, day);

        if digits.len() >= 14 {
            let hour = &digits[8..10];
            let minute = &digits[10..12];
            let second = &digits[12..14];
            iso_date.push_str(&format!("T{}:{}:{}", hour, minute, second));
        }

        Some(iso_date)
    } else {
        Some(date_str.to_string())
    }
}

pub fn extract_metadata(bytes: &[u8]) -> Result<PdfMetadata, ConversionError> {
    let mut metadata = PdfMetadata::default();

    #[cfg(feature = "pdf-text")]
    {
        let _info = pdf_extract::extract_text_from_mem(bytes).ok();

        metadata.page_count = estimate_page_count(bytes);
    }

    #[cfg(feature = "pdf-text")]
    {
        if let Some(info_dict) = extract_info_dict(bytes) {
            metadata.title = info_dict.get("Title").and_then(|v| convert_pdf_value(v));
            metadata.author = info_dict.get("Author").and_then(|v| convert_pdf_value(v));
            metadata.subject = info_dict.get("Subject").and_then(|v| convert_pdf_value(v));
            metadata.creator = info_dict.get("Creator").and_then(|v| convert_pdf_value(v));
            metadata.creation_date = info_dict
                .get("CreationDate")
                .and_then(|v| convert_pdf_value(v))
                .and_then(|d| convert_pdf_date(&d));
        }
    }

    Ok(metadata)
}

#[cfg(feature = "pdf-text")]
fn estimate_page_count(bytes: &[u8]) -> usize {
    pdf_extract::extract_text_from_mem(bytes)
        .map(|t| {
            let count = t.matches("\x0c").count();
            if count == 0 {
                1
            } else {
                count
            }
        })
        .unwrap_or(1)
}

#[cfg(not(feature = "pdf-text"))]
fn estimate_page_count(_bytes: &[u8]) -> usize {
    1
}

#[cfg(feature = "pdf-text")]
fn extract_info_dict(_bytes: &[u8]) -> Option<HashMap<String, String>> {
    None
}

#[cfg(feature = "pdf-text")]
fn convert_pdf_value(_value: &str) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pdf_metadata_frontmatter() {
        let metadata = PdfMetadata {
            title: Some("Test Document".to_string()),
            author: Some("John Doe".to_string()),
            subject: None,
            creator: Some("Microsoft Word".to_string()),
            creation_date: Some("2024-01-15".to_string()),
            page_count: 10,
        };

        let frontmatter = metadata.to_frontmatter();
        assert!(frontmatter.starts_with("---"));
        assert!(frontmatter.contains("title: Test Document"));
        assert!(frontmatter.contains("author: John Doe"));
        assert!(frontmatter.contains("creator: Microsoft Word"));
        assert!(frontmatter.contains("date: 2024-01-15"));
        assert!(frontmatter.contains("pages: 10"));
    }

    #[test]
    fn test_convert_pdf_date() {
        assert_eq!(
            convert_pdf_date("D:20240115120000"),
            Some("2024-01-15T12:00:00".to_string())
        );
        assert_eq!(
            convert_pdf_date("D:20240115"),
            Some("2024-01-15".to_string())
        );
        assert_eq!(
            convert_pdf_date("2024-01-15"),
            Some("2024-01-15".to_string())
        );
    }

    #[test]
    fn test_escape_yaml_string() {
        assert_eq!(escape_yaml_string("simple"), "simple");
        assert_eq!(escape_yaml_string("has: colon"), "\"has: colon\"");
        assert_eq!(
            escape_yaml_string("has \"quotes\""),
            "\"has \\\"quotes\\\"\""
        );
    }
}

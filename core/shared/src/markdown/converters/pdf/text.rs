use std::collections::HashMap;

use crate::markdown::ConversionError;

/// A block of text extracted from a PDF with font metadata.
#[derive(Debug, Clone)]
pub struct TextBlock {
    /// The text content.
    pub text: String,
    /// Font size in points.
    pub font_size: f32,
    /// Whether the text appears to be bold.
    #[allow(dead_code)]
    pub is_bold: bool,
    /// Page number (1-indexed).
    pub page: u32,
    /// Y position on the page.
    #[allow(dead_code)]
    pub y_position: f32,
}

impl TextBlock {
    /// Creates a new TextBlock.
    pub fn new(text: String, font_size: f32, is_bold: bool, page: u32, y_position: f32) -> Self {
        Self {
            text,
            font_size,
            is_bold,
            page,
            y_position,
        }
    }
}

/// A block of text ready for Markdown output.
#[derive(Debug, Clone)]
pub struct MarkdownBlock {
    /// The text content.
    pub text: String,
    /// Heading level (1-3) or None for paragraph.
    pub heading_level: Option<usize>,
    /// Page number (1-indexed).
    pub page: u32,
}

/// Extracts text from digital PDFs with font metadata for heading detection.
pub struct TextExtractor;

impl TextExtractor {
    /// Creates a new TextExtractor.
    pub fn new() -> Self {
        Self
    }

    /// Extracts text blocks with font metadata from a PDF.
    pub fn extract_text_with_fonts(&self, bytes: &[u8]) -> Result<Vec<TextBlock>, ConversionError> {
        let text = pdf_extract::extract_text_from_mem(bytes)
            .map_err(|e| ConversionError::ParseError(format!("PDF extraction failed: {}", e)))?;

        let blocks = self.parse_extracted_text(&text);
        Ok(blocks)
    }

    fn parse_extracted_text(&self, text: &str) -> Vec<TextBlock> {
        let mut blocks = Vec::new();
        let mut current_page: u32 = 1;
        let mut y_position: f32 = 0.0;

        for line in text.lines() {
            if line == "\x0c" {
                current_page += 1;
                y_position = 0.0;
                continue;
            }

            let trimmed = line.trim();
            if trimmed.is_empty() {
                y_position += 12.0;
                continue;
            }

            let font_size = self.estimate_font_size(trimmed);
            let is_bold = self.detect_bold(trimmed);

            blocks.push(TextBlock::new(
                trimmed.to_string(),
                font_size,
                is_bold,
                current_page,
                y_position,
            ));

            y_position += font_size * 1.2;
        }

        blocks
    }

    fn estimate_font_size(&self, text: &str) -> f32 {
        if text.len() < 50 && text.chars().all(|c| c.is_uppercase() || !c.is_alphabetic()) {
            return 18.0;
        }
        if text.starts_with("Chapter") || text.starts_with("CHAPTER") {
            return 20.0;
        }
        if text.len() < 100 && !text.ends_with('.') && !text.ends_with(',') {
            return 14.0;
        }
        12.0
    }

    fn detect_bold(&self, text: &str) -> bool {
        text.chars().filter(|c| c.is_uppercase()).count() > text.len() / 2
    }
}

impl Default for TextExtractor {
    fn default() -> Self {
        Self::new()
    }
}

/// Detects headings from text blocks based on relative font size.
///
/// Uses relative font size scaling:
/// - 1.5x base size → H1
/// - 1.3x base size → H2
/// - 1.1x base size → H3
pub fn detect_headings(blocks: &[TextBlock]) -> Vec<MarkdownBlock> {
    if blocks.is_empty() {
        return Vec::new();
    }

    let base_size = find_base_font_size(blocks);

    blocks
        .iter()
        .map(|block| {
            let heading_level = determine_heading_level(block.font_size, base_size);
            MarkdownBlock {
                text: block.text.clone(),
                heading_level,
                page: block.page,
            }
        })
        .collect()
}

fn find_base_font_size(blocks: &[TextBlock]) -> f32 {
    let mut size_counts: HashMap<u32, usize> = HashMap::new();

    for block in blocks {
        let rounded = (block.font_size / 2.0).round() as u32 * 2;
        *size_counts.entry(rounded).or_insert(0) += 1;
    }

    size_counts
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map(|(size, _)| size as f32)
        .unwrap_or(12.0)
}

fn determine_heading_level(font_size: f32, base_size: f32) -> Option<usize> {
    if base_size == 0.0 {
        return None;
    }

    let ratio = font_size / base_size;

    if ratio >= 1.5 {
        Some(1)
    } else if ratio >= 1.3 {
        Some(2)
    } else if ratio >= 1.1 {
        Some(3)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_block_creation() {
        let block = TextBlock::new("Hello World".to_string(), 14.0, false, 1, 100.0);
        assert_eq!(block.text, "Hello World");
        assert_eq!(block.font_size, 14.0);
        assert!(!block.is_bold);
        assert_eq!(block.page, 1);
    }

    #[test]
    fn test_determine_heading_level() {
        assert_eq!(determine_heading_level(18.0, 12.0), Some(1));
        assert_eq!(determine_heading_level(16.0, 12.0), Some(2));
        assert_eq!(determine_heading_level(13.5, 12.0), Some(3));
        assert_eq!(determine_heading_level(12.0, 12.0), None);
        assert_eq!(determine_heading_level(10.0, 12.0), None);
    }

    #[test]
    fn test_find_base_font_size() {
        let blocks = vec![
            TextBlock::new("a".to_string(), 12.0, false, 1, 0.0),
            TextBlock::new("b".to_string(), 12.0, false, 1, 10.0),
            TextBlock::new("c".to_string(), 12.0, false, 1, 20.0),
            TextBlock::new("Title".to_string(), 18.0, true, 1, 30.0),
        ];
        assert_eq!(find_base_font_size(&blocks), 12.0);
    }
}

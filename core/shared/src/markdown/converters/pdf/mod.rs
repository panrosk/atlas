//! PDF to Markdown conversion module.
//!
//! This module provides converters for transforming PDF documents into Markdown format.
//!
//! # Features
//!
//! - `pdf` - Base PDF support (enables `pdf-text`)
//! - `pdf-text` - Text extraction from digital PDFs (default when `pdf` is enabled)
//! - `pdf-ocr` - OCR for scanned documents (optional, requires Tesseract)
//!
//! # External Requirements for OCR
//!
//! The `pdf-ocr` feature requires Tesseract OCR to be installed on your system:
//!
//! - **macOS**: `brew install tesseract tesseract-lang`
//! - **Ubuntu/Debian**: `sudo apt-get install tesseract-ocr`
//! - **Windows**: Download from <https://github.com/UB-Mannheim/tesseract/wiki>
//!
//! # Example
//!
//! ```ignore
//! use shared::markdown::{PdfToMarkdown, ToMarkdown};
//!
//! let converter = PdfToMarkdown::new();
//! let markdown = converter.convert_bytes(&pdf_bytes)?;
//! ```

mod metadata;

#[cfg(feature = "pdf-text")]
mod text;

#[cfg(feature = "pdf-ocr")]
mod ocr;

use crate::markdown::{ConversionError, MarkdownOptions, ToMarkdown};

#[allow(unused_imports)]
pub use metadata::PdfMetadata;

#[cfg(feature = "pdf-text")]
#[allow(unused_imports)]
pub use text::{TextBlock, TextExtractor};

#[cfg(feature = "pdf-ocr")]
pub use ocr::{OcrBlock, OcrExtractor};

/// Configuration options for PDF to Markdown conversion.
#[derive(Debug, Clone)]
pub struct PdfOptions {
    /// Force OCR mode even if text extraction would work.
    pub force_ocr: bool,
    /// OCR language code (e.g., "eng", "spa", "fra"). Defaults to "eng".
    pub ocr_language: String,
    /// DPI for rendering PDF pages during OCR. Higher DPI = better quality but slower.
    pub ocr_dpi: u32,
    /// Minimum characters per page to consider the PDF as having extractable text.
    /// Below this threshold, OCR will be used automatically.
    pub text_density_threshold: f64,
    /// Include PDF metadata as YAML frontmatter in the output.
    pub include_metadata: bool,
    /// String to use as separator between pages. Defaults to horizontal rule.
    pub page_separator: String,
}

impl Default for PdfOptions {
    fn default() -> Self {
        Self {
            force_ocr: false,
            ocr_language: "eng".to_string(),
            ocr_dpi: 300,
            text_density_threshold: 100.0,
            include_metadata: true,
            page_separator: "\n\n---\n\n".to_string(),
        }
    }
}

/// PDF to Markdown converter implementing the `ToMarkdown` trait.
///
/// Supports two extraction modes:
/// - **Text extraction**: For digital PDFs with embedded text (enabled with `pdf-text` feature)
/// - **OCR**: For scanned documents and image-based PDFs (enabled with `pdf-ocr` feature)
///
/// The converter automatically detects which mode to use based on text density.
///
/// # Example
///
/// ```ignore
/// use shared::markdown::{PdfToMarkdown, ToMarkdown};
///
/// let converter = PdfToMarkdown::new();
/// let markdown = converter.convert_bytes(&pdf_bytes)?;
/// ```
pub struct PdfToMarkdown {
    #[allow(dead_code)]
    options: MarkdownOptions,
    pdf_options: PdfOptions,
}

impl Default for PdfToMarkdown {
    fn default() -> Self {
        Self::new()
    }
}

impl PdfToMarkdown {
    /// Creates a new PDF converter with default options.
    pub fn new() -> Self {
        Self {
            options: MarkdownOptions::default(),
            pdf_options: PdfOptions::default(),
        }
    }

    /// Creates a new PDF converter with custom Markdown options.
    pub fn with_options(options: MarkdownOptions) -> Self {
        Self {
            options,
            pdf_options: PdfOptions::default(),
        }
    }

    /// Creates a new PDF converter with both Markdown and PDF-specific options.
    pub fn with_pdf_options(options: MarkdownOptions, pdf_options: PdfOptions) -> Self {
        Self {
            options,
            pdf_options,
        }
    }

    fn detect_needs_ocr(&self, bytes: &[u8]) -> bool {
        if self.pdf_options.force_ocr {
            return true;
        }

        #[cfg(feature = "pdf-text")]
        {
            let text_result = pdf_extract::extract_text_from_mem(bytes);
            match text_result {
                Ok(text) => {
                    let page_count = self.estimate_page_count(bytes);
                    if page_count == 0 {
                        return false;
                    }
                    let density = text.len() as f64 / page_count as f64;
                    density < self.pdf_options.text_density_threshold
                }
                Err(_) => true,
            }
        }

        #[cfg(not(feature = "pdf-text"))]
        {
            true
        }
    }

    fn estimate_page_count(&self, _bytes: &[u8]) -> usize {
        #[cfg(feature = "pdf-text")]
        {
            pdf_extract::extract_text_from_mem(_bytes)
                .map(|t| t.matches("\x0c").count().max(1))
                .unwrap_or(1)
        }
        #[cfg(not(feature = "pdf-text"))]
        {
            1
        }
    }

    #[cfg(feature = "pdf-text")]
    fn extract_with_text(&self, bytes: &[u8]) -> Result<String, ConversionError> {
        let metadata = metadata::extract_metadata(bytes)?;
        let extractor = TextExtractor::new();
        let blocks = extractor.extract_text_with_fonts(bytes)?;
        let markdown_blocks = text::detect_headings(&blocks);

        let mut result = String::new();

        if self.pdf_options.include_metadata {
            result.push_str(&metadata.to_frontmatter());
            result.push_str("\n\n");
        }

        let mut current_page = 0u32;
        for block in &markdown_blocks {
            if block.page != current_page && current_page > 0 {
                result.push_str(&self.pdf_options.page_separator);
            }
            current_page = block.page;

            match block.heading_level {
                Some(level) => {
                    result.push_str(&format!("{} {}\n\n", "#".repeat(level), block.text));
                }
                None => {
                    result.push_str(&format!("{}\n\n", block.text));
                }
            }
        }

        Ok(result)
    }

    #[cfg(feature = "pdf-ocr")]
    fn extract_with_ocr(&self, bytes: &[u8]) -> Result<String, ConversionError> {
        ocr::validate_tesseract_installation()?;

        let metadata = metadata::extract_metadata(bytes)?;
        let extractor = OcrExtractor::new(
            self.pdf_options.ocr_language.clone(),
            self.pdf_options.ocr_dpi,
        );
        let blocks = extractor.extract_ocr(bytes)?;
        let markdown_blocks = ocr::infer_structure(&blocks);

        let mut result = String::new();

        if self.pdf_options.include_metadata {
            result.push_str(&metadata.to_frontmatter());
            result.push_str("\n\n");
        }

        let mut current_page = 0u32;
        for block in &markdown_blocks {
            if block.page != current_page && current_page > 0 {
                result.push_str(&self.pdf_options.page_separator);
            }
            current_page = block.page;

            match block.heading_level {
                Some(level) => {
                    result.push_str(&format!("{} {}\n\n", "#".repeat(level), block.text));
                }
                None => {
                    result.push_str(&format!("{}\n\n", block.text));
                }
            }
        }

        Ok(result)
    }

    #[cfg(not(feature = "pdf-text"))]
    #[allow(dead_code)]
    fn extract_with_text(&self, _bytes: &[u8]) -> Result<String, ConversionError> {
        Err(ConversionError::UnsupportedFormat(
            "PDF text extraction not enabled. Enable 'pdf-text' feature.".to_string(),
        ))
    }

    #[cfg(not(feature = "pdf-ocr"))]
    #[allow(dead_code)]
    fn extract_with_ocr(&self, _bytes: &[u8]) -> Result<String, ConversionError> {
        Err(ConversionError::UnsupportedFormat(
            "PDF OCR not enabled. Enable 'pdf-ocr' feature.".to_string(),
        ))
    }
}

impl ToMarkdown for PdfToMarkdown {
    fn format_name(&self) -> &'static str {
        "PDF"
    }

    fn file_extensions(&self) -> &[&'static str] {
        &["pdf"]
    }

    fn convert_with_options(
        &self,
        _input: &str,
        _options: &MarkdownOptions,
    ) -> Result<String, ConversionError> {
        Err(ConversionError::InvalidInput(
            "PDF conversion requires bytes input. Use convert_bytes() instead.".to_string(),
        ))
    }

    fn convert_bytes_with_options(
        &self,
        input: &[u8],
        _options: &MarkdownOptions,
    ) -> Result<String, ConversionError> {
        let needs_ocr = self.detect_needs_ocr(input);

        if needs_ocr {
            #[cfg(feature = "pdf-ocr")]
            {
                self.extract_with_ocr(input)
            }
            #[cfg(not(feature = "pdf-ocr"))]
            {
                Err(ConversionError::UnsupportedFormat(
                    "PDF appears to need OCR but 'pdf-ocr' feature is not enabled.".to_string(),
                ))
            }
        } else {
            #[cfg(feature = "pdf-text")]
            {
                self.extract_with_text(input)
            }
            #[cfg(not(feature = "pdf-text"))]
            {
                Err(ConversionError::UnsupportedFormat(
                    "PDF text extraction not enabled. Enable 'pdf-text' feature.".to_string(),
                ))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pdf_to_markdown_creation() {
        let converter = PdfToMarkdown::new();
        assert_eq!(converter.format_name(), "PDF");
        assert_eq!(converter.file_extensions(), &["pdf"]);
    }

    #[test]
    fn test_pdf_options_default() {
        let options = PdfOptions::default();
        assert!(!options.force_ocr);
        assert_eq!(options.ocr_language, "eng");
        assert_eq!(options.ocr_dpi, 300);
        assert_eq!(options.text_density_threshold, 100.0);
        assert!(options.include_metadata);
        assert_eq!(options.page_separator, "\n\n---\n\n");
    }

    #[test]
    fn test_detect_needs_ocr_empty() {
        let converter = PdfToMarkdown::new();
        let empty_bytes: &[u8] = &[];
        assert!(converter.detect_needs_ocr(empty_bytes));
    }

    #[cfg(feature = "pdf-text")]
    #[test]
    fn test_convert_bytes_with_sample_pdf() {
        let sample_pdf = include_bytes!("../../../../fixtures/zkagents.pdf");
        let converter = PdfToMarkdown::new();
        let result = converter.convert_bytes(sample_pdf);
        assert!(result.is_ok());
        let markdown = result.unwrap();
        println!("=== PDF TO MARKDOWN OUTPUT ===");
        println!("{}", markdown);
        println!("=== END OUTPUT ===");
        assert!(!markdown.is_empty() || markdown.contains("---"));
    }
}

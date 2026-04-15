use std::collections::HashMap;

use crate::markdown::ConversionError;

/// A block of text extracted via OCR with positioning data.
#[derive(Debug, Clone)]
pub struct OcrBlock {
    /// The recognized text.
    pub text: String,
    /// OCR confidence score (0-100).
    pub confidence: f32,
    /// Estimated font size based on bounding box height.
    pub font_size: f32,
    /// Bounding box position on the page.
    pub bbox: BoundingBox,
    /// Page number (1-indexed).
    pub page: u32,
}

/// A rectangular bounding box for positioning.
#[derive(Debug, Clone, Copy)]
pub struct BoundingBox {
    /// X coordinate (left edge).
    pub x: f32,
    /// Y coordinate (top edge).
    pub y: f32,
    /// Width of the box.
    pub width: f32,
    /// Height of the box.
    pub height: f32,
}

impl BoundingBox {
    /// Creates a new BoundingBox.
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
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

/// Extracts text from scanned PDFs using OCR.
///
/// Requires Tesseract OCR to be installed on the system.
pub struct OcrExtractor {
    language: String,
    dpi: u32,
}

impl OcrExtractor {
    /// Creates a new OcrExtractor.
    ///
    /// # Arguments
    /// * `language` - Tesseract language code (e.g., "eng", "spa", "fra")
    /// * `dpi` - DPI for rendering PDF pages (higher = better quality but slower)
    pub fn new(language: String, dpi: u32) -> Self {
        Self { language, dpi }
    }

    /// Extracts text blocks from a PDF using OCR.
    pub fn extract_ocr(&self, bytes: &[u8]) -> Result<Vec<OcrBlock>, ConversionError> {
        let pages = self.render_pdf_pages(bytes)?;
        let mut all_blocks = Vec::new();

        for (page_num, page_image) in pages.iter().enumerate() {
            let blocks = self.ocr_image(page_image, page_num as u32 + 1)?;
            all_blocks.extend(blocks);
        }

        Ok(all_blocks)
    }

    fn render_pdf_pages(&self, bytes: &[u8]) -> Result<Vec<Vec<u8>>, ConversionError> {
        use image::ImageFormat;
        use pdfium_render::prelude::*;

        let bindings =
            Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path(""))
                .or_else(|_| Pdfium::bind_to_system_library())
                .map_err(|e| {
                    ConversionError::ParseError(format!("Failed to bind pdfium: {}", e))
                })?;

        let pdfium = Pdfium::new(bindings);

        let document = pdfium
            .load_pdf_from_byte_slice(bytes, None)
            .map_err(|e| ConversionError::ParseError(format!("Failed to load PDF: {}", e)))?;

        let mut pages = Vec::new();

        for page_index in 0..document.pages().len() {
            let page = document
                .pages()
                .get(page_index)
                .map_err(|e| ConversionError::ParseError(format!("Failed to get page: {}", e)))?;

            let config = PdfRenderConfig::new()
                .set_target_width(page.width().value as i32 * self.dpi as i32 / 72)
                .set_target_height(page.height().value as i32 * self.dpi as i32 / 72);

            let bitmap = page.render_with_config(&config).map_err(|e| {
                ConversionError::ParseError(format!("Failed to render page: {}", e))
            })?;

            let dynamic_image = bitmap.as_image();
            let mut png_bytes = Vec::new();
            dynamic_image
                .write_to(
                    &mut std::io::Cursor::new(&mut png_bytes),
                    ImageFormat::Png,
                )
                .map_err(|e| {
                    ConversionError::ParseError(format!("Failed to encode bitmap as PNG: {}", e))
                })?;

            pages.push(png_bytes);
        }

        Ok(pages)
    }

    fn ocr_image(&self, image_bytes: &[u8], page: u32) -> Result<Vec<OcrBlock>, ConversionError> {
        use leptess::LepTess;

        let mut api = LepTess::new(None, &self.language)
            .map_err(|e| ConversionError::ParseError(format!("Failed to init Tesseract: {}", e)))?;

        api.set_image_from_mem(image_bytes).map_err(|e| {
            ConversionError::ParseError(format!("Failed to set image: {}", e))
        })?;

        let hocr = api
            .get_hocr_text(0)
            .map_err(|e| ConversionError::ParseError(format!("Failed to get hOCR: {}", e)))?;

        parse_hocr(&hocr, page)
    }
}

/// Validates that Tesseract OCR is installed and properly configured.
///
/// Returns an error with installation instructions if Tesseract is not available.
pub fn validate_tesseract_installation() -> Result<(), ConversionError> {
    use leptess::LepTess;

    match LepTess::new(None, "eng") {
        Ok(_) => Ok(()),
        Err(e) => Err(ConversionError::InvalidInput(format!(
            "Tesseract OCR is not installed or not properly configured. \
             Please install Tesseract:\n\
             - macOS: brew install tesseract tesseract-lang\n\
             - Ubuntu/Debian: sudo apt-get install tesseract-ocr\n\
             - Windows: Download from https://github.com/UB-Mannheim/tesseract/wiki\n\n\
             Error: {}",
            e
        ))),
    }
}

fn parse_hocr(hocr: &str, page: u32) -> Result<Vec<OcrBlock>, ConversionError> {
    let mut blocks = Vec::new();

    for line in hocr.lines() {
        if line.contains("ocr_line") || line.contains("ocrx_word") {
            if let Some(block) = parse_hocr_line(line, page) {
                blocks.push(block);
            }
        }
    }

    Ok(blocks)
}

fn parse_hocr_line(line: &str, page: u32) -> Option<OcrBlock> {
    let bbox = parse_bbox(line)?;
    let text = extract_text(line)?;
    let confidence = parse_confidence(line)?;
    let font_size = bbox.height;

    Some(OcrBlock {
        text,
        confidence,
        font_size,
        bbox,
        page,
    })
}

fn parse_bbox(line: &str) -> Option<BoundingBox> {
    let title_start = line.find("title=\"")? + 7;
    let title_end = line[title_start..].find('"')? + title_start;
    let title = &line[title_start..title_end];

    let bbox_start = title.find("bbox ")? + 5;
    let bbox_str = &title[bbox_start..];
    let parts: Vec<&str> = bbox_str.split_whitespace().take(4).collect();

    if parts.len() != 4 {
        return None;
    }

    let x: f32 = parts[0].parse().ok()?;
    let y: f32 = parts[1].parse().ok()?;
    let x2: f32 = parts[2].parse().ok()?;
    let y2: f32 = parts[3].parse().ok()?;

    Some(BoundingBox::new(x, y, x2 - x, y2 - y))
}

fn extract_text(line: &str) -> Option<String> {
    let text_start = line.find(">")? + 1;
    let text_end = line.rfind("<")?;
    let text = &line[text_start..text_end];
    Some(text.trim().to_string())
}

fn parse_confidence(line: &str) -> Option<f32> {
    let title_start = line.find("title=\"")? + 7;
    let title_end = line[title_start..].find('"')? + title_start;
    let title = &line[title_start..title_end];

    if let Some(x_wconf_start) = title.find("x_wconf ") {
        let wconf_str = &title[x_wconf_start + 8..];
        let conf: f32 = wconf_str.split_whitespace().next()?.parse().ok()?;
        return Some(conf);
    }

    Some(80.0)
}

/// Infers document structure (headings vs paragraphs) from OCR blocks.
///
/// Uses relative font size scaling to detect headings:
/// - 1.5x base size → H1
/// - 1.3x base size → H2
/// - 1.1x base size → H3
pub fn infer_structure(blocks: &[OcrBlock]) -> Vec<MarkdownBlock> {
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

fn find_base_font_size(blocks: &[OcrBlock]) -> f32 {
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

    // ── BoundingBox ──────────────────────────────────────────────────────────

    #[test]
    fn test_bounding_box() {
        let bbox = BoundingBox::new(10.0, 20.0, 100.0, 15.0);
        assert_eq!(bbox.x, 10.0);
        assert_eq!(bbox.y, 20.0);
        assert_eq!(bbox.width, 100.0);
        assert_eq!(bbox.height, 15.0);
    }

    // ── parse_bbox ───────────────────────────────────────────────────────────

    #[test]
    fn test_parse_bbox() {
        let line = r#"<span class="ocr_line" title="bbox 10 20 110 35; x_wconf 95">Hello</span>"#;
        let bbox = parse_bbox(line).unwrap();
        assert_eq!(bbox.x, 10.0);
        assert_eq!(bbox.y, 20.0);
        assert_eq!(bbox.width, 100.0);
        assert_eq!(bbox.height, 15.0);
    }

    #[test]
    fn test_parse_bbox_zero_origin() {
        let line = r#"<span class="ocr_line" title="bbox 0 0 200 40">text</span>"#;
        let bbox = parse_bbox(line).unwrap();
        assert_eq!(bbox.x, 0.0);
        assert_eq!(bbox.y, 0.0);
        assert_eq!(bbox.width, 200.0);
        assert_eq!(bbox.height, 40.0);
    }

    #[test]
    fn test_parse_bbox_missing_title_returns_none() {
        let line = r#"<span class="ocr_line">Hello</span>"#;
        assert!(parse_bbox(line).is_none());
    }

    #[test]
    fn test_parse_bbox_missing_bbox_keyword_returns_none() {
        let line = r#"<span class="ocr_line" title="x_wconf 90">Hello</span>"#;
        assert!(parse_bbox(line).is_none());
    }

    #[test]
    fn test_parse_bbox_too_few_coords_returns_none() {
        let line = r#"<span class="ocr_line" title="bbox 10 20">Hello</span>"#;
        assert!(parse_bbox(line).is_none());
    }

    // ── extract_text ─────────────────────────────────────────────────────────

    #[test]
    fn test_extract_text_simple() {
        let line = r#"<span class="ocrx_word" title="bbox 0 0 50 20">Hello</span>"#;
        assert_eq!(extract_text(line).unwrap(), "Hello");
    }

    #[test]
    fn test_extract_text_trims_whitespace() {
        let line = r#"<span class="ocr_line" title="bbox 0 0 50 20">  trimmed  </span>"#;
        assert_eq!(extract_text(line).unwrap(), "trimmed");
    }

    #[test]
    fn test_extract_text_no_tags_returns_none() {
        let line = "no html here";
        assert!(extract_text(line).is_none());
    }

    #[test]
    fn test_extract_text_empty_tag() {
        let line = r#"<span class="ocr_line" title="bbox 0 0 50 20"></span>"#;
        assert_eq!(extract_text(line).unwrap(), "");
    }

    // ── parse_confidence ─────────────────────────────────────────────────────

    #[test]
    fn test_parse_confidence() {
        let line = r#"<span class="ocr_line" title="bbox 10 20 110 35; x_wconf 95">Hello</span>"#;
        assert_eq!(parse_confidence(line).unwrap(), 95.0);
    }

    #[test]
    fn test_parse_confidence_low_value() {
        let line = r#"<span class="ocrx_word" title="bbox 0 0 50 20; x_wconf 42">word</span>"#;
        assert_eq!(parse_confidence(line).unwrap(), 42.0);
    }

    #[test]
    fn test_parse_confidence_falls_back_to_80_when_missing() {
        // No x_wconf in title → falls back to 80.0
        let line = r#"<span class="ocr_line" title="bbox 10 20 110 35">Hello</span>"#;
        assert_eq!(parse_confidence(line).unwrap(), 80.0);
    }

    #[test]
    fn test_parse_confidence_no_title_returns_none() {
        let line = r#"<span class="ocr_line">Hello</span>"#;
        assert!(parse_confidence(line).is_none());
    }

    // ── parse_hocr_line ──────────────────────────────────────────────────────

    #[test]
    fn test_parse_hocr_line_builds_block() {
        let line = r#"<span class="ocr_line" title="bbox 0 0 200 24; x_wconf 88">Some text</span>"#;
        let block = parse_hocr_line(line, 1).unwrap();
        assert_eq!(block.text, "Some text");
        assert_eq!(block.confidence, 88.0);
        assert_eq!(block.font_size, 24.0); // height of bbox
        assert_eq!(block.page, 1);
        assert_eq!(block.bbox.width, 200.0);
    }

    #[test]
    fn test_parse_hocr_line_missing_bbox_returns_none() {
        let line = r#"<span class="ocr_line">no title</span>"#;
        assert!(parse_hocr_line(line, 1).is_none());
    }

    // ── parse_hocr ───────────────────────────────────────────────────────────

    #[test]
    fn test_parse_hocr_picks_up_ocr_line_and_ocrx_word() {
        let hocr = r#"
<div class="ocr_page">
  <span class="ocr_line" title="bbox 0 0 400 30; x_wconf 90">First line</span>
  <span class="ocrx_word" title="bbox 0 40 100 20; x_wconf 75">word</span>
  <p>This paragraph is ignored</p>
</div>"#;
        let blocks = parse_hocr(hocr, 1).unwrap();
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].text, "First line");
        assert_eq!(blocks[1].text, "word");
    }

    #[test]
    fn test_parse_hocr_skips_untagged_lines() {
        let hocr = "<p>plain paragraph</p>\n<div>section</div>";
        let blocks = parse_hocr(hocr, 1).unwrap();
        assert!(blocks.is_empty());
    }

    #[test]
    fn test_parse_hocr_empty_string() {
        let blocks = parse_hocr("", 1).unwrap();
        assert!(blocks.is_empty());
    }

    #[test]
    fn test_parse_hocr_page_number_propagated() {
        let hocr = r#"<span class="ocr_line" title="bbox 0 0 100 20; x_wconf 80">text</span>"#;
        let blocks = parse_hocr(hocr, 3).unwrap();
        assert_eq!(blocks[0].page, 3);
    }

    // ── find_base_font_size ──────────────────────────────────────────────────

    fn make_ocr_block(font_size: f32, page: u32) -> OcrBlock {
        OcrBlock {
            text: "x".to_string(),
            confidence: 90.0,
            font_size,
            bbox: BoundingBox::new(0.0, 0.0, 10.0, font_size),
            page,
        }
    }

    #[test]
    fn test_find_base_font_size_most_common_wins() {
        let blocks = vec![
            make_ocr_block(12.0, 1),
            make_ocr_block(12.0, 1),
            make_ocr_block(12.0, 1),
            make_ocr_block(24.0, 1),
        ];
        assert_eq!(find_base_font_size(&blocks), 12.0);
    }

    #[test]
    fn test_find_base_font_size_single_block() {
        let blocks = vec![make_ocr_block(16.0, 1)];
        assert_eq!(find_base_font_size(&blocks), 16.0);
    }

    // ── determine_heading_level ──────────────────────────────────────────────

    #[test]
    fn test_determine_heading_level_ocr() {
        assert_eq!(determine_heading_level(18.0, 12.0), Some(1));
        assert_eq!(determine_heading_level(16.0, 12.0), Some(2));
        assert_eq!(determine_heading_level(13.5, 12.0), Some(3));
        assert_eq!(determine_heading_level(12.0, 12.0), None);
        assert_eq!(determine_heading_level(10.0, 12.0), None);
    }

    #[test]
    fn test_determine_heading_level_zero_base_returns_none() {
        assert_eq!(determine_heading_level(18.0, 0.0), None);
    }

    // ── infer_structure ──────────────────────────────────────────────────────

    #[test]
    fn test_infer_structure_empty() {
        assert!(infer_structure(&[]).is_empty());
    }

    #[test]
    fn test_infer_structure_detects_headings() {
        let blocks = vec![
            make_ocr_block(24.0, 1), // H1 (2x base)
            make_ocr_block(12.0, 1), // paragraph
            make_ocr_block(12.0, 1), // paragraph
            make_ocr_block(12.0, 1), // paragraph (base established by majority)
        ];
        let result = infer_structure(&blocks);
        assert_eq!(result.len(), 4);
        assert_eq!(result[0].heading_level, Some(1));
        assert_eq!(result[1].heading_level, None);
        assert_eq!(result[2].heading_level, None);
        assert_eq!(result[3].heading_level, None);
    }

    #[test]
    fn test_infer_structure_preserves_text_and_page() {
        let mut block = make_ocr_block(12.0, 2);
        block.text = "Hello world".to_string();
        let result = infer_structure(&[block]);
        assert_eq!(result[0].text, "Hello world");
        assert_eq!(result[0].page, 2);
    }

    // ── validate_tesseract_installation ─────────────────────────────────────

    #[cfg(feature = "pdf-ocr")]
    #[test]
    fn test_validate_tesseract_returns_ok_or_descriptive_error() {
        match validate_tesseract_installation() {
            Ok(()) => {} // Tesseract is installed — pass
            Err(e) => {
                let msg = e.to_string();
                assert!(
                    msg.contains("brew install tesseract") || msg.contains("apt-get"),
                    "error should contain install instructions, got: {}",
                    msg
                );
            }
        }
    }

    // ── PdfToMarkdown force_ocr integration ──────────────────────────────────

    #[cfg(feature = "pdf-ocr")]
    #[test]
    fn test_force_ocr_on_sample_pdf() {
        use crate::markdown::converters::pdf::{PdfOptions, PdfToMarkdown};
        use crate::markdown::{MarkdownOptions, ToMarkdown};

        let sample_pdf = include_bytes!("../../../../fixtures/zkagents.pdf");
        let pdf_options = PdfOptions {
            force_ocr: true,
            ..PdfOptions::default()
        };
        let converter = PdfToMarkdown::with_pdf_options(MarkdownOptions::default(), pdf_options);

        match converter.convert_bytes(sample_pdf) {
            Ok(markdown) => {
                println!("=== OCR OUTPUT ===\n{}\n=== END ===", markdown);
                assert!(!markdown.is_empty());
            }
            Err(e) => {
                // Tesseract not installed in this environment — acceptable
                let msg = e.to_string();
                assert!(
                    msg.contains("Tesseract") || msg.contains("pdfium"),
                    "unexpected error: {}",
                    msg
                );
            }
        }
    }
}

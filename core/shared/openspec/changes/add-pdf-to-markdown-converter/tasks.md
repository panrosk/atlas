## 1. Setup

- [x] 1.1 Add dependencies to `Cargo.toml` (pdf-extract, leptess, pdfium-render, image)
- [x] 1.2 Add feature flags to `Cargo.toml` (pdf, pdf-text, pdf-ocr)
- [x] 1.3 Create `src/markdown/converters/pdf/mod.rs` with module structure

## 2. Metadata Extraction

- [x] 2.1 Create `src/markdown/converters/pdf/metadata.rs`
- [x] 2.2 Implement `PdfMetadata` struct with title, author, subject, creator, creation_date, page_count
- [x] 2.3 Implement `extract_metadata()` function using pdf-extract
- [x] 2.4 Implement `to_frontmatter()` for YAML output
- [x] 2.5 Handle PDF date format conversion (D:YYYYMMDD... → ISO 8601)

## 3. Text Extraction

- [x] 3.1 Create `src/markdown/converters/pdf/text.rs`
- [x] 3.2 Implement `TextBlock` struct with text, font_size, is_bold, page, y_position
- [x] 3.3 Implement `TextExtractor` with pdf-extract integration
- [x] 3.4 Implement `extract_text_with_fonts()` to get text blocks with font metadata
- [x] 3.5 Implement heading detection algorithm (relative font size scaling)
- [x] 3.6 Implement `detect_headings()` to convert TextBlocks to Markdown

## 4. OCR Extraction

- [x] 4.1 Create `src/markdown/converters/pdf/ocr.rs`
- [x] 4.2 Implement `OcrBlock` struct with text, confidence, font_size, bbox, page
- [x] 4.3 Implement `OcrExtractor` with leptess integration
- [x] 4.4 Implement PDF page rendering using pdfium-render
- [x] 4.5 Implement OCR with hOCR output format
- [x] 4.6 Implement `parse_hocr()` to extract OcrBlocks from hOCR
- [x] 4.7 Implement structure inference from hOCR (headings from x_size, paragraphs from bbox)
- [x] 4.8 Implement Tesseract installation validation with helpful error message

## 5. Auto-Detection & Integration

- [x] 5.1 Implement `detect_needs_ocr()` based on text density threshold
- [x] 5.2 Implement `PdfOptions` struct with all configuration fields
- [x] 5.3 Implement `PdfToMarkdown` struct implementing `ToMarkdown` trait
- [x] 5.4 Implement `format_name()` returning "PDF"
- [x] 5.5 Implement `file_extensions()` returning ["pdf"]
- [x] 5.6 Implement `convert_bytes_with_options()` with auto-detection logic
- [x] 5.7 Implement page separator logic (horizontal rule between pages)

## 6. Module Integration

- [x] 6.1 Update `src/markdown/converters/mod.rs` to include pdf module with feature gate
- [x] 6.2 Update `src/markdown/mod.rs` to expose `PdfToMarkdown` and handle `Format::Pdf`
- [x] 6.3 Update `src/markdown/detect.rs` PDF format detection (already has placeholder)

## 7. Testing

- [x] 7.1 Add unit tests for metadata extraction
- [x] 7.2 Add unit tests for heading detection algorithm
- [x] 7.3 Add unit tests for hOCR parsing
- [x] 7.4 Add integration test with sample digital PDF
- [x] 7.5 Add integration test with sample scanned PDF (optional, requires tesseract)

## 8. Documentation

- [x] 8.1 Add documentation comments to public APIs
- [x] 8.2 Document external requirements (tesseract installation) in README or docs

## 1. Data Structures

- [x] 1.1 Add `PdfFormatData` struct to `manifest.rs` with `page_count` and `toc` fields
- [x] 1.2 Add `new_pdf` constructor to `AbfManifest`
- [x] 1.3 Add `pdf: Option<PdfFormatData>` to `FormatData` enum

## 2. PDF Converter Module

- [x] 2.1 Create `src/abf/formats/pdf.rs` module file
- [x] 2.2 Add `pub mod pdf` to `src/abf/formats/mod.rs`
- [x] 2.3 Define `PdfConversionOutput` struct (mirrors `EpubConversionOutput`)
- [x] 2.4 Implement `convert_pdf_to_abf_content(pdf_path: &Path) -> Result<PdfConversionOutput>`

## 3. PDF Text Extraction

- [x] 3.1 Parse PDF with `lopdf::Document::load`
- [x] 3.2 Extract text content from each page
- [x] 3.3 Generate markdown files per page (`ch-000.md`, `ch-001.md`, etc.)
- [x] 3.4 Handle empty pages gracefully

## 4. PDF Metadata Extraction

- [x] 4.1 Extract title, author, language from PDF Info dictionary
- [x] 4.2 Implement fallback to filename for missing title
- [x] 4.3 Extract page count from PDF

## 5. PDF Outline/TOC Extraction

- [x] 5.1 Extract PDF bookmarks/outline if present
- [x] 5.2 Build `TocEntry` array from outline
- [x] 5.3 Fall back to page-based TOC if no outline

## 6. Container Integration

- [x] 6.1 Add `"pdf"` case to `create_abf()` in `container.rs`
- [x] 6.2 Implement `create_abf_from_pdf()` function
- [x] 6.3 Copy PDF source file to `source/original.pdf`
- [x] 6.4 Write PDF-specific manifest with `PdfFormatData`

## 7. Error Handling

- [x] 7.1 Detect and reject encrypted/password-protected PDFs
- [x] 7.2 Provide clear error messages for unsupported PDF features

## 8. Testing

- [x] 8.1 Add unit test for PDF metadata extraction
- [x] 8.2 Add integration test with sample PDF file
- [x] 8.3 Test encrypted PDF rejection

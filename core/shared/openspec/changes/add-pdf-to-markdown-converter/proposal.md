## Why

Users need to convert PDF documents to Markdown for processing highlights from PDF sources. Currently, only HTML-to-markdown conversion is supported. PDFs are a common format for books, research papers, and documents containing highlights.

## What Changes

- Add `PdfToMarkdown` converter implementing `ToMarkdown` trait
- Add text extraction from well-formed PDFs using `pdf-extract`
- Add OCR support for scanned/image-based PDFs using `leptess` (tesseract) + `pdfium-render`
- Add auto-detection logic to determine if OCR is needed based on text density
- Add heading detection from font size metadata (larger fonts → headings)
- Add PDF metadata extraction with YAML frontmatter output
- Add page separators using horizontal rules (`---`)
- Add `PdfOptions` for configuring extraction behavior

## Capabilities

### New Capabilities

- `pdf-text-extraction`: Extract text from digital/well-formed PDFs with font metadata for heading detection
- `pdf-ocr`: OCR-based extraction for scanned PDFs using hOCR output for structure inference
- `pdf-metadata`: Extract PDF metadata (title, author, dates) and format as YAML frontmatter

### Modified Capabilities

None - this is a new feature area.

## Impact

**Dependencies Added:**
- `pdf-extract` - PDF text extraction
- `leptess` - Tesseract OCR bindings
- `pdfium-render` - PDF to image rendering for OCR
- `image` - Image handling

**Feature Flags:**
- `pdf` - Base PDF support (enables `pdf-text`)
- `pdf-text` - Text extraction from digital PDFs
- `pdf-ocr` - OCR for scanned documents (requires tesseract installed)

**Files Added:**
- `src/markdown/converters/pdf/mod.rs`
- `src/markdown/converters/pdf/text.rs`
- `src/markdown/converters/pdf/ocr.rs`
- `src/markdown/converters/pdf/metadata.rs`

**External Requirements:**
- Tesseract OCR must be installed for OCR path (with language data)

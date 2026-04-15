## Context

Atlas currently supports only EPUB as a source format for ABF conversion. The EPUB converter (`formats/epub.rs`) extracts HTML content from the EPUB ZIP, converts it to markdown, and builds a structured ABF container. PDF support requires a similar pipeline but with different extraction mechanics.

PDFs present unique challenges:
- No semantic structure like EPUB's HTML - just positioned text fragments
- Font/size information may indicate headings but is inconsistent
- Embedded images require different extraction approach
- May have embedded outlines/bookmarks for TOC
- Encryption/password protection common

## Goals / Non-Goals

**Goals:**
- Extract text content from PDFs and convert to markdown
- Extract PDF metadata (title, author) into manifest
- Support embedded images as assets
- Detect basic structure (headings from font size, outline for TOC)
- Create page-based chapter files (`ch-000.md`, `ch-001.md`, etc.)

**Non-Goals:**
- OCR for scanned PDFs (requires `ocr-tesseract` feature, separate effort)
- Complex layout reconstruction (multi-column, tables)
- Form field extraction
- Digital signature handling

## Decisions

### D1: Use `lopdf` for PDF parsing
**Rationale**: Already in Cargo.toml, pure Rust, good for text extraction and metadata. Alternative `pdf-extract` is optional and provides similar functionality but with more complexity.

### D2: Page-based content organization
**Rationale**: Unlike EPUB with its spine, PDFs have pages as the natural unit. Each page becomes one markdown file. This matches how users navigate PDFs.

### D3: Optional outline/TOC extraction
**Rationale**: PDFs may have embedded outlines/bookmarks. If present, use for TOC. If not, generate TOC from page numbers.

### D4: Font-size based heading detection (best effort)
**Rationale**: PDFs lack semantic headings. Large text may indicate headings but is unreliable. Use as hint, not guarantee.

### D5: `PdfFormatData` mirrors `EpubFormatData` structure
**Rationale**: Consistent API. `page_count` replaces `epub_version`, `toc` works the same way.

## Risks / Trade-offs

| Risk | Mitigation |
|------|------------|
| PDF text extraction quality varies | Document limitations, recommend EPUB when available |
| No semantic structure | Best-effort heading detection; page-based fallback |
| Large PDFs may be slow | Process incrementally if needed |
| Encrypted PDFs fail | Explicit error message explaining the issue |

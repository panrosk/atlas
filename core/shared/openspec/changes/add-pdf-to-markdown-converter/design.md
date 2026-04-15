## Context

The `markdown` module provides format conversion to Markdown via the `ToMarkdown` trait. Currently only HTML is supported via `HtmlToMarkdown`. PDF conversion requires two distinct paths:

1. **Text extraction** - Digital PDFs with embedded text can be extracted directly with font metadata
2. **OCR** - Scanned PDFs (images) require optical character recognition

The system must auto-detect which path to use and produce structured Markdown with headings, paragraphs, and metadata.

```
┌─────────────────────────────────────────────────────────────────────────┐
│                          PDF → MARKDOWN PIPELINE                        │
└─────────────────────────────────────────────────────────────────────────┘

                           ┌──────────────────┐
                           │    PDF Bytes     │
                           └────────┬─────────┘
                                    │
                                    ▼
                    ┌───────────────────────────────┐
                    │      PdfToMarkdown            │
                    │   (implements ToMarkdown)     │
                    └───────────────────────────────┘
                                    │
                    ┌───────────────┴───────────────┐
                    │                               │
                    ▼                               ▼
        ┌─────────────────────┐       ┌─────────────────────┐
        │   Text Extractor    │       │    OCR Extractor    │
        │   (pdf-extract)     │       │ (pdfium + leptess)  │
        └─────────────────────┘       └─────────────────────┘
                    │                               │
                    └───────────────┬───────────────┘
                                    │
                                    ▼
                        ┌─────────────────────┐
                        │  Markdown Builder   │
                        │  + Metadata/Front   │
                        └─────────────────────┘
```

## Goals / Non-Goals

**Goals:**
- Extract text from well-formed digital PDFs with heading structure
- OCR scanned/image-based PDFs when text extraction fails
- Auto-detect extraction method based on text density
- Preserve document structure (headings, paragraphs, pages)
- Extract metadata and format as YAML frontmatter

**Non-Goals:**
- Table extraction from PDFs (future enhancement)
- Image extraction and embedding
- Complex layout preservation (columns, sidebars)
- Handwriting recognition

## Decisions

### D1: PDF Text Extraction Library

**Decision:** Use `pdf-extract` for text extraction.

**Rationale:**
- Pure Rust, no external dependencies
- Provides font size metadata for heading detection
- Good enough for well-formed PDFs

**Alternatives Considered:**
- `lopdf`: Lower level, would require more implementation work
- `poppler-rs`: Better quality but requires external poppler installation

### D2: OCR Implementation

**Decision:** Use `leptess` (Tesseract bindings) + `pdfium-render` for PDF rendering.

**Rationale:**
- Tesseract is industry standard, battle-tested
- `pdfium-render` is pure Rust bindings for Chromium's PDF renderer
- `leptess` provides hOCR output with positioning data for structure inference

**Alternatives Considered:**
- `ocrs`: Pure Rust, but less mature and fewer languages
- Calling tesseract CLI directly: Less ergonomic than leptess bindings

### D3: Auto-Detection Strategy

**Decision:** Calculate text density (chars/page) and threshold at 100 chars/page.

**Rationale:**
- Simple heuristic that works for most cases
- Scanned PDFs typically have near-zero extractable text
- Digital PDFs have meaningful text density

**Threshold chosen:** 100 characters per page (configurable via `PdfOptions`)

### D4: Heading Detection Algorithm

**Decision:** Relative font size scaling from base font.

**Algorithm:**
```
base_size = most_common_font_size(document)
1.5x+ base → H1
1.3x base  → H2
1.1x base  → H3
base or <  → paragraph
```

**Rationale:**
- Absolute thresholds don't work across documents
- Relative scaling adapts to each document's typography
- Font metadata available from pdf-extract

### D5: Feature Flag Structure

**Decision:** Tiered feature flags with inheritance.

```
pdf = ["pdf-text"]
pdf-text = ["pdf-extract"]
pdf-ocr = ["pdf-text", "leptess", "pdfium-render", "image"]
```

**Rationale:**
- Basic `pdf` feature is lightweight (just text extraction)
- OCR is opt-in due to external tesseract requirement
- `pdf-ocr` includes `pdf-text` as fallback

## Risks / Trade-offs

| Risk | Mitigation |
|------|------------|
| Tesseract not installed | Runtime check with helpful error message |
| Poor OCR quality on low-res scans | Document minimum DPI requirements |
| Font size detection unreliable | Fallback to plain paragraphs if detection fails |
| Large PDFs memory usage | Process page-by-page, don't load all in memory |
| pdfium native binary size | Document that pdfium downloads ~15MB native lib |
| hOCR parsing complexity | Use simple regex-based parser, not full DOM |

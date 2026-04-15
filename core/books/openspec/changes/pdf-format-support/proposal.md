## Why

Users need to import and read PDF books in Atlas, but currently only EPUB format is supported. PDF is one of the most common ebook formats, especially for technical documentation, academic papers, and self-published works. Adding PDF support will significantly expand Atlas's usefulness.

## What Changes

- Add `formats/pdf.rs` module with PDF-to-markdown conversion pipeline
- Add `PdfFormatData` to ABF manifest for PDF-specific metadata
- Update `container.rs` to handle PDF source files
- Extract text content from PDFs and convert to structured markdown
- Detect and preserve PDF document structure (headings, chapters, pages)
- Extract images from PDFs for the ABF assets

## Capabilities

### New Capabilities

- `abf-pdf-converter`: PDF to ABF conversion with text extraction, structure detection, and markdown generation

### Modified Capabilities

- `abf-container`: Add PDF as supported source format alongside EPUB
- `abf-epub-converter`: No requirement changes (implementation reference only)

## Impact

- **New files**: `src/abf/formats/pdf.rs`
- **Modified files**: 
  - `src/abf/formats/mod.rs` - export pdf module
  - `src/abf/container.rs` - add PDF case to `create_abf()`
  - `src/abf/manifest.rs` - add `PdfFormatData` struct
- **Dependencies**: `lopdf` (already in Cargo.toml), `pdf-extract` (optional, already in Cargo.toml)
- **Cargo.toml**: Enable `pdf-reader` feature by default

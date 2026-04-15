## Why

Books imported into Atlas are stored as raw source files (EPUB, PDF, etc.) with no standard container for annotations, reading state, or conversation history. We need a format-agnostic "active book" container that preserves the original source while providing normalized markdown content and structured storage for all reading metadata.

## What Changes

- Introduce **ABF (Atlas Book Format)** — a ZIP container that embeds the original source file and normalized markdown content
- ABF structure: `source/` (original file), `content/` (per-chapter `.md` files), `manifest.json`, `annotations/`, `reading-sessions/`, `conversations/`
- Implement the `abf` module in `core/books/src/abf/` with concrete, enum-driven implementation
- EPUB is the first supported source format — full conversion pipeline from EPUB HTML to markdown
- EPUB conversion: headers, bold/italic, lists, tables, blockquotes preserved; footnotes/endnotes inlined at point of reference; images dropped (assets preserved in `source/assets/`)
- Manifest is two-part: general book info always present, plus `format_data` keyed by format (e.g. `"epub"`) with format-specific data (TOC, spine order, etc.)
- Location addressing anchors to markdown content files + char offset — no CFI, no format-specific addressing in annotations

## Capabilities

### New Capabilities

- `abf-container`: ZIP-based container format embedding source file and normalized markdown content, with manifest, annotations, reading sessions, and conversations
- `abf-epub-converter`: EPUB-to-markdown conversion pipeline — spine parsing, HTML-to-markdown conversion, footnote inlining, manifest generation

### Modified Capabilities

None — this is a new module.

## Impact

- New module: `core/books/src/abf/` with submodules `container`, `manifest`, `reading_session`, `annotations`, `conversations`, and `formats/epub`
- `core/books/src/lib.rs` — expose `abf` module
- `core/books/Cargo.toml` — new dependencies: `zip`, `epub` (or direct XML parsing), markdown conversion crate
- `BookFormat::ABF` and `abf_package_path` already exist in domain model — no domain changes needed

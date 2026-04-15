## Why

The desktop app currently has no real reading functionality — it renders hardcoded dummy data. The core reading engine (`AbfReader`, EPUB→ABF conversion) already works in the CLI and needs to be wired into the GPUI desktop app so there's a working native reading experience to build on.

## What Changes

- Add `abf` and `books` as path dependencies to `apps/desktop/Cargo.toml`
- Replace dummy `Book`/`Chapter` structs with a `ReaderModel` that wraps `AbfReader`
- Implement on-the-fly EPUB→ABF conversion before opening the reader
- Render real chapter content (markdown → GPUI elements) in the reader view
- Add keyboard navigation: next/prev page, next/prev chapter, toggle TOC
- Hardcode a book path for the POC (no library picker yet)

## Capabilities

### New Capabilities

- `desktop-book-reader`: Render real book content in GPUI from an `.epub` or `.abf` file, with page navigation, chapter navigation, and a TOC sidebar

### Modified Capabilities

<!-- none — no existing spec-level behavior changes -->

## Impact

- `apps/desktop/Cargo.toml`: adds `abf` and `books` path dependencies
- `apps/desktop/src/main.rs`: full rewrite to use real data model
- `apps/desktop/src/reader.rs` (new): `ReaderModel` GPUI model wrapping `AbfReader`
- `apps/desktop/src/reader_view.rs` (new): rendering logic for `RenderBlock` → GPUI elements
- No changes to `core/abf` or `core/books` — consumed as-is

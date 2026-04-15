## 1. Module Scaffolding

- [x] 1.1 Create `src/abf/mod.rs` and declare submodules: `container`, `manifest`, `reading_session`, `annotations`, `conversations`, `formats`
- [x] 1.2 Create `src/abf/formats/mod.rs` — re-export `epub` module, no traits
- [x] 1.3 Add `abf` module to `src/lib.rs`
- [x] 1.4 Add dependencies to `Cargo.toml`: `zip`, `sha2`, `uuid`, `serde_json`, `epub` parsing crate (or `roxmltree`/`quick-xml` for direct OPF parsing)

## 2. Manifest

- [x] 2.1 Define `AbfManifest`, `SourceInfo`, `BookInfo`, `FormatData`, `EpubFormatData`, `TocEntry` structs in `src/abf/manifest.rs`
- [x] 2.2 Implement `AbfManifest::new_epub(...)` — constructs manifest from EPUB metadata + spine
- [x] 2.3 Implement manifest serialization/deserialization to/from `manifest.json`

## 3. EPUB Converter

- [x] 3.1 Implement OPF parser in `src/abf/formats/epub.rs` — extract title, authors, language, description, spine order, NCX/nav titles
- [x] 3.2 Implement HTML-to-markdown converter — headings, bold, italic, lists, blockquotes, tables
- [x] 3.3 Implement footnote/endnote inlining — detect `epub:type="footnote"` and back-references, inline at point of reference as `[^n]`
- [x] 3.4 Implement image handling — strip `<img>` from markdown output, collect image paths for asset copy
- [x] 3.5 Implement unknown element fallback — extract text content, never panic
- [x] 3.6 Implement `convert_epub_to_abf_content(epub_path) -> Vec<(filename, markdown)>` — full pipeline returning ordered chapter files
- [x] 3.7 Implement asset collection — return list of image paths to copy to `source/assets/`

## 4. ABF Container

- [x] 4.1 Implement `create_abf(source_path: &Path, dest_dir: &Path) -> Result<PathBuf>` in `src/abf/container.rs`
  - Dispatches on file extension to format-specific converter
  - Builds ZIP: `source/original.*`, `content/ch-*.md`, `manifest.json`, scaffolded dirs and empty JSON files
  - Copies image assets to `source/assets/`
  - Computes SHA-256 of source file and stores in manifest
- [x] 4.2 Implement `open_abf(abf_path: &Path) -> Result<AbfHandle>` — reads and validates manifest, verifies source hash
- [x] 4.3 Implement `AbfHandle::read_manifest() -> &AbfManifest`
- [x] 4.4 Implement `AbfHandle::read_chapter(file: &str) -> Result<String>` — extracts and returns markdown content for a chapter file

## 5. Reading Session

- [x] 5.1 Define `ReadingSession`, `ReadingPosition`, `ReadingStats` structs in `src/abf/reading_session.rs`
- [x] 5.2 Implement read/write of `reading-sessions/default.json` via `AbfHandle`
- [x] 5.3 Implement progress computation: `(bytes_before_file + char_offset) / total_bytes`

## 6. Annotations

- [x] 6.1 Define `Highlight`, `Note` structs in `src/abf/annotations.rs` — fields: `id`, `file`, `start`, `end`, `text`, `created_at`
- [x] 6.2 Implement read/write of `annotations/highlights.json` and `annotations/notes.json` via `AbfHandle`

## 7. Conversations

- [x] 7.1 Implement conversation extraction to temp dir in `src/abf/conversations.rs`
- [x] 7.2 Implement sync-back from temp JSONL into ABF ZIP (atomic: write temp, rename)
- [x] 7.3 Implement `list_conversations(abf_path) -> Vec<ConversationMeta>` — reads headers only, not full content
- [x] 7.4 Implement temp dir cleanup on `AbfHandle` drop

## 8. Tests

- [x] 8.1 Unit test: OPF metadata extraction from a sample EPUB
- [x] 8.2 Unit test: HTML-to-markdown conversion — headings, lists, tables, footnote inlining
- [x] 8.3 Integration test: `create_abf` with a real EPUB — verify ZIP structure, manifest fields, chapter count
- [x] 8.4 Integration test: source hash verification on `open_abf`
- [x] 8.5 Unit test: reading position round-trip (write → read back)
- [x] 8.6 Unit test: highlight round-trip (write → read back)

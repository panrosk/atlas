## Context

The ABF format (Atlas Book Format) is a ZIP-based container holding markdown content, a manifest, reading sessions, and annotations. It was built inside `core/books` as the internal representation for EPUB and PDF files. The reader, paginator, and CLI all depend on it.

RSS/Atom feeds are a new content source that should produce readable `.abf` files. They are not books — they have different metadata, different storage, and different ingestion logic (HTTP fetch instead of local file conversion). Keeping ABF in `core/books` would force `core/feeds` to depend on the book domain, which is wrong.

Current layout:
```
core/books/src/abf/   ← ABF runtime + epub/pdf converters all mixed together
```

Target layout:
```
core/abf/             ← ABF runtime only (format-agnostic)
core/books/           ← depends on core/abf; owns epub/pdf converters
core/feeds/           ← depends on core/abf; owns rss/atom converter + fetcher
```

## Goals / Non-Goals

**Goals:**
- Extract ABF runtime into `core/abf` with no book-domain types in its public API
- `core/books` continues to work identically after the move (only import paths change)
- `core/feeds` fetches RSS 2.0 and Atom 1.0 feeds and produces `.abf` files
- Full article content: use embedded HTML if present, else fetch linked page and extract body
- Feeds stored in a dedicated `feeds_path` directory (default `~/.atlas/feeds/`)
- `atlas read` works on feed `.abf` files with zero reader changes

**Non-Goals:**
- CLI `atlas feed` command (deferred)
- Feed subscription / update-in-place model (deferred)
- Podcast/audio feed support
- Authentication for private feeds

## Decisions

### D1: `core/abf` is a standalone crate, not a re-export from `core/books`

**Decision**: Move the files physically. `core/books` adds `abf = { path = "../abf" }` and updates import paths.

**Why**: A re-export wrapper would keep the circular smell and confuse future contributors. Physical separation makes the boundary explicit and enforces it at the compiler level.

**Alternative considered**: Keep ABF in `core/books`, have `core/feeds` depend on `core/books`. Rejected — it pulls in epub/pdf/sqlite deps into feeds for no reason.

---

### D2: `core/abf` public API surface

**Decision**: Export from `core/abf`:
- `abf::container::{create_abf_from_content, open_abf, AbfHandle, AbfContent}`
- `abf::manifest::{AbfManifest, SourceInfo, FormatData, RssFormatData, EpubFormatData, PdfFormatData, TocEntry, BookInfo}`
- `abf::reader::{AbfReader, ChapterInfo}`
- `abf::reading_session::{ReadingSession, ReadingPosition, compute_progress}`
- `abf::annotations::{AnnotationStore, Highlight, Note}`

`create_abf_from_content` takes a generic `AbfContent` struct (chapters, manifest, optional source bytes, optional assets) — this is the write path shared by books and feeds.

**Why**: Books and feeds both need to write ABF. Instead of duplicating the ZIP-writing logic, `container.rs` exposes a content-driven API. Format-specific converters (epub, pdf, rss) produce `AbfContent`, container writes it.

---

### D3: `core/feeds` internal model — unified `ParsedFeed`

**Decision**: RSS and Atom parsers both normalize into an internal `ParsedFeed` / `ParsedItem`. Detection sniffs the XML root tag (`<rss` → RSS 2.0, `<feed` → Atom 1.0).

```
ParsedFeed { title, feed_url, home_url, fetched_at, format, items[] }
ParsedItem { title, url, pub_date, summary, content_html }
```

**Why**: The converter (`ParsedFeed → AbfContent`) is written once. Adding future formats (JSON Feed, etc.) only requires a new parser, not a new converter.

---

### D4: Article content resolution strategy

**Decision**: Per item, in priority order:
1. `content_html` present in feed → `HtmlToMarkdown(content_html)`
2. `url` present → `reqwest::get(url)` → extract `<article>` or `<main>` via `scraper` → `HtmlToMarkdown`
3. `summary` present → use as markdown paragraph
4. Neither → `"[no content available]"` placeholder

**Why**: Maximizes readable content without requiring full-page fetch for feeds that already embed content (Substack, many blogs). Graceful degradation to summary avoids empty chapters.

---

### D5: ABF manifest extension for RSS

**Decision**: Add `rss: Option<RssFormatData>` to `FormatData`:

```rust
pub struct RssFormatData {
    pub feed_url: String,
    pub feed_title: String,
    pub home_url: Option<String>,
    pub fetched_at: String,      // ISO 8601
    pub feed_format: String,     // "rss2" | "atom"
    pub toc: Vec<TocEntry>,      // one per item
}
```

Source stored as `source/feed.xml` (raw XML). Each item → `content/item-NNN.md`.

**Why**: Consistent with how epub/pdf extend `FormatData`. The reader needs no changes — it reads chapters in order, TOC is built from `toc` entries.

---

### D6: `feeds_path` config — default and creation

**Decision**: Default `~/.atlas/feeds/`. Added to `shared::config::Storage` with a `serde(default)` pointing to the home-relative path. Directory created on first write by `core/feeds`, not by config loading.

**Why**: Lazy creation avoids creating directories for users who never use feeds.

---

### D7: Fetch is async

**Decision**: `core/feeds` public API is `async`. `create_abf_from_feed_url(url: &str, dest: &Path) -> Result<PathBuf>`.

**Why**: HTTP fetches (feed XML + per-article pages) are I/O-bound. Blocking is fine for a single serial fetch but async keeps it composable with the tokio runtime already used by the CLI.

## Risks / Trade-offs

- **Import path churn** → All `books::abf::` references in CLI and tests must be updated to `abf::`. Mechanical but must be complete or it won't compile. Mitigated by compiler errors guiding the migration.
- **Article fetch reliability** → External pages may 404, block scrapers, or have no `<article>` tag. Mitigation: fall through to summary; never panic on fetch failure.
- **Large feeds** → A feed with 100 items × full articles could be slow and produce large `.abf` files. Not a concern for initial implementation; can add `--limit N` to the CLI command later.
- **RSS `content:encoded` vs Atom `content`** → Different namespace/tag names for the same concept. Mitigation: handled per-parser before normalizing into `ParsedItem.content_html`.

## Migration Plan

1. Create `core/abf` crate, copy files from `core/books/src/abf/` (all except `formats/`), update internal `crate::abf::` paths to `crate::`.
2. Update `core/books`: delete `src/abf/`, add `abf` dep, update `src/services/book.rs` and `src/lib.rs` import paths, move `formats/` to `src/converters/`.
3. Update `apps/cli` import paths (`books::abf::` → `abf::`), add `abf` dep.
4. Update `core/books/tests/abf_tests.rs` import paths.
5. Verify workspace compiles cleanly.
6. Create `core/feeds` crate with domain model, parsers, fetcher, converter.
7. Add `feeds_path` to `shared::config`.
8. Wire `workspace Cargo.toml` members.

## Open Questions

- None blocking implementation.

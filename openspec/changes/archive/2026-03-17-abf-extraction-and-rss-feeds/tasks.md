## 1. Create core/abf crate

- [x] 1.1 Add `core/abf` to workspace `Cargo.toml` members
- [x] 1.2 Create `core/abf/Cargo.toml` with deps: `serde`, `serde_json`, `anyhow`, `zip`, `sha2`, `chrono`, `uuid`
- [x] 1.3 Copy `core/books/src/abf/manifest.rs` → `core/abf/src/manifest.rs`; add `RssFormatData` struct and `rss: Option<RssFormatData>` to `FormatData`
- [x] 1.4 Copy `core/books/src/abf/annotations.rs` → `core/abf/src/annotations.rs`; fix internal imports
- [x] 1.5 Copy `core/books/src/abf/conversations.rs` → `core/abf/src/conversations.rs`; fix internal imports
- [x] 1.6 Copy `core/books/src/abf/reading_session.rs` → `core/abf/src/reading_session.rs`; fix internal imports
- [x] 1.7 Copy `core/books/src/abf/reader.rs` → `core/abf/src/reader.rs`; fix internal imports (`crate::abf::` → `crate::`)
- [x] 1.8 Copy `core/books/src/abf/container.rs` → `core/abf/src/container.rs`; remove epub/pdf converter calls; introduce `AbfContent` struct and `create_abf_from_content(content: AbfContent, dest: &Path)` as the generic write path
- [x] 1.9 Write `core/abf/src/lib.rs` exporting all public types
- [x] 1.10 Verify `core/abf` compiles in isolation (`cargo check -p abf`)

## 2. Update core/books to use core/abf

- [x] 2.1 Add `abf = { path = "../abf" }` to `core/books/Cargo.toml`; remove `sha2`, `zip` deps if no longer needed directly
- [x] 2.2 Delete `core/books/src/abf/` directory
- [x] 2.3 Rename `core/books/src/abf/formats/` → `core/books/src/converters/`; update `mod.rs`
- [x] 2.4 Update `core/books/src/converters/epub.rs`: change `crate::abf::manifest::` imports → `abf::manifest::`; make `convert_epub_to_abf_content` return `abf::container::AbfContent`
- [x] 2.5 Update `core/books/src/converters/pdf.rs`: same import changes; return `AbfContent`
- [x] 2.6 Update `core/books/src/services/book.rs`: `crate::abf::` → `abf::`, use `abf::container::create_abf_from_content`
- [x] 2.7 Update `core/books/src/lib.rs`: remove `pub mod abf`; add `pub use abf::{AbfReader, ChapterInfo};`
- [x] 2.8 Verify `core/books` compiles (`cargo check -p books`)

## 3. Update CLI and tests

- [x] 3.1 Add `abf = { path = "../../core/abf" }` to `apps/cli/Cargo.toml`
- [x] 3.2 Update `apps/cli/src/commands/read.rs`: `books::abf::container::` → `abf::container::`, `books::AbfReader` → `abf::AbfReader`
- [x] 3.3 Update `core/books/tests/abf_tests.rs`: all `books::abf::` → `abf::`
- [x] 3.4 Run `cargo check --workspace` and fix any remaining import errors
- [x] 3.5 Run `cargo test -p abf -p books` to verify existing tests pass

## 4. feeds_path config

- [x] 4.1 Add `feeds_path: PathBuf` to `shared::config::Storage` with `#[serde(default = "default_feeds_path")]`
- [x] 4.2 Implement `default_feeds_path()` returning `~/.atlas/feeds/` using the `home` crate already in `shared`
- [x] 4.3 Verify existing config files without `feeds_path` deserialize without error

## 5. Create core/feeds crate

- [x] 5.1 Add `core/feeds` to workspace `Cargo.toml` members
- [x] 5.2 Create `core/feeds/Cargo.toml` with deps: `abf`, `shared` (html feature), `reqwest` (async, rustls-tls), `rss`, `atom_syndication`, `scraper`, `tokio`, `anyhow`, `chrono`, `serde`, `serde_json`
- [x] 5.3 Create `core/feeds/src/domain/feed.rs` with `ParsedFeed` and `ParsedItem` structs
- [x] 5.4 Create `core/feeds/src/formats/detect.rs`: sniff XML root tag, return `FeedFormat::Rss2 | Atom`
- [x] 5.5 Create `core/feeds/src/formats/rss.rs`: parse RSS 2.0 XML into `ParsedFeed`, capture `content:encoded` into `ParsedItem.content_html`
- [x] 5.6 Create `core/feeds/src/formats/atom.rs`: parse Atom 1.0 XML into `ParsedFeed`, capture `<content>` into `ParsedItem.content_html`
- [x] 5.7 Create `core/feeds/src/fetcher.rs`: async `fetch_feed_xml(url) -> Result<String>` and `fetch_article_html(url) -> Result<String>` using `reqwest`
- [x] 5.8 Create `core/feeds/src/extractor.rs`: `extract_article_body(html: &str) -> Option<String>` — tries `<article>` then `<main>` via `scraper`
- [x] 5.9 Create `core/feeds/src/converter.rs`: `convert_feed_to_abf_content(feed: &ParsedFeed, fetcher: &Fetcher) -> Result<AbfContent>` — per item: content_html → HtmlToMarkdown, else fetch+extract → HtmlToMarkdown, else summary, else placeholder
- [x] 5.10 Create `core/feeds/src/lib.rs`: expose `pub async fn create_abf_from_feed_url(url: &str, dest_dir: &Path) -> Result<PathBuf>`; slugify feed title + date for filename; create `dest_dir` if missing; call `container::create_abf_from_content`
- [x] 5.11 Verify `core/feeds` compiles (`cargo check -p feeds`)

## 6. Integration check

- [x] 6.1 Run `cargo check --workspace` — clean build
- [x] 6.2 Run `cargo test --workspace` — all existing tests pass
- [x] 6.3 Manual smoke test: call `feeds::create_abf_from_feed_url` with a real RSS URL (e.g. Hacker News), open resulting `.abf` with `atlas read`

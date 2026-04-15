## 1. Setup `core/web-extraction/` crate

- [x] 1.1 Create `core/web-extraction/` directory structure (`src/`, `Cargo.toml`)
- [x] 1.2 Add dependencies: `scraper`, `reqwest`, `url`, `anyhow`, `serde`, `tokio` (dev)
- [x] 1.3 Create `src/lib.rs` with module declarations
- [x] 1.4 Verify crate compiles (`cargo build -p web-extraction`)

## 2. Core types and trait

- [x] 2.1 Define `ExtractedPage` struct with all fields (title, author, content_html, etc.)
- [x] 2.2 Define `WebExtractor` trait with `matches_url`, `can_extract`, `extract`, `needs_api`
- [x] 2.3 Define `ExtractionError` enum (NetworkError, ExtractionFailed, Paywalled, etc.) — using anyhow::Result instead

## 3. ExtractorRegistry

- [x] 3.1 Implement `ExtractorRegistry::new()`
- [x] 3.2 Implement `ExtractorRegistry::register()` (adds to extractors Vec)
- [x] 3.3 Implement `ExtractorRegistry::find_extractor()` — walks extractors, returns first `can_extract()=true`
- [x] 3.4 Implement `Default` for `ExtractorRegistry` with GenericExtractor registered last

## 4. GenericExtractor — entry point detection

- [x] 4.1 Define `ENTRY_POINT_SELECTORS` priority list (article, main, .post-content, .article-content, etc.)
- [x] 4.2 Implement `find_entry_point()` — iterates selectors, scores by priority position, returns top candidate
- [x] 4.3 Implement retry logic for word count < 200 (relax partial selectors) and < 50 (relax hidden elements)

## 5. GenericExtractor — content scoring

- [x] 5.1 Implement `ContentScorer::score_element()` — text density, paragraph count, link density, class bonuses
- [x] 5.2 Implement `score_and_remove()` for non-content blocks — implemented via regex-based HTML string cleanup
- [x] 5.3 Define `NON_CONTENT_PATTERNS` (ad-, sidebar, nav, footer, widget class regexes)
- [x] 5.4 Define `EXACT_SELECTORS` to remove (scripts, styles, ads, nav, sidebar, footer, hidden elements)

## 6. GenericExtractor — content pattern cleanup

- [x] 6.1 Implement hero header removal (time element near content start) — simplified approach
- [x] 6.2 Implement byline removal (short elements with date pattern near h1) — simplified approach
- [x] 6.3 Implement trailing thin section removal — simplified approach
- [x] 6.4 Implement boilerplate sentence removal (appeared in..., originally published in...)
- [x] 6.5 Implement `extract()` method tying all stages together

## 7. MetadataExtractor

- [x] 7.1 Define `PageMetadata` struct
- [x] 7.2 Implement schema.org JSON-LD parsing (`<script type="application/ld+json">`)
- [x] 7.3 Implement og: meta tag extraction (og:title, og:author, og:published_time, og:image)
- [x] 7.4 Implement twitter: card meta tag extraction as fallback
- [x] 7.5 Implement `<title>` element and `<time datetime>` fallback
- [x] 7.6 Implement title cleaning (strip "Title | Site Name" patterns)
- [x] 7.7 Implement `extract_metadata()` returning `PageMetadata`

## 8. SubstackExtractor

- [x] 8.1 Implement `matches_url()` — matches `*.substack.com`
- [x] 8.2 Implement `can_extract()` — confirms presence of article content structure
- [x] 8.3 Implement `extract()` — strips newsletter modal selectors, delegates to GenericExtractor
- [x] 8.4 Register in `ExtractorRegistry::default()` before GenericExtractor

## 9. TwitterExtractor

- [x] 9.1 Implement `matches_url()` — matches `twitter.com/*/status/*` and `x.com/*/status/*`
- [x] 9.2 Implement `can_extract()` — confirms tweet article elements exist
- [x] 9.3 Implement `extract()` — walks tweet DOM tree, extracts full thread content
- [x] 9.4 Register in `ExtractorRegistry::default()` before GenericExtractor

## 10. Bookmarks integration

- [x] 10.1 Add `web-extraction` dependency to `core/bookmarks/Cargo.toml`
- [x] 10.2 Refactor `BookmarkService::fetch_and_archive()` to use `ExtractorRegistry`
- [x] 10.3 Replace inline `extract_metadata()` call with `MetadataExtractor::extract()`
- [x] 10.4 Replace inline `extract_article_body()` with `GenericExtractor` via registry
- [x] 10.5 Verify `cargo test -p bookmarks` still passes

## 11. Feeds integration (optional)

- [x] 11.1 Add `web-extraction` dependency to `core/feeds/Cargo.toml`
- [x] 11.2 Refactor `core/feeds/src/extractor.rs` to use `GenericExtractor` (or registry)
- [x] 11.3 Verify `cargo test -p feeds` still passes

## 12. Formatting and linting

- [x] 12.1 Run `cargo fmt` on `core/web-extraction/`
- [x] 12.2 Run `cargo clippy -- -D warnings` on `core/web-extraction/`
- [x] 12.3 Run `cargo build` for full workspace to check integration

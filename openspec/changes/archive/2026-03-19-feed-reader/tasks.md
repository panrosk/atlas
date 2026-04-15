## 1. core/feeds — Domain and Storage

- [x] 1.1 Add `FeedMetadata` struct to `core/feeds/src/domain/` (feed_url, title, description, home_url, format, slug, added_at, last_fetched_at, fetch_count, article_count, tags, read_articles)
- [x] 1.2 Add `ArticleSummary` struct to `core/feeds/src/domain/` (id, slug, title, published_at, abf_path)
- [x] 1.3 Create `core/feeds/src/store.rs` with `FeedStore` struct and `feeds_root: PathBuf`
- [x] 1.4 Implement `FeedStore::add_feed(url) -> Result<FeedMetadata>` — fetch XML, parse, resolve unique slug, write metadata.json, call fetch_feed
- [x] 1.5 Implement `FeedStore::load_metadata(slug) -> Result<FeedMetadata>` and `save_metadata`
- [x] 1.6 Implement `FeedStore::list_feeds() -> Result<Vec<FeedMetadata>>` — scan feeds_root for subdirs with metadata.json
- [x] 1.7 Implement `FeedStore::article_exists(slug, article_id) -> bool`
- [x] 1.8 Implement `FeedStore::list_articles(slug) -> Result<Vec<ArticleSummary>>` — scan articles/ dir, read each ABF manifest for title/date
- [x] 1.9 Implement `FeedStore::mark_read(slug, article_id)` and `mark_unread`
- [x] 1.10 Implement `FeedStore::remove_feed(slug)` — delete folder recursively
- [x] 1.11 Expose `FeedStore` and domain types from `core/feeds/src/lib.rs`

## 2. core/feeds — Per-article Converter

- [x] 2.1 Add `convert_item_to_abf_content(feed: &ParsedFeed, item: &ParsedItem) -> Result<AbfContent>` in `converter.rs`
- [x] 2.2 Implement article slug derivation: `slugify(item.id)` → `slugify(item.url)` → `slugify(item.title)`
- [x] 2.3 Implement `FeedStore::fetch_feed(slug) -> Result<FetchResult>` — fetch XML, iterate items, skip existing, convert+write new ABFs, update metadata

## 3. apps/cli — AppContext and Wiring

- [x] 3.1 Add `feeds_path: PathBuf` to `AppContext` in `commands/mod.rs`, populated from `config.storage.feeds_path`
- [x] 3.2 Create `apps/cli/src/commands/feeds.rs` with `Feeds` struct implementing `AppCommand`
- [x] 3.3 Wire `atlas feeds` subcommand into `main.rs` / command router

## 4. apps/cli — feeds subcommands

- [x] 4.1 Implement `atlas feeds add <url>` — calls `FeedStore::add_feed`, prints summary
- [x] 4.2 Implement `atlas feeds list` — calls `FeedStore::list_feeds`, renders table (slug, title, url, articles, last fetched)
- [x] 4.3 Implement `atlas feeds fetch [name]` — one feed or all; prints per-feed new article count
- [x] 4.4 Implement `atlas feeds remove <name>` — confirmation prompt, calls `FeedStore::remove_feed`

## 5. apps/cli — Feed Reader TUI

- [x] 5.1 Create `FeedReaderState` enum with `FeedPicker`, `ArticleList`, `ArticleContent` variants
- [x] 5.2 Implement feed picker screen — list of feeds, arrow key navigation, Enter to open article list
- [x] 5.3 Implement article list screen — render articles with title, date, read/unread indicator; arrow keys navigate, Enter opens article, `u` toggles unread
- [x] 5.4 Implement article content screen — open article ABF via `AbfReader`, render full content, arrow keys scroll line by line, Page Up/Down scroll by page, `q`/Escape returns to list
- [x] 5.5 Implement `atlas feeds read [name]` — if name given skip picker, else show picker; launch TUI
- [x] 5.6 Handle edge cases: no feeds subscribed, feed not found, article ABF missing

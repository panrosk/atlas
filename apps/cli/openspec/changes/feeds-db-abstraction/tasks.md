## 1. feeds crate — Repository layer

- [x] 1.1 Add `sqlx` and `uuid` dependencies to `core/feeds/Cargo.toml`
- [x] 1.2 Create `core/feeds/src/repository/migrations/001_feeds_schema.sql` with `feeds` table, unique index on `feed_url`, index on `slug`
- [x] 1.3 Create `core/feeds/src/repository/init.rs` with `init_database(pool)` and `create_in_memory_database()` (mirrors books pattern)
- [x] 1.4 Define `FeedRepository` trait in `core/feeds/src/repository/mod.rs` with: `insert`, `get_by_url`, `get_by_slug`, `list_all`, `delete`, `update_counts`, `mark_read`, `mark_unread`
- [x] 1.5 Implement `FeedSqlite` struct in `core/feeds/src/repository/mod.rs` with `with_pool(pool)` constructor
- [x] 1.6 Implement all `FeedRepository` methods on `FeedSqlite` using `sqlx` queries

## 2. feeds crate — Strip FeedStore to file I/O only

- [x] 2.1 Remove `load_metadata`, `save_metadata`, `list_feeds`, `mark_read`, `mark_unread` from `core/feeds/src/store.rs`
- [x] 2.2 Remove `FeedMetadata` ownership from `FeedStore` — it no longer reads or writes JSON
- [x] 2.3 Keep (and expose cleanly): `feed_dir`, `articles_dir`, `article_path`, `article_exists`, `create_article_dirs`, `remove_feed_dir`, `open_article`
- [x] 2.4 Remove `resolve_unique_slug` from `FeedStore` (slug resolution moves to `FeedService`)

## 3. feeds crate — FeedService

- [x] 3.1 Create `core/feeds/src/services/feed_service.rs` with `FeedService<R: FeedRepository>` holding `repository: R` and `store: FeedStore`
- [x] 3.2 Implement `add_feed(url)`: check DB by `feed_url` → error "already subscribed to '<title>' (slug: <slug>)" if exists → fetch XML → parse → resolve unique slug → write ABF files via `FeedStore` → INSERT into DB → return `FeedMetadata`
- [x] 3.3 Implement `fetch_feed(slug)`: load from DB → fetch XML → parse → write new ABF files (skip existing) → UPDATE DB counts/timestamps → return `FetchResult`
- [x] 3.4 Implement `fetch_all()`: call `fetch_feed` for each slug in `list_feeds()`
- [x] 3.5 Implement `list_feeds()`: SELECT from DB ordered by title
- [x] 3.6 Implement `remove_feed(slug)`: DELETE from DB + `FeedStore::remove_feed_dir`
- [x] 3.7 Implement `list_articles(slug)`: delegate to `FeedStore` (filesystem scan of ABF files, unchanged)
- [x] 3.8 Implement `mark_read(slug, article_id)` and `mark_unread(slug, article_id)` delegating to `FeedRepository`
- [x] 3.9 Add `pub use` exports in `core/feeds/src/services/mod.rs`

## 4. feeds crate — Update lib.rs exports

- [x] 4.1 Add `pub mod repository` and `pub mod services` to `core/feeds/src/lib.rs`
- [x] 4.2 Re-export `FeedService`, `FeedSqlite`, `init_database` from `core/feeds/src/lib.rs`
- [x] 4.3 Keep existing re-exports (`FeedStore`, `FetchResult`, `ArticleSummary`, `FeedMetadata`, `derive_article_slug`, `open_article`)

## 5. CLI — Wire FeedService into AppContext

- [x] 5.1 Add `feeds` crate dependency to `apps/cli/Cargo.toml` if not already importing `init_database`
- [x] 5.2 In `apps/cli/src/commands/mod.rs`: add `use feeds::{FeedService, FeedSqlite, init_database as init_feeds_database}`
- [x] 5.3 Call `init_feeds_database(&pool).await?` in `AppContext::new()`
- [x] 5.4 Replace `feeds_path: PathBuf` field with `feed_service: Arc<FeedService<FeedSqlite>>` in `AppContext`
- [x] 5.5 Construct `FeedSqlite::with_pool(&pool)` and `FeedStore::new(feeds_path)` then build `FeedService::new(repo, store)` in `AppContext::new()`

## 6. CLI — Update feeds command

- [x] 6.1 In `apps/cli/src/commands/feeds.rs`: remove `FeedStore::new(ctx.feeds_path)` construction
- [x] 6.2 Replace all `store.add_feed(...)` calls with `ctx.feed_service.add_feed(...)`
- [x] 6.3 Replace all `store.list_feeds()` calls with `ctx.feed_service.list_feeds()`
- [x] 6.4 Replace all `store.fetch_feed(...)` calls with `ctx.feed_service.fetch_feed(...)`
- [x] 6.5 Replace all `store.remove_feed(...)` calls with `ctx.feed_service.remove_feed(...)`
- [x] 6.6 Replace `store.list_articles(...)` calls with `ctx.feed_service.list_articles(...)`
- [x] 6.7 Replace `store.mark_read(...)` / `store.mark_unread(...)` with feed service equivalents
- [x] 6.8 Handle the new "already subscribed" error in `cmd_add` — print the error message and exit cleanly

## 7. Verification

- [x] 7.1 `cargo build -p feeds` compiles without errors
- [x] 7.2 `cargo build -p cli` compiles without errors
- [ ] 7.3 `atlas feeds add <url>` subscribes and shows article count
- [ ] 7.4 `atlas feeds add <url>` a second time prints "already subscribed to ..." error
- [ ] 7.5 `atlas feeds list` returns subscriptions from DB (no `metadata.json` files present)
- [ ] 7.6 `atlas feeds fetch <slug>` fetches new articles and updates DB counts
- [ ] 7.7 `atlas feeds remove <slug>` removes DB row and feed directory

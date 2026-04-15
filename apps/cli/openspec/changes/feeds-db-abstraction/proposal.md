## Why

Feeds metadata currently lives in per-feed `metadata.json` files, making it impossible to query, inconsistent with the books architecture, and unable to detect duplicate subscriptions. Moving to SQLite-backed storage gives feeds the same persistence guarantees as books.

## What Changes

- **NEW**: `FeedRepository` trait and `FeedSqlite` implementation in `core/feeds/repository/`
- **NEW**: `FeedService` in `core/feeds/services/` — orchestrates fetch, dedup, and DB writes
- **NEW**: SQLite migration for `feeds` table in `atlas.db`
- **MODIFIED**: `FeedStore` stripped to pure file I/O (ABF read/write, directory layout only) — removes all JSON metadata ownership
- **MODIFIED** **BREAKING**: `AppContext` replaces `feeds_path: PathBuf` with `feed_service: Arc<FeedService<FeedSqlite>>`
- **MODIFIED**: `atlas feeds add <url>` now errors with "already subscribed" if the URL is already in the DB
- **REMOVED**: Per-feed `metadata.json` files as a persistence mechanism

## Capabilities

### New Capabilities

- `feed-subscription`: Subscribe, list, remove, and fetch RSS/Atom feeds with full SQLite persistence and duplicate URL detection

### Modified Capabilities

- (none — feeds had no prior spec)

## Impact

- `core/feeds/`: new `repository/` and `services/` modules; `store.rs` reduced to file I/O
- `apps/cli/src/commands/mod.rs`: `AppContext::new()` gains `init_feeds_database` + `FeedService` setup
- `apps/cli/src/commands/feeds.rs`: all `FeedStore` usage replaced with `ctx.feed_service`
- `core/feeds/Cargo.toml`: gains `sqlx`, `uuid` dependencies (already present in books crate)
- Existing `~/.atlas/feeds/` directory structure preserved; ABF files unchanged

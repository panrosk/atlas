## Context

Feeds currently use `FeedStore` — a file-based struct that owns both metadata persistence (`metadata.json` per feed) and file operations (ABF articles on disk). All other domains (books, highlights, datasources) use SQLite via `atlas.db` with a repository + service layer. Feeds are the only domain without DB backing, making them inconsistent, unqueryable, and unable to detect duplicate subscriptions.

The books crate is the direct reference architecture:
```
books: BookRepository (trait) → BookSqlite (impl) → BookService (orchestration) → LocalFileStorage (files)
feeds: FeedRepository (trait) → FeedSqlite (impl) → FeedService (orchestration) → FeedStore (files)
```

## Goals / Non-Goals

**Goals:**
- `feed_url` as the authoritative identity for a feed (unique constraint in DB)
- `atlas feeds add <url>` returns an error if URL already exists in DB
- All feed metadata state owned by SQLite; `FeedStore` does file I/O only
- `AppContext` wires `FeedService` the same way it wires `BookService`
- Existing ABF article files on disk are untouched

**Non-Goals:**
- Migrating existing `metadata.json` files to DB (no migration path needed — clean install)
- Changing the ABF article format or fetch pipeline
- Adding new feed features beyond the existing command set

## Decisions

### D1: DB owns all state, files are content artifacts

`FeedStore` loses `load_metadata`, `save_metadata`, `list_feeds`, `mark_read`, `mark_unread`. It keeps only:
- `feed_dir(slug)`, `articles_dir(slug)`, `article_path(slug, article_slug)`
- `article_exists(slug, article_slug)`
- `create_article_dirs(slug)` (was implicit in `add_feed`)
- `remove_feed_dir(slug)` (was `remove_feed`)
- `open_article(path)`

**Why**: Dual-write (DB + JSON) creates consistency risk. Single source of truth is simpler. Books set this precedent.

**Alternative considered**: Keep JSON as source of truth, use DB as a read cache. Rejected — cache invalidation is unnecessary complexity when DB writes are cheap.

### D2: `FeedSqlite` stores `read_articles` as a JSON column

```sql
read_articles_json TEXT NOT NULL DEFAULT '[]'
```

Same pattern as `tags_json` in books (`metadata_json` blob). Read state is user-specific, low-cardinality, and always read/written as a whole list.

**Alternative considered**: Separate `feed_read_articles` junction table. Rejected — over-engineered for the current scale. Can be promoted later.

### D3: `slug` uniqueness enforced by DB, derived at insert time

`FeedService::add_feed` derives slug from title, checks `SELECT COUNT(*) FROM feeds WHERE slug = ?`, appends `-N` counter if needed — same logic as current `resolve_unique_slug`. The DB has `UNIQUE` on `slug` as a safety net.

**Why**: Slug is still needed for file paths (`feeds/<slug>/articles/`). URL uniqueness is the primary dedup; slug uniqueness is secondary (two different feeds could have the same title).

### D4: `FeedService` is generic over `FeedRepository`

```rust
pub struct FeedService<R: FeedRepository> {
    repository: R,
    store: FeedStore,
}
```

Mirrors `BookService<R: BookRepository, F: FileRepository>`. Enables testing with an in-memory repo.

### D5: `init_feeds_database` added to `AppContext::new()`

Follows the exact pattern of `init_books_database`, `init_highlights_database`, `init_datasources_database`. No new wiring strategy needed.

## Risks / Trade-offs

- **Existing installations lose their feed data** — `metadata.json` files are not migrated. Users need to re-subscribe. Acceptable given this is a pre-1.0 tool with no migration promise. → No mitigation needed.
- **`read_articles_json` grows unbounded** — every article ID ever read is stored in an array per feed. For high-volume feeds over years this could bloat. → Acceptable now; can be normalized later.
- **`FeedStore` becomes very thin** — risk of it being seen as unnecessary indirection. → Kept for symmetry with `LocalFileStorage` and to isolate file I/O from DB logic in tests.

## Migration Plan

No data migration. This is a clean-break refactor:

1. Implement `core/feeds/repository/` and `core/feeds/services/`
2. Strip `FeedStore` to file I/O only
3. Update `core/feeds/lib.rs` exports
4. Update `AppContext` to wire `FeedService`
5. Update `apps/cli/src/commands/feeds.rs` to use `ctx.feed_service`

Existing `~/.atlas/feeds/<slug>/articles/*.abf` files are unaffected. Feed subscriptions must be re-added.

## Open Questions

- (none — design is fully determined)

## Context

Atlas has a working ABF pipeline for books (EPUB/PDF → ABF zip) and a TUI reader (`apps/cli/src/commands/read.rs`). The `core/feeds` crate already fetches RSS/Atom and converts entire feeds to a single multi-chapter ABF. The config already has `storage.feeds_path → ~/.atlas/feeds`. What's missing is the per-article storage layout, feed subscription management, and a feed-specific TUI.

## Goals / Non-Goals

**Goals:**
- Subscribe to feeds and persist per-article ABF files under `~/.atlas/feeds/<slug>/articles/`
- `metadata.json` as single source of truth for feed config and read state
- CLI commands: `add`, `list`, `fetch`, `read`, `remove`
- Feed reader TUI with article list + full-scroll article content view
- Article deduplication across fetches (by article ID)

**Non-Goals:**
- Feed sync scheduling / background daemon
- Full-text search across articles
- Importing feeds from OPML
- Offline image caching for article assets

## Decisions

### 1. Per-article ABF vs single snapshot ABF

**Decision**: One `.abf` per article.

Each article is saved as `articles/<article-slug>.abf` containing a single chapter. This enables individual read/unread tracking, persistent article access across fetches, and reuse of the existing `AbfReader` without modification.

Alternatives considered: one ABF per fetch snapshot (simpler, but no per-article state or deduplication).

### 2. Read state location

**Decision**: `metadata.json` owns a `read_articles: Vec<String>` (article IDs).

Keeping read state in the feed's metadata file means the article list screen can show read/unread without opening every ABF. It also enables bulk operations (mark all read). Article ABFs remain pure content with no mutable state.

Alternatives considered: a `read.json` sidecar inside each ABF (more self-contained but requires opening every file to build the list view).

### 3. Article identity and slugification

**Decision**: Article slug = `slugify(item.id)`, falling back to `slugify(item.url)`, then `slugify(item.title)`.

The `ParsedItem.id` field (from RSS `<guid>` or Atom `<id>`) is the canonical identity for deduplication. The slug is used as the ABF filename. Collision within a feed is handled by appending `-2`, `-3`.

### 4. Feed folder naming

**Decision**: Feed folder = `slugify(feed.title)`. Conflicts resolved with `-2`, `-3` suffix. Slug stored in `metadata.json` so it's stable after rename.

### 5. Article content reader

**Decision**: Reuse `AbfReader` as-is for content rendering. Feed article reader wraps it but disables pagination — displays full article content with line-by-line scroll (arrow keys). No reading session persistence for articles.

The TUI has two states:
```
FeedReaderState
  ArticleList    ← scans articles/, reads metadata.json for read flags
  ArticleContent ← opens one .abf via AbfReader, scrolls line by line
```

### 6. FeedStore

**Decision**: New `core/feeds/src/store.rs` owns all filesystem operations for the feeds folder layout.

```
FeedStore
  feeds_root: PathBuf
  ─────────────────────────────────────────
  add_feed(url) → FeedMetadata
  load_metadata(slug) → FeedMetadata
  save_metadata(metadata)
  list_feeds() → Vec<FeedMetadata>
  fetch_feed(slug) → FetchResult   ← new articles written, count returned
  article_exists(slug, article_id) → bool
  list_articles(slug) → Vec<ArticleSummary>
  mark_read(slug, article_id)
  remove_feed(slug)
```

### 7. Converter split

**Decision**: Add `convert_item_to_abf_content(feed, item) -> AbfContent` alongside the existing `convert_feed_to_abf_content`. The existing function is preserved for any callers that still want a full-feed snapshot.

## Risks / Trade-offs

- **Slug collisions across feeds** → mitigated by `-2`/`-3` suffix + slug stored in metadata
- **Article ID instability** (some feeds use URLs as IDs, which can change) → deduplication may miss re-fetched articles; acceptable for now
- **Large feeds** (100+ items per fetch) → first `add` fetch could be slow due to article page fetching; no mitigation planned, acceptable
- **metadata.json write races** (two concurrent fetches) → not a concern for CLI tool; no locking needed

## Open Questions

- Should `atlas feeds read` with no argument show a feed picker TUI (like the book grid), or require a feed name? (Lean: feed picker for consistency with book grid UX.)
- Should removed feeds delete the `articles/` folder or archive it? (Lean: delete with a confirmation prompt.)

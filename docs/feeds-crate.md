# Feeds Crate - RSS/Atom Management

**Purpose:** Subscribe to RSS/Atom feeds, fetch articles, convert to ABF format, store locally.

## Key Models

| Struct | Purpose |
|--------|---------|
| `ParsedFeed` | Unified model for RSS/Atom (title, items, format) |
| `ParsedItem` | Single article (id, title, url, content_html, summary, author, date) |
| `FeedMetadata` | Persisted subscription with stats, tags, read tracking |
| `FeedStore` | File I/O for feed/article directories |

## Processing Pipeline

```
add_feed(url)
    ↓
HTTP GET with custom user-agent
    ↓
detect_format(xml) → RSS 2.0 or Atom
    ↓
parse_rss2() or parse_atom() → ParsedFeed
    ↓
For each item: resolve content cascade:
  1. Use embedded content_html
  2. Fetch full URL, extract <article>/<main>
  3. Fall back to summary field
  4. Placeholder text
    ↓
Write as .abf files under feeds_root/{slug}/articles/
```

## Storage: Feed vs Article

### Database (SQLite)

**Single table `feeds`** - stores feed subscriptions only:

```sql
feeds (
  id, feed_url, slug, title, description, home_url, format,
  tags_json,              -- JSON array of tags
  read_articles_json,     -- JSON array of read article IDs
  added_at, last_fetched_at, fetch_count, article_count
)
```

**No articles table** - articles are not stored in the database, only on disk.

### File System

```
feeds_root/
├── tech-blog-slug/           ← one folder per feed
│   └── articles/
│       ├── article-1.abf     ← each article as separate .abf file
│       ├── article-2.abf
│       └── ...
```

### Summary

| Entity | Storage | Key |
|--------|---------|-----|
| **Feed** | SQLite `feeds` table | `feed_url` (unique), `slug` (unique) |
| **Article** | `.abf` files on disk | filename = `{article-slug}.abf` |

**Key design choices:**
- Articles are **files**, not DB rows — enables streaming, individual access
- Read state tracked in feed's `read_articles_json` array
- Feed metadata (counts, last fetch) in DB for fast queries
- Article listing scans the directory and opens each `.abf` to get title/date

## Main API

| Function | Purpose |
|----------|---------|
| `add_feed(url)` | Subscribe to new feed |
| `fetch_feed(slug)` | Refresh single feed |
| `fetch_all()` | Refresh all subscriptions |
| `remove_feed(slug)` | Unsubscribe + delete articles |
| `mark_read(slug, article_id)` | Mark article as read |
| `mark_unread(slug, article_id)` | Mark article as unread |

## Code Organization

```
core/feeds/src/
├── domain/
│   ├── feed.rs        # ParsedFeed, ParsedItem
│   └── metadata.rs    # FeedMetadata, ArticleSummary
├── repository/
│   ├── mod.rs         # FeedRepository trait + FeedSqlite impl
│   └── migrations/     # SQL schema
├── services/
│   └── mod.rs         # FeedService (orchestration)
├── formats/
│   ├── mod.rs         # detect_format
│   ├── rss2.rs        # parse_rss2
│   └── atom.rs        # parse_atom
├── fetcher.rs         # HTTP fetch logic
├── extractor.rs       # Web content extraction
├── converter.rs       # → ABF conversion
├── store.rs           # FeedStore (file I/O)
└── lib.rs
```

## Architecture Pattern

```
FeedService
    ├── FeedRepository (database)
    ├── FeedStore (file system)
    ├── Fetcher (HTTP)
    └── Converter (→ ABF)
```

Clean separation of concerns:
- **Repository**: SQLite operations
- **Store**: Pure file I/O
- **Service**: Orchestration and business logic

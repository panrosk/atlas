## Context

The atlas CLI has three reading experiences: books, feeds, and bookmarks. Books are intentionally distinct (multi-chapter, TOC, ABF pagination). Feeds and bookmarks both read single-chapter markdown content stored as ABF files, but their implementations diverged — bookmarks use the shared `MarkdownReader` from `tui-components`, feeds built its own inline line-scroll renderer.

The `MarkdownReader` component already handles everything feeds needs: viewport-aware pagination, progress bar, help overlay (`?`), `g`/`G` start/end, resize handling, and session position tracking. It's already used and tested in `bookmarks.rs`.

## Goals / Non-Goals

**Goals:**
- Feed article content rendered by `MarkdownReader` — same experience as bookmarks
- Feed list screens show human-readable titles, not slugs or UUIDs
- Article list items surface `published_at` for temporal context
- Footer hint styling consistent across all three feed screens

**Non-Goals:**
- Changing the books reader (intentionally distinct)
- Changing bookmark picker from grid to list (separate concern)
- Adding session persistence for feed articles (read/unread already tracked separately; positional persistence is a future concern)
- Any changes outside `feeds.rs` and `tui-components` (no changes needed there)

## Decisions

### D1: Use `MarkdownReader` directly, not a wrapper

The `MarkdownReader` component + the event loop pattern from `bookmarks.rs` (`run_reader_tui` / `run_event_loop`) is the right model. Rather than subclassing or wrapping, feeds' `open_article_content` should build a `ReaderData` and hand off to an identical event loop.

**Alternatives considered:**
- Keeping `FeedReaderState` managing the reader as an `Option<MarkdownReader>` field — this would require threading resize events through the state machine and complicates the draw logic. The bookmarks pattern (separate TUI session per article) is simpler and already proven.
- Adding a "back" action to `MarkdownReader` — not needed; `q`/`Esc` exits the inner loop and control returns to the article list naturally.

### D2: `FeedReaderState` drops article content state

The fields `content_lines: Vec<String>`, `scroll_offset: usize`, and `reader: Option<AbfReader>` in `FeedReaderState` exist solely for the inline scroll renderer. Once article reading becomes a separate TUI session, these can be removed entirely. `Screen::ArticleContent` variant also disappears.

**Result:** `FeedReaderState` becomes a two-screen state machine (FeedPicker → ArticleList) instead of three.

### D3: Article list header shows feed title, not slug

`FeedReaderState` already holds `feeds: Vec<FeedMetadata>`. After `open_article_list`, we know the current feed slug and can look up its title. Store `current_feed_title: String` alongside `current_feed_slug`.

### D4: `published_at` displayed as secondary span in article list items

Same pattern as the existing article count span in the feed picker. Right-align a short date (first 10 chars of ISO string, e.g. `2024-01-15`) in `DarkGray`. If `None`, show nothing.

## Risks / Trade-offs

- **MarkdownReader re-paginates on each article open** — this is fine for web articles (typically short); already accepted in bookmarks. No mitigation needed.
- **No positional persistence for feed articles** — `MarkdownReader` tracks current page within the session but we don't save it back to ABF on exit (unlike bookmarks). Feed articles are marked read/unread but not position-tracked. This is acceptable: feed articles are typically read in one sitting, and the existing `mark_read` call already fires on open.

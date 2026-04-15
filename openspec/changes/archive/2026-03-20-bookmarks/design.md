## Context

Atlas is a local-first book highlights management application with multiple frontends (CLI, TUI, Desktop GUI). The core is written in Rust with SQLite for metadata and ABF (Atlas Binary Format) for content storage.

Currently, Atlas supports:
- Feed articles (RSS/Atom) — fetched periodically, stored as ABF
- Books (EPUB/PDF) — imported locally
- Highlights — annotations on books/feeds

The user wants to add a read-it-later capability (bookmarks) to save arbitrary web URLs, archive content locally, and read offline — similar to Pocket or Instapaper but local-first.

## Goals / Non-Goals

**Goals:**
- Allow users to save any URL as a bookmark
- Fetch and archive web page content as ABF for offline reading
- Extract and store metadata (title, author, published date, domain)
- Support tags and notes for organization
- Provide CLI commands: add, list, fetch, remove, read
- Integrate with existing TUI reader

**Non-Goals:**
- Cloud sync (future consideration)
- Browser extensions (future consideration)
- Social sharing features
- Collections/folders (tags only for now)
- Automatic re-fetching of updated content

## Decisions

### 1. Separate bookmarks crate (not folded into feeds)

**Decision**: Create `core/bookmarks/` as a separate crate from `core/feeds/`.

**Rationale**: Bookmarks have different lifecycle (manual save vs periodic fetch), different metadata needs, and will evolve independently. Keeping them separate allows independent versioning and clearer boundaries.

**Alternatives considered**:
- Fold into feeds crate: Would create confusion between "feed articles" and "bookmarked articles"
- Fold into books crate: Bookmarks are not books (no epub/pdf), different import model

### 2. SQLite for metadata, ABF for content

**Decision**: Store bookmark metadata in SQLite (same table pattern as feeds), content as ABF files.

**Rationale**: Follows existing Atlas patterns. SQLite enables fast queries for list/filter, ABF provides consistent content storage with manifest for metadata.

**Alternatives considered**:
- All in SQLite: Would bloat database, harder to read long content
- All in filesystem: Lose query capabilities, harder to list/filter

### 3. ABF WebFormatData extension

**Decision**: Add `WebFormatData` variant to ABF FormatData enum for bookmark-specific metadata.

**Rationale**: Makes ABF files self-contained — copy anywhere and context (source_url, tags, notes) travels with it. Matches pattern used for RSS and PDF/EPUB.

```rust
// New variant in FormatData
pub web: Option<WebFormatData>,

// New struct
pub struct WebFormatData {
    pub source_url: String,
    pub saved_at: String,
    pub fetched_at: String,
    pub source_domain: String,
    pub published_at: Option<String>,
    pub tags: Vec<String>,
    pub note: Option<String>,
    pub toc: Vec<TocEntry>,
}
```

### 4. Temporary dependency on feeds for fetch/extractor

**Decision**: Have bookmarks depend on `core/feeds` for fetcher.rs and extractor.rs initially.

**Rationale**: These are small functions (~20-35 lines) and bookmarks needs identical logic. Avoids premature refactoring. Can refactor to shared later when other use cases emerge (PDFs from URLs, YouTube transcripts, etc.).

**Alternatives considered**:
- Move to shared now: Extra refactor step before bookmarks is done
- Duplicate code: Divergence risk if extractor improves later

### 5. Slug strategy: UUID fallback until fetch

**Decision**: Generate UUID-based slug on add, update to title-derived slug after successful fetch.

**Rationale**: Title may change after fetch, and title-derived slug may collide. UUID ensures unique path from save moment. Post-fetch update gives human-readable URLs while maintaining uniqueness.

### 6. Fetch status states

**Decision**: Use enum with states: pending, fetching, fetched, failed, paywalled.

**Rationale**: Enables showing bookmark immediately after add (before fetch completes), retry logic, and clear user feedback on what's available offline.

## Risks / Trade-offs

### Risk: Content extraction quality
**Mitigation**: Accept limitation. Only extract from `<article>` and `<main>` tags initially. Test on common sites. Allow manual retry.

### Risk: Paywall detection is heuristic
**Mitigation**: Use word count threshold (~100 words) as proxy. Mark as paywalled, not failed, so user understands it's a content issue not network.

### Risk: HTML structure changes break extraction
**Mitigation**: Log extraction success/failure. Could add fallback to readability algorithm later.

### Risk: Large content files
**Mitigation**: No size limit initially. Could add truncation if needed. ABF is zip-based so compression helps.

### Trade-off: Duplicate URL handling
**Decision**: Reject duplicates on add. Don't auto-update existing. Simplifies logic, avoids unexpected changes to user's bookmarks.

## Migration Plan

1. Add `WebFormatData` to ABF manifest (core/abf)
2. Create `core/bookmarks/` crate with SQLite and storage
3. Add migration for `bookmarks` table
4. Wire BookmarkService into CLI AppContext
5. Add `atlas bookmarks` commands
6. Test full flow: add → fetch → read → tag → remove

No migration needed — new feature only.

## Open Questions

1. **Should bookmarks appear in main reading list?** — Keep separate initially, unify later when unified reading history is designed.

2. **Favicon storage?** — Nice to have for UI. Could extract from `rel="icon"` or og:image. Defer to v2.

3. **Excerpt length?** — Currently ~200 chars. Acceptable for list view? Could make configurable later.

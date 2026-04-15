# Bookmarks / Read-it-Later

Investigation into a bookmark feature for Atlas — save any URL, archive its content locally, read it later.

## What We're Building

Pocket/Instapaper-style read-it-later, but local-first and integrated into the Atlas reading pipeline. Save a URL → content archived as ABF → readable offline forever.

## Decided

- **Separate `core/bookmarks/` crate** — not folded into feeds or books
- **Content stored as ABF** — `~/.atlas/bookmarks/<slug>/article.abf`
- **Metadata in SQLite** — same pattern as feeds (metadata row → file pointer → ABF content)
- **Local-first** — content archived at save time, readable offline forever, no cloud dependency
- **Tags and notes** — first-class fields from day one, stored in both SQLite and ABF metadata
- **Fetch pipeline reuse** — `fetcher.rs`, `extractor.rs`, `converter.rs` from feeds

## How Bookmarks Differ from Feed Articles

```
                  Feed article          Bookmark
                  ────────────          ────────
Origin            feed subscription     user-chosen URL
Trigger           periodic fetch        manual save
Source HTML       often in feed body    always fetched from URL
Author/date       in feed item          extracted from page meta
Read state        mark_read per feed    read_at per item
Organization      per feed              tags / collections
Shelf life        expires / purges      kept until deleted
Priority signal   publish date          user save time
```

Same fetch-extract-convert pipeline. Different data model and lifecycle.

## Data Model

### SQLite row

```
id            UUID (internal identity)
url           original URL (canonical identity)
slug          derived from title post-fetch, UUID fallback pre-fetch
title         extracted or user-set
excerpt       first ~200 chars of body (for list view)
author        Option — from og:author, byline extraction
published_at  Option — from og:published_time or article meta
source_domain extracted from URL ("paulgraham.com")
saved_at      timestamp
read_at       Option<timestamp>  (null = unread)
fetch_status  pending | fetching | fetched | failed | paywalled
abf_path      Option<String> — set once fetched
tags          Vec<String> — stored as JSON (same pattern as feeds)
note          Option<String>
```

### ABF manifest — new `web` variant

Tags, notes, and bookmark-specific metadata live in `WebFormatData` inside the ABF manifest. This makes the file self-contained — copy it anywhere and the context travels with it.

```
FormatData {
  epub: Option<EpubFormatData>,
  pdf:  Option<PdfFormatData>,
  rss:  Option<RssFormatData>,
  web:  Option<WebFormatData>,   ← new
}

WebFormatData {
  source_url:    String,
  saved_at:      String,          // ISO 8601
  fetched_at:    String,          // when content was archived
  source_domain: String,          // "paulgraham.com"
  published_at:  Option<String>,  // extracted from og: meta
  tags:          Vec<String>,
  note:          Option<String>,
  toc:           Vec<TocEntry>,   // single entry for web articles
}
```

`BookInfo` (already in manifest) covers `title` and `authors`. `WebFormatData` carries everything bookmark-specific.

## Fetch Lifecycle

```
atlas bookmarks add <url>
         │
         ▼
┌────────────────┐
│  store URL in  │
│  SQLite        │
│  status:pending│
└───────┬────────┘
        │
        ▼
┌────────────────┐
│  fetch HTML    │◄── can fail (network, paywall, JS-heavy)
│  fetcher.rs    │
└───────┬────────┘
        │
        ▼
┌────────────────┐
│  extract body  │◄── can fail (no <article>/<main>)
│  extractor.rs  │
└───────┬────────┘
        │
        ▼
┌────────────────┐
│  extract meta  │  og:title, og:author, og:published_time
│  (new)         │
└───────┬────────┘
        │
        ▼
┌────────────────┐
│  convert → ABF │  with WebFormatData in manifest
│  converter.rs  │
└───────┬────────┘
        │
        ▼
┌────────────────┐
│  write ABF to  │
│  ~/.atlas/     │
│  bookmarks/    │
│  <slug>/       │
│  status:fetched│
└────────────────┘
```

### Fetch status states

```
pending   → URL saved, fetch not yet attempted
fetching  → in progress
fetched   → ABF written, readable offline
failed    → network error or extraction failed (retryable)
paywalled → HTTP 200 but no usable content extracted
```

Storing status lets you show the bookmark list immediately after `add`, before content is ready, and retry `failed` ones later.

## Failure Cases

```
Case            Detection                         Behavior
─────────────── ──────────────────────────────    ─────────────────────────
Paywalled       HTTP 200, body has no article     status: paywalled, store stub
                content or has login form
Network error   HTTP error or timeout             status: failed, retryable
JS-heavy page   Extraction returns < ~100 words   status: failed (accept limitation)
                body very short                   or flag for manual review
PDF URL         Content-Type: application/pdf     route to PDF pipeline (books)
                or .pdf extension
```

## Crate Architecture

```
core/bookmarks/
  domain/
    bookmark.rs      ← Bookmark struct + FetchStatus enum
  repository/
    mod.rs           ← BookmarkRepository trait
    sqlite.rs        ← SQLite implementation
    init.rs          ← migrations
  services/
    save.rs          ← URL → fetch → extract → ABF → store
  store.rs           ← ABF file storage (~/.atlas/bookmarks/<slug>/)
  lib.rs
```

Reuses from `core/feeds`: `fetcher.rs`, `extractor.rs`, `converter.rs`.
Adds to `core/abf`: `WebFormatData` variant in `manifest.rs`.

## Open Question — Pipeline Reuse

`fetcher.rs`, `extractor.rs`, `converter.rs` currently live in `core/feeds`. Bookmarks needs the same logic. Three options:

**Option A — bookmarks depends on feeds**
```
feeds = { path = "../feeds" }
```
Works today, zero refactor. Semantic coupling is awkward — bookmarks pulls in rss/atom crates for no reason.

**Option B — move shared pipeline to core/shared**
```
shared::html::fetch
shared::html::extract
shared::html::convert
```
Both crates depend on `shared` already. Clean ownership. A small prerequisite refactor before bookmarks lands. Right long-term call given that web fetching will be needed by other things (PDFs from URLs, YouTube transcripts, etc.).

**Option C — duplicate the small functions**
`fetcher.rs` is ~20 lines, `extractor.rs` is ~15 lines. No coupling. Divergence risk if extractor improves later.

Recommendation: **Option B** for the long term. Whether to do it as part of this change or treat it as a prerequisite is a scoping decision.

## Open Questions

1. **Pipeline refactor scope** — move fetch/extract to `core/shared` now, or have bookmarks depend on feeds temporarily?
2. **Collections** — tags only for now, or also folder-style collections? Tags are more flexible and easier. Collections can come later.
3. **Deduplication** — if a URL exists in both feeds and bookmarks, are they the same item? Accept overlap for now and revisit when there's a unified reading history.
4. **Retry strategy** — should `atlas bookmarks fetch` (or equivalent) retry all `failed` bookmarks? On `add` only, or also on demand?
5. **Meta extraction depth** — how hard do we try for `author` and `published_at`? Basic `og:` tags are easy. Byline extraction from article body is harder. Probably `og:` only to start.

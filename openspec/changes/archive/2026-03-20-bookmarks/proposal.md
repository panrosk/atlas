## Why

Atlas currently only supports reading content from feeds (RSS/Atom), books (EPUB/PDF), and imported highlights. Users want to save arbitrary web articles for offline reading — a Pocket/Instapaper-style read-it-later feature that integrates into Atlas's local-first, offline reading pipeline.

## What Changes

- New `core/bookmarks/` crate with domain, repository, service, and storage layers
- SQLite table for bookmark metadata (url, title, author, fetch_status, tags, notes, etc.)
- ABF storage for archived web content (~/.atlas/bookmarks/<slug>/article.abf)
- WebFormatData extension in ABF manifest for bookmark-specific metadata
- New `atlas bookmarks` CLI commands: add, list, fetch, remove, read
- Reuses fetch pipeline from feeds (fetcher.rs, extractor.rs) — temporary coupling, refactorable later

## Capabilities

### New Capabilities
- `bookmarks`: Save arbitrary URLs, archive content locally, read offline with tags and notes

### Modified Capabilities
- (none — this is a new capability)

## Impact

- **New crate**: `core/bookmarks/` Rust crate
- **CLI**: New `atlas bookmarks` command family
- **Database**: New `bookmarks` table in SQLite
- **ABF**: New `WebFormatData` variant in FormatData
- **Dependencies**: Temporarily couples bookmarks → feeds for fetch/extractor reuse

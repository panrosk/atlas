## Why

The ABF format and its runtime (container, manifest, reader, annotations) lives inside `core/books`, which tightly couples a general-purpose reading format to book-specific concerns. Feeds (RSS/Atom articles) are a first-class content type that should be readable in the terminal via the same ABF pipeline, but they are not books — they need their own crate, their own storage path, and their own ingestion logic.

## What Changes

- **BREAKING**: Extract `core/books/src/abf/` into a new `core/abf` crate — the ABF runtime (container, manifest, reader, reading_session, annotations) becomes format-agnostic and shared.
- `core/books` retains its EPUB/PDF converters (`formats/epub.rs`, `formats/pdf.rs`) but now depends on `core/abf` instead of owning the ABF runtime.
- New `core/feeds` crate: fetches RSS 2.0 and Atom 1.0 feeds, resolves full article HTML where available, converts to ABF format, and writes to a dedicated feeds storage path.
- `shared::config::Storage` gains a `feeds_path` field (default: `~/.atlas/feeds/`).
- CLI import paths updated: `books::abf::` → `abf::` for container, reader, manifest.

## Capabilities

### New Capabilities

- `abf-core`: Format-agnostic ABF runtime — container creation/opening, manifest schema, reader, reading sessions, annotations. Shared by books and feeds.
- `rss-feed-ingestion`: Fetch an RSS 2.0 or Atom 1.0 feed URL, parse items, resolve full article content (feed-embedded HTML or fetched article page), convert to ABF, write to feeds storage path.

### Modified Capabilities

<!-- No existing spec-level behavior changes. -->

## Impact

- `core/abf` — new crate, extracted from `core/books/src/abf/`
- `core/feeds` — new crate, depends on `core/abf` and `core/shared`
- `core/books` — loses `src/abf/` module, gains `abf` crate dep; `services/book.rs` import path updated
- `core/shared/src/config/domain.rs` — new `feeds_path` field on `Storage`
- `apps/cli/src/commands/read.rs` — import path `books::abf::` → `abf::`
- `core/books/tests/abf_tests.rs` — import path `books::abf::` → `abf::`
- `Cargo.toml` workspace — new members `core/abf`, `core/feeds`
- New deps: `reqwest`, `rss`, `atom_syndication` (in `core/feeds`)

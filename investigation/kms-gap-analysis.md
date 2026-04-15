# KMS Gap Analysis — Local-First Markdown Knowledge Management

Raw thinking on what Atlas has vs. what's missing to be a complete local-first markdown KMS.

---

## What's Built

### Core Infrastructure (solid)

| Crate | What it does |
|-------|-------------|
| `core/highlights` | Full CRUD, FTS5 search, source deduplication, random review |
| `core/bookmarks` | Save URLs, fetch/parse HTML, store as ABF, TUI reader |
| `core/feeds` | RSS/Atom subscriptions, per-article ABF, dedup |
| `core/books` | EPUB→ABF conversion, metadata, read status/progress |
| `core/web-extraction` | Generic scraper + site-specific extractors |
| `core/abf` | Unified ZIP container (markdown chapters + manifest + annotations + reading sessions) |
| `core/shared/markdown` | HTML→Markdown, PDF→Markdown converters |
| `core/tui-components` | MarkdownReader, BookGrid, TOC navigation (Ratatui) |
| `core/datasources` | Source deduplication (Book, Website, RSS, Podcast, SocialMedia) |

### CLI Commands Working

```
atlas highlights  — CRUD, search, random
atlas bookmarks   — add, list, fetch, read (TUI), tag, note
atlas feeds       — subscribe, list, fetch, read articles
atlas books       — import, list, read
atlas read        — TUI reader
```

### ABF Format Structure

```
artifact.abf/
├── manifest.json                 # Metadata + format-specific data
├── content/ch-000.md ...         # Markdown chapters
├── source/                       # Original (epub, html)
├── annotations/
│   ├── highlights.json
│   └── notes.json
├── reading-sessions/default.json # Position + layout
└── conversations/                # AI conversations (extensible)
```

The format abstraction is good — everything (EPUB, web article, RSS, bookmark) normalizes into ABF.

---

## What's Missing

### Critical — Without These It's a Reader, Not a KMS

**1. No standalone notes**

There's no `core/notes` or equivalent. Notes can only be attached *to* a bookmark or highlight. There's no "write a markdown note about a topic" flow. This is the core synthesis layer of any KMS — everything else feeds into it.

What's needed:
- First-class note entity (standalone markdown files or ABF-wrapped)
- Note CRUD (`atlas notes new`, `atlas notes edit <slug>`, `atlas notes list`)
- Frontmatter support (tags, date, links, custom metadata)
- Note templates

**2. No backlinks / graph**

Highlights, bookmarks, and books are isolated silos. There's no way to ask "what else relates to this?". The knowledge graph layer is entirely absent.

What's needed:
- Backlink index: bidirectional `[[wikilinks]]` between notes/highlights
- Link resolution at read-time
- A `atlas graph` or `atlas links` command to explore connections

**3. No collections CRUD**

`Book` domain has a `collections: Vec<CollectionId>` field but there are no commands to create/manage collections or assign content to them.

What's needed:
- `atlas collections new/list/add/remove`
- Collections should span all content types (books, bookmarks, highlights, notes) — not just books

**4. No export**

Can't get your knowledge out. No way to generate an Obsidian vault, a static site, or even a plain markdown folder from stored content.

What's needed:
- `atlas export markdown <dir>` — flat folder of `.md` files with frontmatter
- `atlas export obsidian <dir>` — Obsidian-compatible vault structure (backlinks preserved)
- JSON export for programmatic use

**5. Annotations CRUD missing**

ABF has `annotations/highlights.json` and `annotations/notes.json` prepared but there's no CLI/TUI to create or edit them. The structure exists but is write-only from the importer.

---

### Secondary — Improves Quality of KMS

| Gap | Current state |
|-----|--------------|
| **Reading time tracking** | ABF `reading-sessions/default.json` exists, wall-clock time never accumulated |
| **Advanced search** | FTS5 full-text only; no tag facets, date ranges, boolean operators, cross-entity search |
| **Tags on highlights** | Tags exist for bookmarks/books but highlights have no tag support in CLI |
| **Spaced repetition** | `get_random` exists, no SM-2 or similar scheduling |
| **PDF reader** | Scaffolded behind `pdf-reader` feature flag, not implemented |
| **Plugins** | Lua runtime loads, no API bindings exposed |
| **Saved searches/filters** | No way to persist a query |

---

## Structural Observation

The current system is a strong **knowledge capture pipeline**:

```
Web → bookmark → ABF
RSS → feed → ABF
EPUB → book → ABF
Selection → highlight → SQLite
```

What's missing is the **knowledge synthesis layer**:

```
notes ← links → notes
notes ← backlinks → highlights
collections → curated views
export → portable format
```

The ABF format is already positioned to handle notes (it's just markdown + manifest). The gap is:
1. A first-class `core/notes` crate
2. A backlink/link index (probably a new table in SQLite)
3. Cross-entity collections (not just on books)
4. Export to open formats

---

## Priority Order

1. `core/notes` — standalone notes with frontmatter
2. Collections spanning all content types
3. Export to markdown folder / Obsidian
4. Backlinks index + wikilink parsing
5. Annotations CRUD (in-reader highlighting)
6. Advanced search (facets, cross-entity)
7. Reading time accumulation
8. Spaced repetition scheduler

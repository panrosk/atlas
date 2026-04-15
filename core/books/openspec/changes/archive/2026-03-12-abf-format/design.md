## Context

Atlas currently stores books as raw source files referenced by path in SQLite. The domain model already has `BookFormat::ABF` and `abf_package_path` on `BookMetadata`, but no ABF implementation exists. The previous `src/readers/` module was removed. This design introduces `src/abf/` as the canonical implementation — no readers, no traits, no generics.

The primary consumers are the Atlas desktop app (reading, annotation) and the PI agent (chapter access, session history).

## Goals / Non-Goals

**Goals:**
- Define the ABF ZIP container structure
- Implement EPUB → ABF creation (the only format for now)
- Normalize EPUB content to per-chapter markdown files
- Provide read/write access to manifest, annotations, reading sessions, conversations
- All implementation via enums and concrete structs — no trait objects, no dyn dispatch

**Non-Goals:**
- PDF, MOBI, or any other format conversion (future)
- Cross-device sync
- Conflict resolution for concurrent ABF access
- Bulk migration of existing EPUBs
- ABF → source format export

## Decisions

### D1: Module structure — enums over traits

**Decision:** `abf/formats/` contains one file per format. Format dispatch is via `BookFormat` enum match, not a trait. No `dyn Converter` or `impl FormatReader`.

**Alternatives considered:**
- Trait-based dispatch: more extensible but adds abstraction overhead and makes the code harder to follow for a small number of formats
- Single file with format branches: works but gets unwieldy as formats grow

**Rationale:** With 1 format now and maybe 3-4 ever, enum dispatch is simpler, more explicit, and easier to test per-format.

### D2: ZIP structure

```
book.abf
├── source/
│   └── original.epub         ← preserved verbatim
├── content/
│   ├── ch-000.md             ← one file per spine item, zero-padded order
│   ├── ch-001.md
│   └── ...
├── manifest.json
├── annotations/
│   ├── highlights.json
│   └── notes.json
├── reading-sessions/
│   └── default.json
└── conversations/
    └── <uuid>.jsonl
```

**Rationale:** `source/` preserves original for integrity verification. `content/` is the working surface — all addressing targets markdown files. Clean separation.

### D3: Manifest is two-part

```json
{
  "version": "1.0",
  "created_at": "...",
  "source": {
    "format": "epub",
    "filename": "original.epub",
    "hash": "sha256:...",
    "size_bytes": 4200000
  },
  "book": {
    "title": "...",
    "authors": ["..."],
    "language": "en",
    "description": "..."
  },
  "format_data": {
    "epub": {
      "uid": "urn:isbn:...",
      "epub_version": "3.0",
      "toc": [
        {
          "id": "ch-000",
          "title": "Preface",
          "file": "content/ch-000.md",
          "spine_order": 0
        }
      ]
    }
  }
}
```

`book` is always present and format-agnostic. `format_data` key matches `source.format`. Future formats add their own key under `format_data` without touching the general schema.

### D4: Location addressing via markdown char offset

**Decision:** Reading position and annotation anchors use `file` (e.g. `"content/ch-005.md"`) + `char_offset` (byte offset within that file). Global progress is derived: `(bytes_before_current_file + char_offset) / total_bytes`.

**Alternatives considered:**
- CFI: EPUB-specific, meaningless for other formats
- Global byte offset: simpler but hard to navigate to a specific chapter
- Line/paragraph number: unstable if content is re-normalized

**Rationale:** Per-file char offset is stable, format-agnostic, and maps directly to the markdown files which are the canonical content surface.

### D5: EPUB conversion scope

```
Preserved → markdown:   headers (h1-h6), bold, italic, lists (ordered/unordered),
                        blockquotes, tables, inline code, code blocks
Inlined:                footnotes and endnotes at point of reference as [^n] markers
Dropped:                images (src attributes stripped, img tags removed)
Ignored:                CSS classes, epub:type, aria attributes, scripts
Assets:                 images copied verbatim to source/assets/ (not referenced in .md)
```

One `.md` file per EPUB spine item. Filename is `ch-{spine_order:03}.md`. EPUB internal filenames are not used — only spine order matters for stability.

### D6: Conversations extracted to temp during use

**Decision:** On open, active conversation `.jsonl` is extracted to `~/.atlas/temp/abf-cache/<book-name>/`. Synced back to ZIP after each message. On close, temp files cleaned up.

**Rationale:** ZIP files don't support in-place append. Extracting to temp avoids rewriting the entire ZIP on every message while still keeping the ABF self-contained.

## Risks / Trade-offs

| Risk | Mitigation |
|------|------------|
| EPUB HTML varies wildly across publishers | Defensive parsing — unknown elements passed through as plain text, never error |
| ZIP corruption on crash during conversation sync | Write to temp file first, atomic rename into place |
| Large EPUBs slow to convert | Conversion is one-time at import; show progress, no timeout |
| `ch-{n:03}` naming breaks if spine > 999 items | Use `{n:04}` — no real book has 9999 spine items |
| Footnote inlining bloats chapter content | Acceptable — content is for reading/annotation, not rendering |

## Open Questions

1. Should `open_abf` be lazy (read manifest only) or eager (extract all content to temp)? Lazy is safer for large files.
2. Should highlights store the quoted text snippet alongside the offset, or just the offset? Snippet is convenient but can go stale if content is re-normalized.

## Context

ABF files store book content as ordered markdown chapters inside a ZIP, with metadata in `manifest.json` and position in `reading-sessions/default.json`. The existing `AbfHandle` gives raw access to these files but has no concept of navigation or session state. Clients currently have no library support for driving a reader UI.

All book formats are converted to markdown at import time — there is no format-specific logic on the read path. The reader abstraction therefore only needs to understand markdown chapters.

## Goals / Non-Goals

**Goals:**
- Provide a single `AbfReader` struct that clients open once and use to drive a reader UI
- Expose content one chapter at a time; let clients handle pagination within a chapter
- Navigate forward, backward, and by index or progress percentage
- Track and persist position (chapter index + char offset within chapter)
- Compute accurate progress from chapter sizes

**Non-Goals:**
- Pagination or layout — clients decide how many chars fit on screen
- Rendering markdown — clients decide how to display it
- Cross-chapter content stitching — chapter boundaries are the client's responsibility
- Multiple named sessions — only `default` session for now

## Decisions

### AbfReader owns a loaded chapter list, not lazy-loaded
The TOC from `manifest.json` is small (list of paths and titles). Loading it eagerly at open time keeps navigation methods simple and synchronous. Chapter *content* is loaded on demand per call to `chapter_content()`.

*Alternative considered*: lazy-load everything. Rejected because manifest is tiny and always needed.

### Chapter index is the position primitive, not file path
The existing `ReadingPosition` uses a `file` string (e.g. `"content/ch-000.md"`). `AbfReader` maps between index and file path internally, exposing index to clients. This is simpler to reason about in UI code.

*Serialization*: `save()` still writes the `file` string to `reading-sessions/default.json` for backward compatibility with the existing format.

### Progress computed from actual file sizes
`compute_progress` (already in `reading_session.rs`) takes `(file_sizes, current_file, char_offset)`. `AbfReader::open` reads the byte size of each chapter file from the ZIP and stores it — no re-opening needed per progress call.

### `set_offset` is separate from navigation
Navigation methods (`next_chapter`, `goto_chapter`, etc.) always reset `char_offset` to 0. The client calls `set_offset(n)` after layout to record where it actually stopped. This cleanly separates "where am I in the book" from "where did rendering stop".

## Risks / Trade-offs

- [ZIP re-open on every `chapter_content()` call] → Acceptable for now; ABF files are small and reads are infrequent (chapter changes, not page turns). Can cache last-read chapter if profiling shows it matters.
- [Single default session] → Fine for single-user desktop app. Multiple sessions (e.g. per device) can be added later without breaking the API.
- [Chapter sizes read at open] → If the ABF file changes on disk while reading (unlikely), sizes could be stale. Acceptable risk.

## Context

The ABF reader (`apps/cli/src/commands/read.rs`) currently navigates at chapter granularity. `AbfReader` holds a `current_index` (chapter) and `char_offset` (byte offset within chapter), but `char_offset` is never actually advanced during rendering — the whole chapter renders at once. Progress is computed from raw byte sizes via `compute_progress()` in `reading_session.rs`.

The reader runs inside a ratatui TUI loop. Terminal dimensions are available each draw cycle via `frame.area()`. Content is markdown rendered into `Vec<Line>` via `render_block_lines()`.

## Goals / Non-Goals

**Goals:**
- One keypress = one page of content (exactly one viewport-worth of chars)
- Global position index across all chapters for meaningful progress %
- Viewport resize remaps position to nearest page containing same char offset
- End-of-chapter always terminates at a page boundary (forced end position)
- Lazy page count computation — only compute for chapters as they are visited

**Non-Goals:**
- Word-wrap–aware line counting (approximation via chars is sufficient)
- Font size control (terminal owns this)
- Bidirectional text or complex Unicode column counting
- Persistent page layout cache across process restarts

## Decisions

### D1: Unit = char (byte approximation)

Byte sizes from the ZIP (`file_sizes`) are already loaded in `AbfReader`. For ASCII/UTF-8 prose, bytes ≈ chars. Re-reading and counting actual chars would require loading every chapter upfront, defeating lazy loading.

**Alternative considered**: Count rendered terminal rows after word-wrap. More accurate but requires rendering all chapters eagerly or maintaining a separate row-count pass.

**Decision**: Use byte sizes. The approximation error (~0-15% for typical prose) is acceptable for pagination; perfect pixel alignment is not a requirement.

### D2: page_size = viewport_width × viewport_height (chars)

A page is defined as the number of characters that fit in the visible content area. `page_size = content_width × content_height` where content dimensions subtract borders/padding from the full terminal area.

**Alternative considered**: page_size = content_height lines, each line = content_width chars, tracked separately. Mathematically equivalent but adds indirection.

**Decision**: Single `page_size` scalar simplifies all arithmetic.

### D3: Forced end-of-chapter position

Every chapter contributes `ceil(char_count / page_size)` positions if `char_count % page_size != 0`, or `char_count / page_size` positions if it divides evenly. The last position always shows `content[last_page_start..chapter_end]` top-aligned.

This ensures navigation always reaches a clear chapter-end state regardless of chapter length.

### D4: PageLayout lives in AbfReader, not CLI state

`AbfReader` already owns `file_sizes` and chapter metadata. The layout engine belongs here so future frontends (GUI, web) get the same behavior without duplicating logic.

**Alternative considered**: Put PageLayout entirely in `BookReaderState` (CLI-only). Simpler for now but doesn't scale.

**Decision**: `AbfReader` exposes `set_viewport(width, height)` which rebuilds layout; CLI calls it on each resize.

### D5: Persist (chapter_index, char_offset), not global position

Global position is derived from `(page_layout, chapter, char_offset)`. Since `page_layout` depends on viewport size (which varies across sessions/terminals), persisting global position would restore to the wrong page on a different terminal size. `char_offset` within a chapter is viewport-independent.

### D6: Lazy layout computation

`chapter_page_counts` is a `Vec<Option<usize>>` initialized to `None`. When navigating to a chapter, compute and cache its page count. Computing all chapters upfront for a 500-chapter book would be wasteful on first open.

For `total_positions` (needed for progress %): sum known counts + estimate unknowns as `byte_size / page_size` (same approximation, consistent with D1).

## Risks / Trade-offs

- **Approximation drift at page boundaries**: A chapter of 96 bytes with page_size=10 yields 10 pages. If actual char count differs from byte count (e.g., multi-byte UTF-8), the last page boundary may be off by a few chars. → Mitigation: clamp slices to actual content length; never panic on out-of-bounds.

- **Very small page_size**: If the terminal is tiny (e.g., 10×3 = 30 chars), a chapter of 5000 chars yields 167 pages. Navigation becomes tedious. → Mitigation: enforce a minimum page_size (e.g., 200 chars).

- **Chapter with 0 bytes**: Edge case — empty chapter yields 1 position (the forced end). → Mitigation: treat 0-byte chapters as 1 page.

- **Resize loop**: Rapid terminal resize could trigger layout rebuild every frame. → Mitigation: only rebuild when `(width, height)` actually changes from last draw.

## Migration Plan

No data migration needed. The persisted session format gains `char_offset` (already present in the struct but unused) — existing sessions without it default to offset 0, which restores to chapter start. Acceptable regression.

Old chapter-navigation keys (`←/→`) are remapped to page navigation. Users navigating by chapter can use the TOC instead.

## Open Questions

- Should `goto_page(n)` accept a global position or `(chapter, local_page)`? Global is more ergonomic for the progress bar / jump-to-position feature.

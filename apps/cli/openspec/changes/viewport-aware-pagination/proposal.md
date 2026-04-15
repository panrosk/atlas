## Why

The current ABF reader navigates chapter-by-chapter with no concept of a page — content scrolls freely and progress is derived from raw byte offsets, which is neither human-meaningful nor tied to what the user actually sees. Readers expect paginated navigation where one keypress shows exactly one screenful of content, with progress expressed as a position within the whole book.

## What Changes

- Introduce a `PageLayout` engine that divides each chapter into fixed-size pages based on viewport dimensions (width × height in chars)
- Replace chapter-level navigation (`next_chapter`, `prev_chapter`) with page-level navigation (`next_page`, `prev_page`, `goto_page`) in `AbfReader`
- Add a global flat position index spanning all chapters, enabling book-wide progress as `current_position / total_positions`
- Persist reading position as `(chapter_index, char_offset)` — viewport-independent — and remap to the nearest page on viewport resize
- End-of-chapter is always a forced position: a chapter with 96 chars and page_size=10 yields 10 positions (9 full + 1 partial end), content top-aligned with blank space below
- Update the CLI render path to slice chapter content by char range and render only the current page

## Capabilities

### New Capabilities

- `page-layout`: Computes and caches per-chapter page counts from byte sizes and viewport dimensions; owns the global position ↔ (chapter, local_page) mapping
- `viewport-pagination`: Stateful reading session tracking current global position, handling viewport resize remapping, and expressing progress in terms of positions

### Modified Capabilities

- (none — existing chapter navigation and session persistence are replaced, not extended)

## Impact

- `core/books/src/abf/reading_session.rs` — updated `ReadingPosition` to store `char_offset`; new `PageLayout` struct and computation logic
- `core/books/src/abf/reader.rs` — `AbfReader` gains `next_page`, `prev_page`, `goto_page`, `current_page_content()`, `set_viewport()`; `progress()` uses position count
- `apps/cli/src/commands/read.rs` — `BookReaderState` tracks `last_viewport`, `current_position`, cached `page_layout`; render path slices content by char range; nav keys drive page not chapter

## Why

The ABF format normalizes all book content to markdown at conversion time, but there is no abstraction for reading that content. Clients are left to manually navigate the manifest, read raw chapter files, and manage position state themselves — making it impossible to build a reader UI without re-implementing the same logic everywhere.

## What Changes

- Introduce `AbfReader`, a stateful object that wraps an `AbfHandle` and exposes navigation, content access, and position persistence
- Expose ordered chapter list with titles from the manifest TOC
- Provide `next_chapter`, `prev_chapter`, `goto_chapter` navigation methods
- Expose `set_offset` so clients report back where they stopped rendering
- Wire `compute_progress` (already exists) into the reader so progress is always accurate
- Persist and restore position via the existing `reading-sessions/default.json` mechanism
- Add integration test using `worm.epub` sample to exercise the full read path

## Capabilities

### New Capabilities
- `abf-reader`: Stateful reader abstraction over an open ABF file — chapter-at-a-time content access, navigation, position tracking, and progress computation

### Modified Capabilities
<!-- none -->

## Impact

- New file: `src/abf/reader.rs`
- `src/abf/mod.rs`: add `pub mod reader`
- `src/lib.rs`: re-export `AbfReader` and `ChapterInfo`
- New test section in `tests/abf_tests.rs` (or new `tests/abf_reader_test.rs`) using `sample/worm.epub`
- No breaking changes to existing `AbfHandle`, `ReadingSession`, or `compute_progress`

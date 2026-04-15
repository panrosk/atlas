## 1. Core Types

- [x] 1.1 Define `ChapterInfo` struct (`index`, `total`, `title`, `file`, `char_offset`) in `src/abf/reader.rs`
- [x] 1.2 Define `AbfReader` struct holding `AbfHandle`, ordered chapter list, chapter sizes, current index, and char offset

## 2. Open and Restore

- [x] 2.1 Implement `AbfReader::open(handle: AbfHandle) -> Result<Self>` — load TOC from manifest, read chapter file sizes from ZIP, restore position from `read_session()` if present
- [x] 2.2 Map saved `file` string back to chapter index on restore; default to index 0 / offset 0 if no session exists

## 3. Content and Metadata Access

- [x] 3.1 Implement `chapter_info(&self) -> ChapterInfo` returning current chapter metadata
- [x] 3.2 Implement `chapter_content(&self) -> Result<String>` reading markdown from the ABF ZIP via `handle.read_chapter()`

## 4. Navigation

- [x] 4.1 Implement `next_chapter(&mut self) -> Result<bool>` — advance index, reset offset, return false at boundary
- [x] 4.2 Implement `prev_chapter(&mut self) -> Result<bool>` — decrement index, reset offset, return false at boundary
- [x] 4.3 Implement `goto_chapter(&mut self, index: usize) -> Result<()>` — bounds-check, set index, reset offset

## 5. Offset and Progress

- [x] 5.1 Implement `set_offset(&mut self, char_offset: usize)` — store offset on self
- [x] 5.2 Implement `progress(&self) -> f64` delegating to `compute_progress` with stored file sizes

## 6. Persistence

- [x] 6.1 Implement `save(&self) -> Result<()>` — build `ReadingPosition` from current index/file/offset/progress, write via `handle.write_session()`

## 7. Module Wiring

- [x] 7.1 Add `pub mod reader;` to `src/abf/mod.rs`
- [x] 7.2 Re-export `AbfReader` and `ChapterInfo` from `src/lib.rs`

## 8. Tests

- [x] 8.1 Add test: open `AbfReader` on synthetic EPUB ABF — verify chapter count and chapter 0 title
- [x] 8.2 Add test: `next_chapter` / `prev_chapter` navigation and boundary behavior
- [x] 8.3 Add test: `set_offset` + `save` + reopen restores exact position
- [x] 8.4 Add test: `progress()` is 0.0 at start and increases after `next_chapter`
- [x] 8.5 Add integration test using `sample/worm.epub` — convert to ABF, open reader, read first 3 chapters, verify non-empty content and monotonically increasing progress

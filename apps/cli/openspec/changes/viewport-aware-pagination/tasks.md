## 1. PageLayout Engine (core/books)

- [x] 1.1 Add `PageLayout` struct to `reading_session.rs` with fields: `page_size`, `chapter_page_counts: Vec<Option<usize>>`, `chapter_offsets: Vec<usize>`, `total_positions: usize`
- [x] 1.2 Implement `PageLayout::new(file_sizes: &[(String, usize)], page_size: usize)` — initializes counts as `None`, computes estimated `total_positions` from byte sizes
- [x] 1.3 Implement `PageLayout::resolve(global_pos: usize) -> (chapter_index, local_page)` using cumulative offsets (binary search)
- [x] 1.4 Implement `PageLayout::chapter_page_count(chapter_index, byte_size) -> usize` with the ceil/exact-divide rule and min-1 for empty chapters
- [x] 1.5 Implement `PageLayout::cache_chapter(chapter_index, exact_char_count)` — stores exact count, updates `chapter_offsets` and `total_positions`
- [x] 1.6 Implement `PageLayout::global_pos(chapter_index, local_page) -> usize`
- [x] 1.7 Add `minimum_page_size` constant (200 chars) — `page_size` is clamped to this minimum

## 2. AbfReader Page Navigation (core/books)

- [x] 2.1 Add `page_layout: Option<PageLayout>` and `current_position: usize` and `last_viewport: Option<(usize, usize)>` fields to `AbfReader`
- [x] 2.2 Implement `AbfReader::set_viewport(content_width: usize, content_height: usize)` — computes `page_size`, rebuilds `PageLayout` if viewport changed, remaps `current_position` via `floor(char_offset / new_page_size)`
- [x] 2.3 Implement `AbfReader::next_page() -> bool` — increments `current_position`, loads chapter content for the new chapter if boundary crossed, updates `char_offset`
- [x] 2.4 Implement `AbfReader::prev_page() -> bool` — decrements `current_position`, handles chapter boundary crossing
- [x] 2.5 Implement `AbfReader::goto_page(global_pos: usize)` — resolves via `PageLayout::resolve`, sets `current_index` and `char_offset`
- [x] 2.6 Implement `AbfReader::current_page_content() -> Result<String>` — reads chapter content, slices `[char_start..char_end]` where `char_start = local_page × page_size`, `char_end = min(char_start + page_size, content.len())`
- [x] 2.7 Update `AbfReader::progress()` to return `current_position / total_positions` using `PageLayout`; fall back to byte-based progress if layout not yet initialized
- [x] 2.8 Update `AbfReader::save()` to persist `char_offset = local_page × page_size` (already stored in `char_offset` field)
- [x] 2.9 Update `AbfReader::open()` restore logic: after opening, call `set_viewport` with saved viewport or defer until first draw

## 3. CLI Render Path (apps/cli)

- [x] 3.1 Add `last_viewport: Option<(u16, u16)>` and remove direct chapter-based tracking from `BookReaderState`
- [x] 3.2 In the draw closure, compute `content_width` and `content_height` from `frame.area()` minus borders/padding; call `reader.set_viewport()` when dimensions change
- [x] 3.3 Replace `get_chapter_render_blocks()` call with `reader.current_page_content()` to get the char-sliced string, then parse into `RenderBlock`s
- [x] 3.4 Update `position_percent()` to use `reader.progress()` (now position-based)
- [x] 3.5 Update `current_page()` and `total_pages()` to return `current_position + 1` and `total_positions` from the layout
- [x] 3.6 Remap `page_forward()` / `page_backward()` to call `reader.next_page()` / `reader.prev_page()`
- [x] 3.7 Update `has_next()` / `has_prev()` to check position against `total_positions` and 0
- [x] 3.8 Update header display to show `Page X/Y (Z%)` instead of `Chapter X/Y`

## 4. Resize Handling

- [x] 4.1 Detect viewport change each draw by comparing `frame.area()` to `last_viewport`; when changed, call `set_viewport` and update `last_viewport`
- [x] 4.2 Verify remap clamping: after resize, if remapped local page exceeds new chapter page count, clamp to last page of chapter

## 5. Edge Cases and Validation

- [x] 5.1 Handle 0-byte chapters: ensure `chapter_page_count` returns 1 (not 0 or panic)
- [x] 5.2 Handle char slicing on multi-byte UTF-8: use `str::char_indices` or `ceil_char_boundary` to avoid splitting chars at page boundaries
- [x] 5.3 Ensure minimum page_size clamp is applied before any division
- [x] 5.4 Verify book-end boundary: `next_page` at last position returns false and does not advance
- [x] 5.5 Verify book-start boundary: `prev_page` at position 0 returns false

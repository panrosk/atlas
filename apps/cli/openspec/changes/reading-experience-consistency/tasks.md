## 1. Clean up FeedReaderState

- [x] 1.1 Remove `content_lines: Vec<String>`, `scroll_offset: usize`, and `reader: Option<AbfReader>` fields from `FeedReaderState`
- [x] 1.2 Remove `Screen::ArticleContent` variant and all match arms that reference it
- [x] 1.3 Add `current_feed_title: String` field to `FeedReaderState` for the article list header

## 2. Fix list screen chrome

- [x] 2.1 In `open_article_list`, look up the feed title from `self.feeds` by slug and store it in `current_feed_title`
- [x] 2.2 In `draw_article_list`, replace `format!("Feed: {}", self.current_feed_slug)` with the stored feed title
- [x] 2.3 In `draw_article_list` items, add `published_at` as a right-aligned `DarkGray` span (first 10 chars of the date string, omit if `None`)

## 3. Replace article content renderer with MarkdownReader

- [x] 3.1 Add `use tui_components::{MarkdownReader, ReaderData, Viewport};` import to `feeds.rs`
- [x] 3.2 Rewrite `open_article_content` to build a `ReaderData` (title from `ArticleSummary.title`, source from feed slug, content from `AbfReader::chapter_content`) and call a new `run_article_reader` function
- [x] 3.3 Implement `run_article_reader(reader_data: ReaderData) -> anyhow::Result<()>` mirroring the `run_reader_tui` / `run_event_loop` pattern from `bookmarks.rs` (setup terminal, create `MarkdownReader`, event loop, restore terminal)
- [x] 3.4 Keep the `mark_read` tokio::spawn call before launching the reader (fire-and-forget, same as before)
- [x] 3.5 Remove `draw_article_content` and `handle_key_content` methods from `FeedReaderState`

## 4. Verify

- [x] 4.1 `cargo build` in `apps/cli` — no compile errors
- [ ] 4.2 `atlas feeds read` opens feed picker, select a feed, article list shows feed title and dates, open an article — paginated reader with progress bar and `?` help works
- [ ] 4.3 Resize terminal while reading — content re-paginates correctly
- [ ] 4.4 `q`/`Esc` from reader returns to article list; `q`/`Esc` from article list returns to feed picker

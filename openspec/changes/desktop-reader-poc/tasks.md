## 1. Dependencies and Build Setup

- [ ] 1.1 Add `abf = { path = "../../core/abf" }` to `apps/desktop/Cargo.toml`
- [ ] 1.2 Verify whether `books` is needed or if `abf` alone is sufficient (check if epub converter lives in `books::converters::epub` and what it pulls in)
- [ ] 1.3 Add `books` path dep if epub conversion requires it; otherwise copy/inline the minimal epub→abf conversion logic
- [ ] 1.4 Add other required deps: `uuid`, `zip`, `anyhow` to `apps/desktop/Cargo.toml`
- [ ] 1.5 Confirm `cargo check` passes with new deps

## 2. RenderBlock and Markdown Parser

- [ ] 2.1 Define `RenderBlock` enum in `apps/desktop/src/reader_view.rs` (Heading, Paragraph, Code, Quote, Separator, Image)
- [ ] 2.2 Implement `parse_markdown_to_render_blocks(content: &str) -> Vec<RenderBlock>` — port from CLI's `read.rs`
- [ ] 2.3 Verify parser handles headings (`#`, `##`, `###`), paragraphs, fenced code blocks, blockquotes, and `---` separators

## 3. ReaderModel

- [ ] 3.1 Create `apps/desktop/src/reader.rs` with `ReaderModel` struct wrapping `AbfReader`
- [ ] 3.2 Implement `ReaderModel::new(reader: AbfReader, title: String) -> Self` — builds initial render blocks
- [ ] 3.3 Implement `page_forward(&mut self, cx)`, `page_backward(&mut self, cx)` — mutate reader, rebuild render blocks, call `cx.notify()`
- [ ] 3.4 Implement `chapter_next(&mut self, cx)`, `chapter_prev(&mut self, cx)` — same pattern
- [ ] 3.5 Implement `goto_chapter(&mut self, index: usize, cx)` — for TOC click navigation
- [ ] 3.6 Implement `toggle_toc(&mut self, cx)`
- [ ] 3.7 Expose `toc_entries() -> Vec<(String, usize)>` (title, chapter_index) from manifest
- [ ] 3.8 Expose `progress_str() -> String` for footer display (e.g., "12 / 340")

## 4. Reader View Rendering

- [ ] 4.1 Implement `render_toc_sidebar()` — vertical list of chapter titles, click handler calls `goto_chapter`
- [ ] 4.2 Implement `render_content_pane()` — scrollable div rendering each `RenderBlock` as styled GPUI elements
- [ ] 4.3 Implement heading styles (H1 larger/bolder than H2, H2 larger than H3)
- [ ] 4.4 Implement code block style (monospace font, subtle background)
- [ ] 4.5 Implement blockquote style (left border, muted text color)
- [ ] 4.6 Implement top bar (book title, chapter title)
- [ ] 4.7 Implement bottom footer (progress indicator)

## 5. Keyboard Navigation

- [ ] 5.1 Make root reader div `focusable()` and request focus on mount
- [ ] 5.2 Wire `ArrowRight`, `l`, `Space` → `page_forward`
- [ ] 5.3 Wire `ArrowLeft`, `h` → `page_backward`
- [ ] 5.4 Wire `]` → `chapter_next`
- [ ] 5.5 Wire `[` → `chapter_prev`
- [ ] 5.6 Wire `t` → `toggle_toc`

## 6. App Entry Point

- [ ] 6.1 Rewrite `apps/desktop/src/main.rs` to read book path from env var `ATLAS_BOOK` or first CLI arg
- [ ] 6.2 Detect `.epub` vs `.abf` extension
- [ ] 6.3 For `.epub`: convert to `/tmp/atlas-desktop-reader.abf` using `convert_epub_to_abf_content`
- [ ] 6.4 Call `open_abf(path)` → `AbfReader::open(handle)` → set viewport (hardcode `80 x 40` for POC)
- [ ] 6.5 Open GPUI window and pass reader into `ReaderModel::new()`
- [ ] 6.6 Smoke test: open a real `.epub` file and verify content renders and navigation works

## 1. Dependencies

- [x] 1.1 Add `ratatui-image` from workspace to `apps/cli/Cargo.toml`
- [x] 1.2 Add `image` crate (e.g. `image = { version = "0.25", default-features = false, features = ["jpeg", "png", "gif"] }`) to both `apps/cli/Cargo.toml` and `Cargo.toml` workspace deps

## 2. Core: EPUB converter emits image markdown refs

- [x] 2.1 In `core/books/src/abf/formats/epub.rs`, update the `"img"` match arm in `convert_node` to return `format!("![{}](source/assets/{})", alt, filename)` instead of `String::new()`, where `filename` is the basename of `src` and `alt` is the `alt` attribute (or empty string)
- [x] 2.2 Skip remote (`http://`, `https://`) and data-URI (`data:`) src values — these should still return `String::new()` and not be collected into `image_paths`

## 3. Core: AbfHandle image reader

- [x] 3.1 Add `pub fn read_image(&self, asset_name: &str) -> Result<Vec<u8>>` to `AbfHandle` in `core/books/src/abf/container.rs` that opens the ZIP and reads `source/assets/<asset_name>`

## 4. CLI: RenderBlock and parser update

- [x] 4.1 Extend `RenderBlock::Image` in `apps/cli/src/commands/read.rs` to add `filename: String` and `data: Option<Vec<u8>>` fields (keep `alt: Option<String>`)
- [x] 4.2 In `get_chapter_render_blocks`, add a regex or string-pattern check for lines matching `![<alt>](<path>)` to parse out alt and path, extract the filename basename, call `handle.read_image(&filename)` (falling back to `None` on error), and push `RenderBlock::Image { alt, filename, data }`
- [x] 4.3 Thread the `AbfHandle` (or expose a `read_image` method on `AbfReader`) so `get_chapter_render_blocks` can access it — currently only `AbfReader` is passed; expose `AbfReader::read_image` delegating to `handle.read_image`

## 5. CLI: Picker initialisation

- [x] 5.1 Add `picker: ratatui_image::picker::Picker` field to `BookReaderState`
- [x] 5.2 Initialise `Picker` in `open_and_run_reader` via `Picker::from_query_stdio()` (or `Picker::new` with manual font size), store in state

## 6. CLI: Image rendering

- [x] 6.1 Update `render_block_lines` (or extract a new `render_image_widget`) to handle `RenderBlock::Image`: when `data` is `Some(bytes)`, decode with `image::load_from_memory`, resize to fit within available width and max 10 rows using picker font size, create a `StatefulImage` and render it via `frame.render_stateful_widget`
- [x] 6.2 When `data` is `None` or decoding fails, fall back to the existing `[Image: <alt>]` placeholder text rendering
- [x] 6.3 Since `render_block_lines` currently returns `Vec<Line>` (for a `Paragraph` widget), image blocks need special handling: split rendering into two phases — collect text lines for the `Paragraph`, and separately collect image render calls with their `Rect` positions. Refactor the draw closure to handle both.

## 7. Verification

- [ ] 7.1 Test with an EPUB that contains images — verify the ABF ZIP contains `source/assets/<files>` and the chapter markdown contains `![...](source/assets/...)` references
- [ ] 7.2 Open the book in the reader in a Kitty/iTerm2/Sixel-capable terminal — verify images render inline
- [ ] 7.3 Open the book in a basic terminal (e.g. plain xterm) — verify fallback placeholder renders without crash
- [ ] 7.4 Open an old ABF (without image markdown refs) — verify it still renders correctly with no images

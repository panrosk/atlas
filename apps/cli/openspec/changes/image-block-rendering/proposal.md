## Why

The CLI reader currently drops all images from chapter content, showing only a placeholder `[Image: alt text]` text. Books with illustrations, diagrams, or cover art lose a key part of the reading experience. `ratatui-image` is already in the workspace and supports multiple terminal graphics protocols (Sixel, iTerm2, Kitty), making actual image rendering feasible now.

## What Changes

- Add `ratatui-image` as a dependency to the `atlas` CLI crate (it's already in workspace deps)
- Extend the EPUB→ABF converter to emit image references in the chapter markdown (e.g. `![alt](source/assets/filename.png)`) instead of silently dropping them
- Add a `read_image` method to `AbfHandle` that reads raw image bytes from `source/assets/` in the ZIP
- Extend `RenderBlock::Image` to carry the asset filename and decoded image bytes (or a decoded `DynamicImage`)
- Replace the `[Image: alt text]` placeholder rendering in `render_block_lines` with a `ratatui_image` widget rendered at a reasonable size
- Fall back gracefully to the placeholder when the terminal doesn't support the protocol or image decoding fails

## Capabilities

### New Capabilities
- `image-block-rendering`: Display actual images inline in the TUI reader using `ratatui-image`, with fallback placeholder text for unsupported terminals

### Modified Capabilities
- (none — no existing specs change)

## Impact

- `apps/cli/Cargo.toml`: add `ratatui-image` and `image` crate deps
- `core/books/src/abf/formats/epub.rs`: emit `![alt](source/assets/<file>)` in markdown instead of dropping `<img>` tags
- `core/books/src/abf/container.rs`: add `read_image(asset_name)` method to `AbfHandle`
- `apps/cli/src/commands/read.rs`: update `RenderBlock::Image`, `get_chapter_render_blocks`, and `render_block_lines` to load and render images
- Terminal protocol detection via `ratatui_image::picker::Picker`

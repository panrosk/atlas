## Context

The Atlas CLI reader renders EPUB/ABF books in a ratatui TUI. EPUB images are currently extracted to `source/assets/<filename>` in the ABF ZIP but are silently dropped from chapter markdown. The `RenderBlock::Image` variant exists but only holds an optional alt-text string, rendering as `[Image: ...]` placeholder text.

`ratatui-image = "10.0"` is already declared in the workspace. It supports Sixel, iTerm2, and Kitty protocols via a `Picker` that auto-detects the terminal's graphics capability, and can fall back to a half-block Unicode renderer when no protocol is available.

Two layers need changes:
1. **Core (books crate)** — the EPUB converter and ABF container must surface image data to the reader
2. **CLI (atlas crate)** — the reader must decode and render images using `ratatui-image`

## Goals / Non-Goals

**Goals:**
- Emit markdown image references in chapter content so filenames are preserved through the pipeline
- Load raw image bytes from the ABF ZIP in the reader
- Render images inline with `ratatui-image` (half-block fallback always available)
- Graceful degradation: any decode/IO error falls back silently to placeholder text
- Keep existing rendering of headings, paragraphs, code, etc. unchanged

**Non-Goals:**
- Animated GIF support
- Resizing or zooming images interactively
- Inline SVG rendering
- Images in the book picker / library view
- Caching decoded images across chapter navigation

## Decisions

### D1: Markdown image syntax in ABF chapters

**Decision:** Emit `![alt](source/assets/<filename>)` in chapter markdown when an `<img>` tag is encountered, instead of silently dropping it.

**Rationale:** The markdown already lives inside the ZIP, so a relative-style path using the ZIP entry path is the most natural self-contained reference. The renderer can parse standard markdown image syntax and look up `source/assets/<file>` directly in the ZIP.

**Alternative considered:** Store image refs in a separate JSON sidecar per chapter. Rejected — adds complexity without benefit; markdown image syntax is sufficient and already parsed.

### D2: Image loading in AbfHandle

**Decision:** Add `read_image(asset_name: &str) -> Result<Vec<u8>>` to `AbfHandle`. The asset name is the bare filename (e.g. `cover.jpg`), looked up as `source/assets/<asset_name>` in the ZIP.

**Rationale:** Keeps the container API minimal and consistent with `read_chapter`. The caller (reader) owns decoding.

### D3: Decoding and sizing in the CLI

**Decision:** Use the `image` crate to decode bytes into a `DynamicImage`. Use `ratatui_image::picker::Picker::new` with font-size auto-detection to create a `StatefulImage` widget. Limit rendered height to ~10 terminal rows to avoid oversized images dominating the layout.

**Rationale:** `ratatui-image` v10 requires a `Picker` and a `ResizeImage` or `StatefulImage`. Picker handles protocol selection. Capping height keeps layout predictable.

**Alternative considered:** Render images in a separate panel/overlay. Rejected — inline flow matches how books present illustrations.

### D4: RenderBlock::Image carries bytes, not a widget

**Decision:** `RenderBlock::Image` is extended to hold `filename: String` and `data: Option<Vec<u8>>` (bytes loaded at block-construction time). The actual ratatui-image widget is created during the draw closure.

**Rationale:** `get_chapter_render_blocks` is called once per frame outside the draw closure (due to borrow rules). Loading bytes there keeps the draw closure simple. Widget state (`StatefulImage`) is ephemeral and re-created each frame, which is acceptable for infrequent image blocks.

### D5: Fallback strategy

**Decision:** If `Picker` cannot detect a graphics protocol, or if image decoding fails, render the existing `[Image: alt]` placeholder. No error is surfaced to the user.

**Rationale:** CLI readers should be robust across terminal emulators. Silent fallback is correct behavior.

## Risks / Trade-offs

- **Large images slow frame rendering** → Mitigate by capping decoded image size before passing to ratatui-image (resize to max 800px wide before encoding)
- **Protocol detection requires a real TTY** → Already guarded by the existing `is_terminal()` check; Picker will fall back to half-block if it can't query the terminal
- **ZIP opened multiple times per frame** (once for chapter content, once per image) → Acceptable for reading; images are small and infrequent. Can optimize later with a cache if needed.
- **epub.rs change is backward-compatible** — existing ABF files won't have image refs in their markdown. Images silently degrade to nothing (no `[Image:]` placeholder) for old ABFs. This is acceptable since old ABFs can be regenerated.

## Open Questions

- Should we re-extract images from the EPUB source when opening old ABF files that lack image markdown refs? (Deferred — out of scope for this change)

## Context

The desktop app is a GPUI application excluded from the root Cargo workspace (because GPUI's edition 2024 and resolver requirements differ). It currently has zero real functionality — hardcoded dummy books and chapters.

The reading engine lives in `core/abf`: `AbfReader` handles pagination, chapter navigation, session persistence, and exposes `current_page_content() -> String` (markdown). The CLI already does EPUB→ABF conversion on-the-fly via `books::converters::epub::convert_epub_to_abf_content()` before handing a path to `AbfReader`. The same pattern applies here.

GPUI's model system requires state to live in a `Model<T>` — a ref-counted handle managed by GPUI's context. Mutation happens through `cx.update_model()`. `AbfReader` does synchronous disk I/O (reading ZIP entries), which is fine on the main thread for page turns but the initial EPUB conversion should be done before the window opens to avoid blocking.

## Goals / Non-Goals

**Goals:**
- Open a real `.epub` or `.abf` file and display its content in the GPUI window
- Page navigation (next/prev) via keyboard
- Chapter navigation (next/prev, and via TOC sidebar)
- Markdown content rendered as styled GPUI elements (headings, paragraphs, code blocks)
- POC-quality: hardcoded book path via env var or compile-time constant is fine

**Non-Goals:**
- Library view, book picker, cover art
- Session persistence (save/restore reading position)
- Highlights, annotations, bookmarks
- Image rendering within content
- PDF support

## Decisions

### D1: Path dependencies, not workspace member

Add `abf` and `books` as `{ path = "../../core/abf" }` deps in `apps/desktop/Cargo.toml`. The desktop stays excluded from the workspace — that exclusion exists for build-system reasons (GPUI's resolver), not to prevent sharing code.

**Alternative considered:** IPC with CLI subprocess. Rejected — massively over-engineered for a POC.

### D2: Synchronous EPUB conversion before window open

Convert EPUB→ABF in `main()` before `cx.open_window()`. This blocks the process for a few seconds on large books but avoids async complexity inside GPUI's model system.

```
main()
  → detect .epub → convert_epub_to_abf_content() → write to /tmp/atlas-poc-<uuid>.abf
  → open_abf(path) → AbfReader::open(handle)
  → cx.open_window(...) → cx.new(|_| ReaderModel::new(reader))
```

**Alternative considered:** `cx.background_executor().spawn()` with a loading state. Better UX but more complexity — save for post-POC.

### D3: ReaderModel owns AbfReader directly

```rust
struct ReaderModel {
    reader: AbfReader,
    render_blocks: Vec<RenderBlock>,
    show_toc: bool,
    title: String,
}
```

`AbfReader` is not `Send` (holds a `HashMap` cache and `ZipArchive` internals), but GPUI models live on the main thread so this is fine. Render blocks are recomputed after every navigation action.

**Alternative considered:** Keep `AbfReader` behind `Arc<Mutex<>>`. Unnecessary — no background threads need it in the POC.

### D4: RenderBlock translated from CLI, rendered as GPUI divs

Lift `RenderBlock` enum and `parse_markdown_to_render_blocks()` from the CLI's `read.rs` into a shared location or just re-implement inline in `reader_view.rs`. For the POC, copying is fine — later it can move to `core/abf` or a new `core/reader-ui` crate.

Mapping:
- `RenderBlock::Heading { level, text }` → bold div, font size by level
- `RenderBlock::Paragraph { text }` → text div with line-height
- `RenderBlock::Code { code, language }` → monospace div with background
- `RenderBlock::Quote { text }` → left-bordered div, muted color
- `RenderBlock::Separator` → horizontal rule div
- `RenderBlock::Image { .. }` → skip for POC

### D5: Keyboard navigation via `on_key_down` on the root element

GPUI handles keyboard input through `on_key_down` on focusable elements. The root reader div will be `focusable()` and handle:
- `ArrowRight` / `l` / `Space` → next page
- `ArrowLeft` / `h` → prev page
- `]` → next chapter
- `[` → prev chapter
- `t` → toggle TOC

## Risks / Trade-offs

- [AbfReader viewport sizing] The CLI computes viewport from terminal dimensions. GPUI gives us pixel dimensions, not character counts. We'll need to pick a fixed character width estimate (e.g., assume ~80 chars wide, ~40 lines tall) and call `reader.set_viewport(80, 40)` for the POC. This means pagination won't be pixel-perfect. → Acceptable for POC; proper sizing requires measuring text in GPUI which is non-trivial.

- [Temp file cleanup] EPUB→ABF writes to `/tmp`. If the app crashes, temp files accumulate. → Use a fixed path like `/tmp/atlas-desktop-reader.abf` so it's always overwritten, not leaked.

- [EPUB conversion is slow for large books] Some EPUBs take 2-5 seconds to convert. With synchronous pre-window conversion, the app appears hung. → Add a `println!` or log line; acceptable for POC.

## Open Questions

- Does `books::converters::epub::convert_epub_to_abf_content` compile without the full `books` crate's feature flags? Need to verify the minimal dep footprint. If `books` pulls in SQLite/sqlx, we may want to depend on `abf` alone and write a thin epub converter directly.

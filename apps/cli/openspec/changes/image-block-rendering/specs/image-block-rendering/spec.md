## ADDED Requirements

### Requirement: EPUB images preserved in ABF chapter markdown
The EPUB→ABF converter SHALL emit a markdown image reference `![alt](source/assets/<filename>)` for each `<img>` tag encountered in chapter HTML. The `alt` attribute SHALL be used when present; otherwise an empty alt string SHALL be used. The filename SHALL be the basename of the `src` attribute (e.g. `cover.jpg`). The image bytes SHALL be stored in `source/assets/<filename>` inside the ABF ZIP, as they are today.

#### Scenario: Image tag with alt text
- **WHEN** the EPUB converter processes an `<img src="../images/fig1.png" alt="Figure 1">` tag
- **THEN** the chapter markdown SHALL contain `![Figure 1](source/assets/fig1.png)`

#### Scenario: Image tag without alt text
- **WHEN** the EPUB converter processes an `<img src="../images/cover.jpg">` tag with no alt attribute
- **THEN** the chapter markdown SHALL contain `![](source/assets/cover.jpg)`

#### Scenario: Remote or data-URI images skipped
- **WHEN** the `<img>` tag's src starts with `http://`, `https://`, or `data:`
- **THEN** the converter SHALL NOT emit a markdown image reference for it

### Requirement: AbfHandle exposes raw image bytes
`AbfHandle` SHALL provide a method `read_image(asset_name: &str) -> Result<Vec<u8>>` that reads the file `source/assets/<asset_name>` from the ABF ZIP and returns its raw bytes.

#### Scenario: Image exists in ZIP
- **WHEN** `read_image("cover.jpg")` is called on an ABF containing `source/assets/cover.jpg`
- **THEN** the method SHALL return `Ok(bytes)` with the raw image file bytes

#### Scenario: Image missing from ZIP
- **WHEN** `read_image("missing.png")` is called on an ABF that has no `source/assets/missing.png`
- **THEN** the method SHALL return an `Err`

### Requirement: Markdown parser recognises image references
The chapter content parser in `get_chapter_render_blocks` SHALL detect lines matching the pattern `![<alt>](<path>)` and produce a `RenderBlock::Image` carrying the alt text and the asset filename extracted from the path.

#### Scenario: Standard markdown image line parsed
- **WHEN** a chapter markdown line is `![A diagram](source/assets/diagram.png)`
- **THEN** a `RenderBlock::Image { alt: Some("A diagram"), filename: "diagram.png", data: <loaded bytes or None> }` SHALL be produced

#### Scenario: Image bytes loaded from ABF
- **WHEN** `source/assets/diagram.png` exists in the ABF ZIP
- **THEN** the `data` field SHALL contain `Some(bytes)` with the raw image bytes

#### Scenario: Missing image bytes degrade gracefully
- **WHEN** `source/assets/<filename>` is not present in the ABF ZIP
- **THEN** the `data` field SHALL be `None` and no error SHALL be propagated

### Requirement: Images rendered inline using ratatui-image
The TUI reader SHALL render `RenderBlock::Image` blocks inline within chapter content using `ratatui_image`. When the terminal supports a graphics protocol (Sixel, iTerm2, or Kitty), the image SHALL be rendered as pixels. When no protocol is available, a Unicode half-block approximation SHALL be rendered. In all cases, the rendered image height SHALL NOT exceed 10 terminal rows.

#### Scenario: Supported terminal renders image pixels
- **WHEN** the terminal supports Sixel/iTerm2/Kitty and the image bytes are valid
- **THEN** the image SHALL be rendered inline at its natural aspect ratio, capped at 10 rows high

#### Scenario: Unsupported terminal uses half-block fallback
- **WHEN** `Picker` cannot detect a graphics protocol
- **THEN** the image SHALL be rendered using Unicode half-block characters

#### Scenario: Corrupt or missing image data falls back to placeholder
- **WHEN** `data` is `None` or image decoding fails
- **THEN** the reader SHALL render `[Image: <alt>]` placeholder text in italic yellow, identical to the prior behavior

### Requirement: Picker initialised once per reader session
The `ratatui_image::picker::Picker` SHALL be initialised once when the reader starts and stored in `BookReaderState`. It SHALL NOT be re-initialised on each chapter navigation or frame draw.

#### Scenario: Picker created at reader startup
- **WHEN** `open_and_run_reader` is called
- **THEN** a `Picker` SHALL be created via `Picker::from_query_stdio()` (or equivalent) and stored in `BookReaderState`

#### Scenario: Picker reused across chapters
- **WHEN** the user navigates to a new chapter
- **THEN** the same `Picker` instance SHALL be used to render any images in the new chapter

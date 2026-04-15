## ADDED Requirements

### Requirement: EPUB spine is fully converted to markdown
The converter SHALL produce one markdown file per EPUB spine item.

#### Scenario: One file per spine item
- **WHEN** an EPUB with N spine items is converted
- **THEN** `content/` SHALL contain exactly N markdown files named `ch-{order:03}.md`

#### Scenario: Spine order determines filename
- **WHEN** the EPUB spine is parsed
- **THEN** files SHALL be ordered by spine index, not by EPUB internal filename

### Requirement: HTML structural elements are preserved as markdown
The converter SHALL map EPUB HTML elements to their markdown equivalents.

#### Scenario: Headings converted
- **WHEN** an HTML element `<h1>`–`<h6>` appears in EPUB content
- **THEN** it SHALL be converted to the corresponding markdown heading (`#`–`######`)

#### Scenario: Emphasis preserved
- **WHEN** `<strong>` or `<b>` appears in EPUB content
- **THEN** it SHALL be converted to `**bold**`
- **WHEN** `<em>` or `<i>` appears in EPUB content
- **THEN** it SHALL be converted to `*italic*`

#### Scenario: Lists preserved
- **WHEN** `<ul>` or `<ol>` with `<li>` items appears
- **THEN** unordered lists SHALL become `- item` and ordered lists SHALL become `1. item`

#### Scenario: Blockquotes preserved
- **WHEN** `<blockquote>` appears in EPUB content
- **THEN** it SHALL be converted to markdown `> ` prefix

#### Scenario: Tables preserved
- **WHEN** an HTML `<table>` appears in EPUB content
- **THEN** it SHALL be converted to a markdown table with `|` column separators and `---` header separator

### Requirement: Footnotes and endnotes are inlined
The converter SHALL inline footnotes and endnotes at their point of reference using standard markdown footnote syntax.

#### Scenario: Footnote inlined
- **WHEN** an EPUB footnote reference appears in body text
- **THEN** the footnote content SHALL be placed at the reference point as `[^n]: footnote text`
- **AND** the reference marker SHALL remain in the body text as `[^n]`

#### Scenario: Endnotes inlined
- **WHEN** an EPUB endnote section exists
- **THEN** each endnote SHALL be inlined at its corresponding reference point in the body text

### Requirement: Images are dropped from markdown
The converter SHALL not include image content in markdown output.

#### Scenario: img tags removed
- **WHEN** an `<img>` tag appears in EPUB HTML
- **THEN** the tag SHALL be omitted from the markdown output entirely

#### Scenario: Image assets copied to source
- **WHEN** an EPUB contains image files
- **THEN** those files SHALL be copied verbatim to `source/assets/` in the ABF

### Requirement: Unknown HTML elements degrade gracefully
The converter SHALL never error on unrecognized HTML elements.

#### Scenario: Unknown element falls back to text
- **WHEN** an unrecognized HTML element is encountered
- **THEN** its text content SHALL be extracted and included as plain text
- **AND** the conversion SHALL continue without error

### Requirement: OPF metadata is extracted into the manifest
The converter SHALL read EPUB OPF metadata and populate the ABF manifest.

#### Scenario: Book metadata extracted
- **WHEN** an EPUB OPF file is parsed
- **THEN** `book.title`, `book.authors`, `book.language`, and `book.description` SHALL be populated in the manifest from Dublin Core metadata

#### Scenario: TOC built from spine
- **WHEN** the EPUB spine and NCX/nav are parsed
- **THEN** `format_data.epub.toc` SHALL be populated with one entry per spine item, including human-readable title where available

#### Scenario: Missing title falls back
- **WHEN** a spine item has no title in NCX/nav
- **THEN** the TOC entry title SHALL fall back to `"Chapter {n}"`

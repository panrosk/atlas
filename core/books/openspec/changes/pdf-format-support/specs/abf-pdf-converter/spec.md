## ADDED Requirements

### Requirement: PDF pages are converted to markdown
The converter SHALL extract text from PDF pages and produce markdown content.

#### Scenario: One file per page
- **WHEN** a PDF with N pages is converted
- **THEN** `content/` SHALL contain N markdown files named `ch-{page:03}.md`

#### Scenario: Page order determines filename
- **WHEN** the PDF is parsed
- **THEN** files SHALL be ordered by page number

### Requirement: PDF text is extracted as plain text
The converter SHALL extract text content from PDF pages.

#### Scenario: Text extracted from page
- **WHEN** a PDF page contains text
- **THEN** the text SHALL be extracted and included in the corresponding markdown file

#### Scenario: Empty page handling
- **WHEN** a PDF page contains no extractable text
- **THEN** an empty markdown file SHALL still be created for that page

### Requirement: PDF structure is detected
The converter SHALL attempt to detect document structure from PDF content.

#### Scenario: Headings detected from font size
- **WHEN** a PDF contains text with significantly larger font size
- **THEN** that text MAY be converted to markdown heading (`#` or `##`)

#### Scenario: Table of contents extracted if available
- **WHEN** a PDF contains an embedded outline/bookmarks
- **THEN** the outline SHALL be used to populate `format_data.pdf.toc`

### Requirement: PDF metadata is extracted into the manifest
The converter SHALL read PDF metadata and populate the ABF manifest.

#### Scenario: Book metadata extracted
- **WHEN** a PDF with metadata is parsed
- **THEN** `book.title`, `book.authors`, `book.language` SHALL be populated from PDF Info dictionary if available

#### Scenario: Missing metadata falls back
- **WHEN** a PDF has no metadata
- **THEN** `book.title` SHALL fall back to the source filename without extension
- **AND** `book.authors` SHALL default to empty array
- **AND** `book.language` SHALL default to `"en"`

### Requirement: PDF images are extracted as assets
The converter SHALL extract images from PDF pages.

#### Scenario: Images copied to assets
- **WHEN** a PDF contains embedded images
- **THEN** those images SHALL be extracted and copied to `source/assets/` in the ABF

#### Scenario: Image reference in markdown
- **WHEN** an image is extracted from a PDF page
- **THEN** the markdown MAY include an image reference `![](assets/{name})`

### Requirement: Encrypted PDFs are rejected
The converter SHALL not attempt to convert encrypted or password-protected PDFs.

#### Scenario: Encrypted PDF error
- **WHEN** a PDF is encrypted or password-protected
- **THEN** the conversion SHALL fail with a clear error message

### Requirement: PDF-specific format data is stored
The ABF manifest SHALL include PDF-specific metadata.

#### Scenario: PDF format data structure
- **WHEN** an ABF is created from a PDF
- **THEN** `manifest.json` SHALL contain a `format_data.pdf` object with `page_count` and `toc` array

#### Scenario: Page count recorded
- **WHEN** a PDF is converted
- **THEN** `format_data.pdf.page_count` SHALL equal the number of pages in the source PDF

## ADDED Requirements

### Requirement: PDF is supported as source format
The ABF container SHALL accept PDF files as input for conversion.

#### Scenario: PDF source preserved
- **WHEN** an ABF is created from a PDF
- **THEN** `source/original.pdf` SHALL be a byte-for-byte copy of the input file

#### Scenario: PDF format recognized
- **WHEN** a file with `.pdf` extension is passed to `create_abf`
- **THEN** the system SHALL invoke the PDF converter pipeline

#### Scenario: Unsupported format error
- **WHEN** a file with an unsupported extension is passed to `create_abf`
- **THEN** the system SHALL return an error indicating the unsupported format

## MODIFIED Requirements

### Requirement: Manifest contains general and format-specific data
The `manifest.json` SHALL include a `book` object (format-agnostic) and a `format_data` object keyed by format name.

#### Scenario: Manifest general fields
- **WHEN** an ABF is created
- **THEN** `manifest.json` SHALL contain: `version`, `created_at`, `source.format`, `source.filename`, `source.hash`, `source.size_bytes`, `book.title`, `book.authors`, `book.language`

#### Scenario: Format data keyed by format
- **WHEN** an ABF is created from an EPUB
- **THEN** `manifest.json` SHALL contain a `format_data.epub` object with `toc` array and `epub_version`
- **WHEN** an ABF is created from a PDF
- **THEN** `manifest.json` SHALL contain a `format_data.pdf` object with `page_count` and `toc` array

#### Scenario: TOC entry structure
- **WHEN** `format_data.epub.toc` or `format_data.pdf.toc` is populated
- **THEN** each entry SHALL contain `id`, `title`, `file` (path to `.md`), and `spine_order` (EPUB) or `page_order` (PDF)

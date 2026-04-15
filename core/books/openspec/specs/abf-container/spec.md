## ADDED Requirements

### Requirement: ABF is a ZIP container
The ABF file SHALL be a valid ZIP archive with a prescribed directory structure.

#### Scenario: Required top-level entries
- **WHEN** an ABF file is created
- **THEN** the ZIP SHALL contain: `source/`, `content/`, `manifest.json`, `annotations/highlights.json`, `annotations/notes.json`, `reading-sessions/default.json`, and `conversations/`

#### Scenario: ABF file extension
- **WHEN** an ABF file is created
- **THEN** the filename SHALL end with `.abf`

### Requirement: Source directory preserves original file
The `source/` directory SHALL contain the original source file verbatim.

#### Scenario: EPUB source preserved
- **WHEN** an ABF is created from an EPUB
- **THEN** `source/original.epub` SHALL be a byte-for-byte copy of the input file

#### Scenario: Source hash verification
- **WHEN** an ABF is opened
- **THEN** the SHA-256 hash of the source file SHALL match the `source.hash` field in `manifest.json`

### Requirement: Content directory contains normalized markdown
The `content/` directory SHALL contain one markdown file per logical content unit.

#### Scenario: Chapter files present
- **WHEN** an ABF is created
- **THEN** `content/` SHALL contain at least one `.md` file

#### Scenario: Chapter filenames are stable
- **WHEN** an ABF is created from an EPUB with N spine items
- **THEN** files SHALL be named `ch-{order:03}.md` where order is zero-padded spine index

### Requirement: Manifest contains general and format-specific data
The `manifest.json` SHALL include a `book` object (format-agnostic) and a `format_data` object keyed by format name.

#### Scenario: Manifest general fields
- **WHEN** an ABF is created
- **THEN** `manifest.json` SHALL contain: `version`, `created_at`, `source.format`, `source.filename`, `source.hash`, `source.size_bytes`, `book.title`, `book.authors`, `book.language`

#### Scenario: Format data keyed by format
- **WHEN** an ABF is created from an EPUB
- **THEN** `manifest.json` SHALL contain a `format_data.epub` object with `toc` array and `epub_version`

#### Scenario: TOC entry structure
- **WHEN** `format_data.epub.toc` is populated
- **THEN** each entry SHALL contain `id`, `title`, `file` (path to `.md`), and `spine_order`

### Requirement: Reading session tracks position
The `reading-sessions/default.json` SHALL store the current reading position.

#### Scenario: Initial reading session
- **WHEN** an ABF is created
- **THEN** `reading-sessions/default.json` SHALL exist with null position fields and zero stats

#### Scenario: Reading position fields
- **WHEN** a reading position is stored
- **THEN** it SHALL include `file` (e.g. `"content/ch-005.md"`), `char_offset`, and `progress` (0.0–1.0)

### Requirement: Annotations use markdown-relative addressing
Highlights and notes SHALL address content via markdown file path and char offset.

#### Scenario: Highlight structure
- **WHEN** a highlight is stored
- **THEN** it SHALL include `file`, `start` (char offset), `end` (char offset), and `text` (quoted snippet)

#### Scenario: Empty annotations on creation
- **WHEN** an ABF is created
- **THEN** `annotations/highlights.json` and `annotations/notes.json` SHALL contain empty arrays

### Requirement: Conversations stored as JSONL
The `conversations/` directory SHALL store conversation files as `<uuid>.jsonl`.

#### Scenario: Empty conversations directory on creation
- **WHEN** an ABF is created
- **THEN** `conversations/` SHALL exist and be empty

#### Scenario: Conversation file format
- **WHEN** a conversation is saved
- **THEN** the file SHALL use PI-compatible JSONL format with session header and message entries

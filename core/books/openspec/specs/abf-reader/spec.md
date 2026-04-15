## ADDED Requirements

### Requirement: Open reader from ABF handle
The system SHALL provide an `AbfReader::open(handle: AbfHandle) -> Result<AbfReader>` constructor that loads the TOC from the manifest, reads chapter file sizes for progress computation, and restores the last saved position from `reading-sessions/default.json` if one exists.

#### Scenario: Open with no saved position
- **WHEN** an ABF file has never been read (default session has no position)
- **THEN** `AbfReader::open` SHALL succeed and set current chapter to index 0, char offset 0

#### Scenario: Open with saved position
- **WHEN** an ABF file has a saved position `{ file: "content/ch-002.md", char_offset: 450 }`
- **THEN** `AbfReader::open` SHALL restore current chapter index to 2 and char offset to 450

### Requirement: Access current chapter metadata
The system SHALL expose a `chapter_info(&self) -> ChapterInfo` method returning the title, index, total chapter count, and file path of the current chapter.

#### Scenario: Chapter info at start
- **WHEN** reader is at chapter index 0
- **THEN** `chapter_info().index` SHALL be 0 and `chapter_info().total` SHALL equal the number of chapters in the TOC

### Requirement: Access current chapter content
The system SHALL expose a `chapter_content(&self) -> Result<String>` method returning the full markdown text of the current chapter.

#### Scenario: Content matches stored markdown
- **WHEN** `chapter_content()` is called at chapter index 0
- **THEN** the returned string SHALL match the content of `content/ch-000.md` in the ABF ZIP

### Requirement: Navigate forward and backward
The system SHALL provide `next_chapter(&mut self) -> Result<bool>` and `prev_chapter(&mut self) -> Result<bool>` that move the current index by one and reset `char_offset` to 0. They SHALL return `false` (not an error) when already at the boundary.

#### Scenario: Advance from first chapter
- **WHEN** `next_chapter()` is called at index 0
- **THEN** current index SHALL become 1 and char offset SHALL be 0, returning `true`

#### Scenario: Advance past last chapter
- **WHEN** `next_chapter()` is called at the last chapter index
- **THEN** current index SHALL remain unchanged and return `false`

#### Scenario: Go back from last chapter
- **WHEN** `prev_chapter()` is called at the last chapter
- **THEN** current index SHALL decrease by 1 and char offset SHALL be 0, returning `true`

#### Scenario: Go back before first chapter
- **WHEN** `prev_chapter()` is called at index 0
- **THEN** current index SHALL remain 0 and return `false`

### Requirement: Navigate to arbitrary chapter
The system SHALL provide `goto_chapter(&mut self, index: usize) -> Result<()>` that sets the current chapter to the given index and resets char offset to 0. It SHALL return an error if the index is out of bounds.

#### Scenario: Jump to valid chapter
- **WHEN** `goto_chapter(3)` is called and the book has at least 4 chapters
- **THEN** current index SHALL be 3 and char offset SHALL be 0

#### Scenario: Jump to out-of-bounds chapter
- **WHEN** `goto_chapter(999)` is called and the book has fewer than 1000 chapters
- **THEN** the method SHALL return an error

### Requirement: Report char offset after layout
The system SHALL provide `set_offset(&mut self, char_offset: usize)` so the client can record exactly where rendering stopped within the current chapter.

#### Scenario: Offset is stored
- **WHEN** `set_offset(800)` is called
- **THEN** `chapter_info().char_offset` SHALL reflect 800 and subsequent `save()` SHALL persist that value

### Requirement: Compute reading progress
The system SHALL expose `progress(&self) -> f64` returning a value in `[0.0, 1.0]` representing how far through the full book the reader is, computed from cumulative chapter sizes and current char offset.

#### Scenario: Progress increases with advancement
- **WHEN** the reader advances from chapter 0 to chapter 1
- **THEN** `progress()` SHALL return a value strictly greater than at chapter 0, offset 0

#### Scenario: Progress at start
- **WHEN** the reader is at chapter 0, offset 0
- **THEN** `progress()` SHALL return 0.0

### Requirement: Save and restore position
The system SHALL provide `save(&self) -> Result<()>` that writes the current chapter file and char offset into `reading-sessions/default.json` inside the ABF ZIP, using the existing `ReadingSession` / `write_session` mechanism.

#### Scenario: Position survives reopen
- **WHEN** `set_offset(250)` is called at chapter 1, then `save()`, then a new `AbfReader::open` on the same file
- **THEN** the new reader SHALL have current index 1 and char offset 250

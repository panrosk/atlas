## ADDED Requirements

### Requirement: Agent can fetch current chapter content
The system SHALL provide a tool for the agent to retrieve the full text of the current chapter.

#### Scenario: Fetch current chapter
- **WHEN** the agent calls `get_current_chapter()`
- **THEN** the tool returns the full markdown content of the chapter the reader is on
- **AND** includes chapter title, index, and total chapters in the response

#### Scenario: Fetch current chapter with no book open
- **WHEN** the agent calls `get_current_chapter()` with no reading session active
- **THEN** the tool returns an error: "No book is currently open"

### Requirement: Agent can fetch any chapter by index
The system SHALL provide a tool for the agent to retrieve any chapter's content by index.

#### Scenario: Fetch specific chapter
- **WHEN** the agent calls `get_chapter(index)` with a valid index
- **THEN** the tool returns the full markdown content of that chapter
- **AND** includes chapter title, index, and total chapters

#### Scenario: Fetch chapter with invalid index
- **WHEN** the agent calls `get_chapter(index)` with an out-of-range index
- **THEN** the tool returns an error describing valid range

### Requirement: Agent can retrieve the table of contents
The system SHALL provide a tool for the agent to get the full TOC of the open book.

#### Scenario: Get TOC
- **WHEN** the agent calls `get_toc()`
- **THEN** the tool returns an ordered list of `{index, title, file}` for all chapters
- **AND** marks the current chapter

### Requirement: Agent can retrieve annotations
The system SHALL provide a tool for the agent to read all highlights and notes from the open book.

#### Scenario: Get all annotations
- **WHEN** the agent calls `get_annotations()`
- **THEN** the tool returns all highlights `{id, text, chapter_title, created_at}` and notes `{id, text, body, chapter_title, created_at}`
- **AND** results are ordered by creation date

#### Scenario: Get annotations with no book open
- **WHEN** the agent calls `get_annotations()` with no book open
- **THEN** the tool returns an error: "No book is currently open"

### Requirement: Agent can create highlights and notes
The system SHALL provide tools for the agent to write annotations into the open book on the user's behalf.

#### Scenario: Add highlight
- **WHEN** the agent calls `add_highlight(text)` with quoted text
- **THEN** a new highlight is appended to `annotations/highlights.json` in the ABF
- **AND** the highlight is anchored to the current chapter (file, approximate offset)
- **AND** the tool returns the new highlight id

#### Scenario: Add note
- **WHEN** the agent calls `add_note(text, body)` with anchor text and note body
- **THEN** a new note is appended to `annotations/notes.json` in the ABF
- **AND** the tool returns the new note id

#### Scenario: Add annotation with no book open
- **WHEN** the agent calls any annotation write tool with no book open
- **THEN** the tool returns an error: "No book is currently open"

### Requirement: Agent receives reading context in system prompt
The system SHALL inject a reading context block into the agent's system prompt when a session is active, kept current on every navigation.

#### Scenario: System prompt includes reading state
- **WHEN** a reading session is active
- **THEN** the agent's effective system prompt includes: book title, author, current chapter title and index, total chapters, and progress percentage
- **AND** available slash commands are listed
- **AND** a note that chapter content is NOT in context and must be fetched via `get_current_chapter()` if needed

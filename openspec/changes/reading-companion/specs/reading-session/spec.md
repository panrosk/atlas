## ADDED Requirements

### Requirement: Open reading session from chat
The system SHALL open a book for reading within `atlas ai` when the user requests it, creating a new conversation inside the ABF and injecting reading context into the agent's system prompt.

#### Scenario: Open a valid ABF book
- **WHEN** the agent calls `open_reading_session(path)` with a valid ABF path
- **THEN** a new `conversations/<RFC3339-timestamp>.jsonl` is created inside the ABF with a header entry containing book title, author, chapter count, and position at open
- **AND** a `ReadingSessionState` is populated with the `AbfReader` restored to last saved position
- **AND** a reading context block is injected into the chat showing book title, current chapter, and progress

#### Scenario: Open a book that is already open
- **WHEN** the agent calls `open_reading_session` while a book is already open
- **THEN** the system closes the current session first, then opens the new one

#### Scenario: Open a non-existent file
- **WHEN** the agent calls `open_reading_session(path)` with a path that does not exist
- **THEN** the tool returns an error message and no session is created

### Requirement: Close reading session from chat
The system SHALL close the active reading session, persist final position, and return conversation routing to the global store.

#### Scenario: Close active session
- **WHEN** the agent calls `close_reading_session()`
- **THEN** the current `AbfReader` position is written to `reading-sessions/default.json` inside the ABF
- **AND** the reading context block is removed from the chat
- **AND** subsequent turns route to `~/.atlas/conversations/global/<YYYY-MM-DD>.jsonl`

#### Scenario: Close when no session is active
- **WHEN** the agent calls `close_reading_session()` with no book open
- **THEN** the tool returns a message indicating no session is active

### Requirement: Persist reading position on every navigation
The system SHALL update the reading position in the ABF after every navigation command.

#### Scenario: Position saved after /next-chapter
- **WHEN** the user runs `/next-chapter` and the chapter advances
- **THEN** the new chapter index and char offset are written to `reading-sessions/default.json` inside the ABF before the Reader block is rendered

### Requirement: Global conversation store when no book is open
The system SHALL route all chat turns to a per-day JSONL file when no reading session is active.

#### Scenario: Turn appended to global store
- **WHEN** the user sends a message with no book open
- **THEN** the turn is appended to `~/.atlas/conversations/global/<YYYY-MM-DD>.jsonl`
- **AND** the file is created if it does not exist

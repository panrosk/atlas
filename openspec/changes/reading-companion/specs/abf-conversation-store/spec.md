## ADDED Requirements

### Requirement: New conversation JSONL per reading session
The system SHALL create a new JSONL conversation file inside the ABF every time a reading session is opened.

#### Scenario: Conversation file created on session open
- **WHEN** `open_reading_session` is called
- **THEN** `conversations/<RFC3339-timestamp>.jsonl` is created inside the ABF
- **AND** the first line is a header entry: `{"type":"header","book_title":"...","author":"...","chapter_count":N,"position_at_open":{"chapter_index":N,"char_offset":N,"progress":0.34},"created_at":"..."}`
- **AND** all subsequent turns in this session append to this file

### Requirement: Turns appended incrementally
The system SHALL append each conversation turn to the active JSONL immediately, not on session close.

#### Scenario: User message appended immediately
- **WHEN** the user sends a message
- **THEN** a user turn entry is appended to the active JSONL before the agent responds

#### Scenario: Assistant message appended on completion
- **WHEN** the agent finishes streaming a response
- **THEN** the full assistant turn is appended to the active JSONL

#### Scenario: Reader block appended on navigation
- **WHEN** a navigation slash command executes
- **THEN** a reader entry is appended: `{"type":"reader","chapter_index":N,"chapter_title":"...","progress":0.34}`
- **AND** the chapter content is NOT stored in the JSONL (content is always fetched fresh from the ABF)

### Requirement: History picker for past conversations
The system SHALL provide a way to browse past conversations for the currently open book.

#### Scenario: List past conversations
- **WHEN** the user inputs `/history` with a book open
- **THEN** a list of past conversations is displayed showing: timestamp, chapter position at open, and the first user message of that session (as preview)
- **AND** conversations are ordered newest first

#### Scenario: View a past conversation
- **WHEN** the user selects a past conversation from the history picker
- **THEN** the full conversation is rendered read-only in the chat view
- **AND** a banner indicates "Viewing past session — <date>"
- **AND** the current active session remains unchanged

#### Scenario: No past conversations
- **WHEN** the user inputs `/history` and the book has only one conversation (the current session)
- **THEN** a message is displayed: "No past sessions for this book yet"

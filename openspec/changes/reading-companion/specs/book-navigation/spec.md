## ADDED Requirements

### Requirement: Slash commands intercepted before agent
The system SHALL intercept slash commands in the CLI input handler before routing to the agent. Navigation SHALL have zero LLM latency.

#### Scenario: /next-chapter advances to next chapter
- **WHEN** the user inputs `/next-chapter` with a book open
- **THEN** the `AbfReader` advances one chapter
- **AND** a `ChatMessage::Reader` block is rendered with the new chapter title, index, total chapters, progress percentage, and full chapter content
- **AND** the turn is appended to the active conversation JSONL as a Reader entry
- **AND** the agent is NOT called

#### Scenario: /next-chapter at last chapter
- **WHEN** the user inputs `/next-chapter` while on the last chapter
- **THEN** a message is displayed: "You've reached the last chapter"
- **AND** no navigation occurs

#### Scenario: /prev-chapter goes back one chapter
- **WHEN** the user inputs `/prev-chapter` with a book open
- **THEN** the `AbfReader` moves to the previous chapter
- **AND** a `ChatMessage::Reader` block is rendered for that chapter

#### Scenario: /prev-chapter at first chapter
- **WHEN** the user inputs `/prev-chapter` while on the first chapter
- **THEN** a message is displayed: "You're at the first chapter"
- **AND** no navigation occurs

#### Scenario: /goto-chapter jumps to specific chapter
- **WHEN** the user inputs `/goto-chapter <n>` where n is a valid chapter index
- **THEN** the `AbfReader` jumps to chapter n
- **AND** a `ChatMessage::Reader` block is rendered for that chapter

#### Scenario: /goto-chapter with invalid index
- **WHEN** the user inputs `/goto-chapter <n>` where n is out of range or non-numeric
- **THEN** an error is displayed: "Chapter <n> does not exist — book has <total> chapters"

#### Scenario: /chapter shows current chapter info
- **WHEN** the user inputs `/chapter` with a book open
- **THEN** the current chapter title, index, total chapters, and progress are displayed without re-rendering the full content

#### Scenario: Slash command with no book open
- **WHEN** the user inputs any navigation slash command with no book open
- **THEN** a message is displayed: "No book is currently open. Ask me to open one."

### Requirement: Reader block distinct from chat messages
The system SHALL render navigation output as a styled `ChatMessage::Reader` block visually distinct from assistant responses.

#### Scenario: Reader block rendering
- **WHEN** a Reader block is added to the chat
- **THEN** it SHALL display a header with chapter title and index, the full chapter content in a bordered block, and a footer with progress percentage
- **AND** it SHALL NOT be styled as an assistant chat bubble

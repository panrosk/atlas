## ADDED Requirements

### Requirement: Chat message display
The ChatView SHALL render a scrollable list of messages with distinct visual styling for user messages, assistant messages, and tool execution blocks.

#### Scenario: User message rendered
- **WHEN** ChatState contains a User message with text "hello"
- **THEN** the message is rendered with a "You:" label and the message text

#### Scenario: Assistant message rendered with markdown
- **WHEN** ChatState contains an Assistant message with markdown text (bold, italic, lists, code)
- **THEN** the message is rendered with an "AI:" label and markdown formatting applied (bold styled, lists indented, code blocks highlighted)

#### Scenario: Mixed message types in order
- **WHEN** ChatState contains User, ToolExecution, and Assistant messages in sequence
- **THEN** all three are rendered in order, each with distinct visual treatment

### Requirement: Tool execution display
The ChatView SHALL render tool executions as bordered inline blocks showing the tool name, input summary, output summary, and completion status.

#### Scenario: Tool in progress
- **WHEN** ChatState contains a ToolExecution with status Running
- **THEN** a bordered block is rendered showing the tool name and a spinning/pending indicator

#### Scenario: Tool completed
- **WHEN** ChatState contains a ToolExecution with status Done and an output summary
- **THEN** a bordered block is rendered showing the tool name, a success indicator, and the output summary

### Requirement: Streaming text display
The ChatView SHALL render an in-progress assistant message that grows as streaming deltas arrive, with a cursor indicator at the end.

#### Scenario: Streaming in progress
- **WHEN** ChatState contains an Assistant message with is_streaming=true
- **THEN** the message text is rendered with a block cursor character appended at the end

#### Scenario: Streaming complete
- **WHEN** an Assistant message transitions from is_streaming=true to is_streaming=false
- **THEN** the cursor indicator is removed and the final text is rendered normally

### Requirement: Message scrolling
The ChatView SHALL support scrolling through message history when messages exceed the visible area, with auto-scroll to the latest message during streaming.

#### Scenario: Auto-scroll on new content
- **WHEN** a new message is added or streaming text grows while scroll is at the bottom
- **THEN** the view auto-scrolls to show the latest content

#### Scenario: Manual scroll up
- **WHEN** the user presses Up/PageUp while the chat view is focused
- **THEN** the view scrolls up through message history and auto-scroll is paused

#### Scenario: Return to bottom
- **WHEN** the user presses End or types a new message after scrolling up
- **THEN** the view scrolls to the bottom and auto-scroll resumes

### Requirement: Single-line input
The ChatView SHALL provide a single-line text input at the bottom of the screen for composing messages.

#### Scenario: Type and send
- **WHEN** the user types text and presses Enter
- **THEN** the input text is emitted as a user message event and the input is cleared

#### Scenario: Empty submit ignored
- **WHEN** the user presses Enter with an empty input
- **THEN** no message is sent

#### Scenario: Input disabled during streaming
- **WHEN** the agent is currently streaming a response (is_streaming=true)
- **THEN** the input area shows a visual indicator that it is waiting and Enter does not send

### Requirement: Chat layout
The ChatView SHALL render a three-section layout: header bar, scrollable message area, and input bar.

#### Scenario: Layout rendered
- **WHEN** the ChatView is drawn to a terminal frame
- **THEN** the top row shows "Atlas AI" with model name and connection status, the middle area contains messages, and the bottom row contains the input field

### Requirement: Testable with mock data
The ChatView SHALL be constructable and renderable with a ChatState containing mock messages, without any agent or network dependency.

#### Scenario: Render with mock state
- **WHEN** a ChatState is constructed with hardcoded messages (user, assistant, tool execution)
- **THEN** the ChatView renders successfully to a ratatui test backend buffer

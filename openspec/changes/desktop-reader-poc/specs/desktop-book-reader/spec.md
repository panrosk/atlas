## ADDED Requirements

### Requirement: Open book from file path
The system SHALL open an `.epub` or `.abf` file by path and display its content. For `.epub` files, the system SHALL convert to ABF format on-the-fly before opening.

#### Scenario: Open an epub file
- **WHEN** the app launches with a path to a `.epub` file
- **THEN** the file is converted to ABF and its first chapter content is displayed

#### Scenario: Open an abf file
- **WHEN** the app launches with a path to a `.abf` file
- **THEN** the file is opened directly and its first chapter content is displayed

#### Scenario: Unsupported format
- **WHEN** the app launches with a path to an unsupported file format
- **THEN** an error is displayed and the app does not crash

### Requirement: Display book content as styled text
The system SHALL render chapter content (stored as markdown) as styled GPUI elements, distinguishing headings, paragraphs, code blocks, and blockquotes visually.

#### Scenario: Heading rendered with emphasis
- **WHEN** the current page contains a markdown heading
- **THEN** it is displayed larger and bolder than paragraph text

#### Scenario: Code block rendered in monospace
- **WHEN** the current page contains a fenced code block
- **THEN** it is displayed in a monospace font with a distinct background

#### Scenario: Blockquote rendered with visual distinction
- **WHEN** the current page contains a blockquote
- **THEN** it is displayed with a left border and muted color

### Requirement: Page navigation via keyboard
The system SHALL support navigating forward and backward through pages using the keyboard.

#### Scenario: Next page
- **WHEN** the user presses ArrowRight, `l`, or Space
- **THEN** the next page of the current chapter is displayed

#### Scenario: Previous page
- **WHEN** the user presses ArrowLeft or `h`
- **THEN** the previous page is displayed

#### Scenario: No next page at end of book
- **WHEN** the user presses next on the last page of the last chapter
- **THEN** the page does not change

#### Scenario: No previous page at start of book
- **WHEN** the user presses previous on the first page of the first chapter
- **THEN** the page does not change

### Requirement: Chapter navigation via keyboard
The system SHALL support jumping to the next and previous chapter using the keyboard.

#### Scenario: Next chapter
- **WHEN** the user presses `]`
- **THEN** the first page of the next chapter is displayed

#### Scenario: Previous chapter
- **WHEN** the user presses `[`
- **THEN** the first page of the previous chapter is displayed

### Requirement: TOC sidebar toggle
The system SHALL display a table of contents sidebar that can be shown or hidden, listing all chapters. Clicking a chapter entry SHALL navigate to that chapter.

#### Scenario: Toggle TOC on
- **WHEN** the user presses `t` and the TOC is hidden
- **THEN** the TOC sidebar becomes visible, listing all chapter titles

#### Scenario: Toggle TOC off
- **WHEN** the user presses `t` and the TOC is visible
- **THEN** the TOC sidebar is hidden

#### Scenario: Navigate via TOC
- **WHEN** the user clicks a chapter title in the TOC
- **THEN** the reader navigates to the first page of that chapter

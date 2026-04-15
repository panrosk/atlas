## ADDED Requirements

### Requirement: User can read bookmark content in terminal
The system SHALL provide an interactive terminal reader for bookmarked web articles with page-based navigation and progress tracking.

#### Scenario: Open bookmark for reading
- **WHEN** user runs `atlas bookmarks read <slug>` with a valid slug
- **THEN** system opens an interactive TUI reader showing the bookmark content

#### Scenario: Bookmark not found
- **WHEN** user runs `atlas bookmarks read <slug>` with an invalid slug
- **THEN** system displays an error message "Bookmark not found" and exits

#### Scenario: Bookmark not fetched
- **WHEN** user runs `atlas bookmarks read <slug>` for a bookmark with status other than Fetched
- **THEN** system displays status (e.g., "Bookmark is pending fetch") and exits

### Requirement: User can navigate pages
The system SHALL support page-based navigation for reading bookmark content.

#### Scenario: Navigate to next page
- **WHEN** user presses right arrow, 'n', or space while reading
- **THEN** system advances to the next page if available

#### Scenario: Navigate to previous page
- **WHEN** user presses left arrow or 'p' while reading
- **THEN** system goes back to the previous page if available

#### Scenario: Navigate to start
- **WHEN** user presses 'g' or Home while reading
- **THEN** system jumps to the first page

#### Scenario: Navigate to end
- **WHEN** user presses 'G' or End while reading
- **THEN** system jumps to the last page

#### Scenario: Page boundary indication
- **WHEN** user is on the first page and tries to go back, or on the last page and tries to go forward
- **THEN** system ignores the input (no action taken)

### Requirement: User can see reading progress
The system SHALL display reading progress information while reading.

#### Scenario: Progress bar display
- **WHEN** user is reading a bookmark
- **THEN** system displays a progress indicator showing approximate position in the article

#### Scenario: Header information
- **WHEN** user is reading a bookmark
- **THEN** system displays the article title and source domain in the header

### Requirement: User can exit the reader
The system SHALL provide clear exit mechanisms.

#### Scenario: Exit with q or Escape
- **WHEN** user presses 'q' or Escape while reading
- **THEN** system saves reading position and exits to the terminal

#### Scenario: Exit saves progress
- **WHEN** user exits the reader after reading some content
- **THEN** system persists the reading position to the ABF session file

### Requirement: Reader restores previous position
The system SHALL restore the last reading position when reopening a bookmark.

#### Scenario: Restore position on reopen
- **WHEN** user opens a bookmark that was previously read
- **THEN** system resumes from the last saved position

#### Scenario: First-time read starts at beginning
- **WHEN** user opens a bookmark that has never been read
- **THEN** system starts at the first page

### Requirement: Help is available
The system SHALL provide in-reader help for keyboard shortcuts.

#### Scenario: Display help
- **WHEN** user presses '?' while reading
- **THEN** system displays a help overlay showing available keyboard shortcuts

#### Scenario: Dismiss help
- **WHEN** user presses any key while help is displayed
- **THEN** system dismisses the help overlay and returns to reading

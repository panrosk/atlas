## ADDED Requirements

### Requirement: Feed picker screen
The system SHALL display a list of subscribed feeds when `atlas feeds read` is invoked with no argument.

#### Scenario: Feed picker shown with feeds
- **WHEN** user runs `atlas feeds read` with no argument
- **THEN** system shows a TUI list of subscribed feeds; user navigates with arrow keys and selects with Enter to open the article list

#### Scenario: Feed picker with no feeds
- **WHEN** user runs `atlas feeds read` and no feeds are subscribed
- **THEN** system prints a message directing the user to run `atlas feeds add`

### Requirement: Article list screen
The system SHALL display a scrollable list of articles for a feed, showing read/unread state.

#### Scenario: Article list rendered
- **WHEN** user opens a feed in the reader
- **THEN** system displays a list of articles with title, date, and a read/unread indicator; unread articles are visually distinct

#### Scenario: Navigate article list
- **WHEN** user presses arrow keys in the article list
- **THEN** selection moves up/down through the article list

#### Scenario: Open article
- **WHEN** user presses Enter on an article in the list
- **THEN** system opens the article content screen for that article and marks it as read in `metadata.json`

#### Scenario: Mark article unread
- **WHEN** user presses `u` on a read article in the list
- **THEN** system removes that article's ID from `read_articles` in `metadata.json` and updates the indicator

#### Scenario: Return to article list from content
- **WHEN** user presses `q` or `Escape` in the article content screen
- **THEN** system returns to the article list screen

#### Scenario: Return to feed picker from article list
- **WHEN** user presses `q` or `Escape` in the article list screen
- **THEN** system returns to the feed picker (or exits if opened with explicit feed name)

### Requirement: Article content screen
The system SHALL display the full content of an article with line-by-line scrolling.

#### Scenario: Article content displayed
- **WHEN** user opens an article
- **THEN** system renders the full markdown content of the article's ABF chapter in the terminal

#### Scenario: Scroll through article
- **WHEN** user presses arrow keys or Page Up/Down in the article content screen
- **THEN** content scrolls line by line (arrow keys) or by page (Page Up/Down)

#### Scenario: No pagination
- **WHEN** article content is rendered
- **THEN** system does NOT paginate content; the full article is scrollable as a continuous document

### Requirement: Direct feed open by name
The system SHALL open the article list directly when a feed name is provided.

#### Scenario: Open feed by name
- **WHEN** user runs `atlas feeds read <name>`
- **THEN** system skips the feed picker and opens the article list for `<name>` directly

#### Scenario: Feed name not found
- **WHEN** user runs `atlas feeds read <name>` and no feed with that slug exists
- **THEN** system prints an error message and exits

## ADDED Requirements

### Requirement: Feed article content uses paginated reader
Feed article content SHALL be displayed using the shared `MarkdownReader` component with viewport-aware pagination, identical to the bookmarks reading experience.

#### Scenario: Article opens in paginated reader
- **WHEN** user selects an article from the article list
- **THEN** a full-screen paginated reader opens with the article content, a header showing the article title, and a footer with a progress bar and page indicator

#### Scenario: Reader keybindings match bookmarks
- **WHEN** user is reading a feed article
- **THEN** `n`/`Space`/`→` advances pages, `p`/`←` goes back, `g`/`Home` jumps to first, `G`/`End` jumps to last, `?`/`h` toggles help overlay, `q`/`Esc` returns to article list

#### Scenario: Help overlay is available
- **WHEN** user presses `?` or `h` while reading
- **THEN** a help overlay appears listing all keyboard shortcuts; pressing any key dismisses it

#### Scenario: Terminal resize re-paginates
- **WHEN** terminal is resized while reading
- **THEN** content is re-paginated for the new dimensions without losing the current position

#### Scenario: Returning to article list after reading
- **WHEN** user presses `q` or `Esc` in the reader
- **THEN** the article list is shown again with the same selection and read/unread state

### Requirement: Feed article header shows article title
The article reader header SHALL display the article's human-readable title, not its internal ID or slug.

#### Scenario: Title shown in reader header
- **WHEN** a feed article is opened for reading
- **THEN** the header displays the article title from `ArticleSummary.title`

### Requirement: Feed article list header shows feed title
The article list screen header SHALL display the feed's human-readable title, not its slug.

#### Scenario: Feed title shown in article list header
- **WHEN** the article list screen is displayed
- **THEN** the header shows the feed's title (e.g. "Hacker News") not its slug (e.g. "hacker-news")

### Requirement: Article list items show publication date
Each article list item SHALL display the article's publication date as secondary metadata when available.

#### Scenario: Published date shown on article item
- **WHEN** an article has a `published_at` value
- **THEN** the article list item displays the date (first 10 characters, e.g. `2024-01-15`) in a muted style alongside the title

#### Scenario: Missing date handled gracefully
- **WHEN** an article has no `published_at` value
- **THEN** the article list item displays the title and read/unread indicator without a date field

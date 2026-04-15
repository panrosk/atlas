## ADDED Requirements

### Requirement: Save URL as bookmark
The system SHALL allow users to save a URL as a bookmark, creating a local archive of the web page content for offline reading.

#### Scenario: Save valid URL
- **WHEN** user runs `atlas bookmarks add <url>`
- **THEN** system creates a bookmark record with status "pending"
- **AND** system extracts source_domain from the URL
- **AND** system sets saved_at to current timestamp
- **AND** system triggers immediate content fetch

#### Scenario: Save duplicate URL
- **WHEN** user tries to save a URL that already exists
- **THEN** system returns an error indicating the bookmark already exists
- **AND** no new bookmark is created

#### Scenario: Save invalid URL
- **WHEN** user runs `atlas bookmarks add <invalid-url>`
- **THEN** system returns an error indicating the URL is invalid
- **AND** no bookmark is created

### Requirement: Fetch and archive web content
The system SHALL fetch web page content after a bookmark is saved and store it as an ABF file for offline reading.

#### Scenario: Fetch succeeds
- **WHEN** system fetches a bookmark URL and extracts content
- **THEN** system creates ABF file at ~/.atlas/bookmarks/<slug>/article.abf
- **AND** system updates bookmark status to "fetched"
- **AND** system stores abf_path in the database

#### Scenario: Fetch fails due to network error
- **WHEN** system fails to fetch due to network error
- **THEN** system sets bookmark status to "failed"
- **AND** system stores the error for retry

#### Scenario: Fetch fails due to paywall
- **WHEN** system receives HTTP 200 but cannot extract article content
- **THEN** system sets bookmark status to "paywalled"
- **AND** system stores a minimal stub for manual review

#### Scenario: Fetch fails due to short content
- **WHEN** system extracts less than 100 words of content
- **THEN** system sets bookmark status to "failed"
- **AND** system marks for manual review

### Requirement: Extract metadata from web page
The system SHALL extract metadata (title, author, published date) from the web page to enrich the bookmark.

#### Scenario: Extract Open Graph metadata
- **WHEN** web page contains og:title, og:author, og:published_time
- **THEN** system populates title, author, published_at fields from meta tags

#### Scenario: Fallback to page title
- **WHEN** og:title is not present but <title> tag exists
- **THEN** system uses <title> tag as bookmark title

#### Scenario: No metadata available
- **WHEN** web page has no extractable metadata
- **THEN** system uses URL as fallback title
- **AND** author and published_at remain null

### Requirement: List bookmarks
The system SHALL provide a command to list all saved bookmarks with their status.

#### Scenario: List all bookmarks
- **WHEN** user runs `atlas bookmarks list`
- **THEN** system displays all bookmarks sorted by saved_at descending
- **AND** shows title, URL domain, status, and read state

#### Scenario: List filtered by status
- **WHEN** user runs `atlas bookmarks list --status failed`
- **THEN** system displays only bookmarks with "failed" status

### Requirement: Read bookmark content
The system SHALL allow users to read bookmarked content in the TUI reader.

#### Scenario: Read fetched bookmark
- **WHEN** user runs `atlas bookmarks read <slug>` on a fetched bookmark
- **THEN** system opens the TUI reader with the archived content

#### Scenario: Read pending/failed bookmark
- **WHEN** user runs `atlas bookmarks read <slug>` on non-fetched bookmark
- **THEN** system returns an error indicating content is not available

### Requirement: Mark bookmark as read
The system SHALL track read/unread state for each bookmark.

#### Scenario: Mark as read
- **WHEN** user reads a bookmark
- **THEN** system sets read_at timestamp
- **AND** bookmark appears as read in list

#### Scenario: Mark as unread
- **WHEN** user toggles bookmark read state
- **THEN** system clears read_at timestamp
- **AND** bookmark appears as unread in list

### Requirement: Add tags to bookmark
The system SHALL allow users to add tags to bookmarks for organization.

#### Scenario: Add tags on save
- **WHEN** user runs `atlas bookmarks add <url> --tags tech,programming`
- **THEN** system stores tags in bookmark record
- **AND** tags are stored in ABF metadata

#### Scenario: Add tags to existing bookmark
- **WHEN** user runs `atlas bookmarks tag <slug> add <tag>`
- **THEN** system appends tag to bookmark
- **AND** updates ABF metadata

### Requirement: Add note to bookmark
The system SHALL allow users to add personal notes to bookmarks.

#### Scenario: Add note on save
- **WHEN** user runs `atlas bookmarks add <url> --note "my thoughts"`
- **THEN** system stores note in bookmark record
- **AND** note is stored in ABF metadata

#### Scenario: Update note
- **WHEN** user runs `atlas bookmarks note <slug> "new note"`
- **THEN** system updates the note field
- **AND** updates ABF metadata

### Requirement: Delete bookmark
The system SHALL allow users to delete bookmarks and remove archived content.

#### Scenario: Delete bookmark
- **WHEN** user runs `atlas bookmarks remove <slug>`
- **THEN** system deletes bookmark from database
- **AND** removes ABF file from filesystem

### Requirement: Retry failed fetch
The system SHALL allow users to retry fetching failed bookmarks.

#### Scenario: Retry all failed
- **WHEN** user runs `atlas bookmarks fetch`
- **THEN** system retries all bookmarks with status "failed" or "pending"
- **AND** updates status based on fetch result

#### Scenario: Retry single bookmark
- **WHEN** user runs `atlas bookmarks fetch <slug>`
- **THEN** system retries only that specific bookmark
- **AND** updates status based on fetch result

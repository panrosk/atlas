## ADDED Requirements

### Requirement: Book detail panel opens on book selection
The Library component SHALL render a side panel on the right when a book is selected (clicked in grid, list, or currently-reading shelf). The panel SHALL show the book's full metadata. The main library area SHALL shrink horizontally to accommodate the panel. Only one panel (detail or add-book) may be open at a time.

#### Scenario: Clicking a book opens the detail panel
- **WHEN** the user clicks a book card in grid or list view
- **THEN** the book detail panel slides in from the right showing that book's metadata

#### Scenario: Opening a second book replaces the panel contents
- **WHEN** the detail panel is open for book A and the user clicks book B
- **THEN** the panel updates to show book B's metadata without closing and reopening

#### Scenario: Panel can be dismissed
- **WHEN** the user clicks a close button or presses Escape
- **THEN** the detail panel closes and the library returns to full width

### Requirement: Book detail panel displays full metadata
The panel SHALL display: cover image (large), title, author, format badge, source type, read status, reading progress (if any), date added, started date (if any), finished date (if any), series name and position (if any), publisher, publication date, page count, rating (stars), tags, and description.

#### Scenario: All available metadata fields are shown
- **WHEN** the detail panel opens for a book with fully populated metadata
- **THEN** all metadata fields are visible in the panel

#### Scenario: Empty optional fields are hidden
- **WHEN** a book has no description, no series, and no rating
- **THEN** those fields are not rendered (no empty placeholders)

### Requirement: Book detail panel allows inline metadata editing
The panel SHALL allow editing: title, author, rating (star picker), read status (selector), tags (add/remove chips), and notes. Changes SHALL be saved to `BookService::update_book` when the user confirms (explicit Save button or on-blur for individual fields — implementation choice per design.md). On success, the book in the library list SHALL update immediately.

#### Scenario: Editing title and saving updates the library
- **WHEN** the user edits the title field in the detail panel and saves
- **THEN** the book's title is updated in the service and the library card/row reflects the new title

#### Scenario: Changing read status updates the book
- **WHEN** the user changes the read status selector from "To Read" to "Reading"
- **THEN** `BookService::update_status` is called and the library reflects the new status immediately

#### Scenario: Adding a tag updates the book's tag list
- **WHEN** the user types a tag and confirms in the tag field
- **THEN** the tag is added to the book and persisted

### Requirement: Book detail panel provides an Open button
The panel SHALL display an "Open" (or "Read") button that opens the book in the reader window, matching the current behavior of clicking a card directly.

#### Scenario: Open button launches the reader
- **WHEN** the user clicks "Open" in the detail panel
- **THEN** a new reader window opens for that book, same as the current direct-click behavior

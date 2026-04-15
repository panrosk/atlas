## ADDED Requirements

### Requirement: Library supports Grid view mode
The Library component SHALL render books as a responsive grid of cover cards. This is the default view mode. Each card SHALL display the book cover image (or a placeholder), truncated title, and truncated author.

#### Scenario: Default view is Grid
- **WHEN** the Library is first rendered with no persisted state
- **THEN** books are displayed in a responsive grid of cover cards

#### Scenario: Grid reflows on window resize
- **WHEN** the window is resized
- **THEN** the number of columns adjusts to fit the available width without horizontal overflow

### Requirement: Library supports List view mode
The Library component SHALL render books as a vertical list of rows. Each row SHALL display: a small cover thumbnail, title, author, reading status badge, reading progress bar (if progress exists), and star rating (if rated).

#### Scenario: List rows show all key metadata
- **WHEN** List view is active
- **THEN** each row shows thumbnail, title, author, status, progress bar (when available), and rating (when set)

#### Scenario: List rows are clickable
- **WHEN** the user clicks a list row
- **THEN** the book detail panel opens for that book

### Requirement: Library supports Collections view mode
The Library component SHALL render books grouped by their assigned collections. Each group SHALL display the collection name as a section header (with collection color if set). Books belonging to no collection SHALL appear under an "Uncollected" group at the end.

#### Scenario: Collections are shown as named groups
- **WHEN** Collections view is active and collections are loaded
- **THEN** books are rendered in sections, each headed by the collection name

#### Scenario: Uncollected books are grouped separately
- **WHEN** Collections view is active and some books have no collection
- **THEN** those books appear under an "Uncollected" section at the bottom

#### Scenario: Collections view with no collections loaded
- **WHEN** Collections view is active but no Collection objects are available
- **THEN** all books are shown in a single ungrouped list with a notice indicating collections could not be loaded

### Requirement: View mode toolbar allows switching between modes
The Library component SHALL render a toolbar with three toggle buttons (Grid, List, Collections). The active mode SHALL be visually distinguished. Selecting a mode SHALL immediately re-render the book list in that mode without losing filter or sort state.

#### Scenario: Switching view mode preserves filters
- **WHEN** the user has an active status filter and switches from Grid to List view
- **THEN** the same filtered set of books is displayed in List layout

#### Scenario: Active view mode button is highlighted
- **WHEN** Grid view is active
- **THEN** the Grid button appears selected/highlighted and List and Collections buttons do not

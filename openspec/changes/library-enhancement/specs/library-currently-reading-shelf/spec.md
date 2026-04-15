## ADDED Requirements

### Requirement: Currently Reading shelf appears when applicable
The Library component SHALL render a horizontal scrollable strip of book cards at the top of the library content area when at least one book has `ReadStatus::Reading`. The strip SHALL be labeled "Currently Reading". When no book is being read, the strip SHALL not be rendered.

#### Scenario: Shelf appears when a book is in progress
- **WHEN** at least one book has `ReadStatus::Reading`
- **THEN** a "Currently Reading" labeled horizontal strip appears above the main book grid/list

#### Scenario: Shelf is hidden when nothing is being read
- **WHEN** no book has `ReadStatus::Reading`
- **THEN** no "Currently Reading" strip is shown

### Requirement: Currently Reading shelf books are clickable
Each book in the Currently Reading shelf SHALL be clickable and SHALL open the book detail panel for that book (not the reader directly).

#### Scenario: Clicking a shelf card opens detail panel
- **WHEN** the user clicks a book in the Currently Reading shelf
- **THEN** the book detail panel opens for that book

### Requirement: Currently Reading shelf is excluded from active status filter
The Currently Reading shelf SHALL always show all `ReadStatus::Reading` books regardless of the active status chip filter. The main library grid/list below it SHALL still respect the active filter.

#### Scenario: Shelf visible even when "To Read" filter is active
- **WHEN** the "To Read" chip is active and the user has books with Reading status
- **THEN** the Currently Reading shelf still appears above the filtered main list

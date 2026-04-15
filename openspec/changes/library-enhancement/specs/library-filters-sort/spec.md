## ADDED Requirements

### Requirement: Status chip filter
The Library component SHALL render a row of status chip buttons: All, Reading, To Read, Finished. Selecting a chip SHALL filter the displayed book list to only books matching that `ReadStatus`. "All" shows all books regardless of status. Only one chip may be active at a time.

#### Scenario: Selecting "Reading" chip filters to in-progress books
- **WHEN** the user clicks the "Reading" chip
- **THEN** only books with `ReadStatus::Reading` are displayed

#### Scenario: Selecting "All" clears status filter
- **WHEN** the user clicks the "All" chip after another chip was active
- **THEN** all books are displayed regardless of status

### Requirement: Text search input
The Library component SHALL render a text input in the toolbar. As the user types, the book list SHALL be filtered client-side to books whose title or author contains the search string (case-insensitive). Filtering SHALL happen without any async call.

#### Scenario: Search filters by title
- **WHEN** the user types "ring" in the search input
- **THEN** only books whose title contains "ring" (case-insensitive) are shown

#### Scenario: Search filters by author
- **WHEN** the user types an author name fragment in the search input
- **THEN** books by matching authors are included in the results

#### Scenario: Empty search shows all books
- **WHEN** the search input is cleared
- **THEN** the full (status-filtered) book list is shown

### Requirement: Sort control
The Library component SHALL render a sort selector with options: Title (A-Z), Author (A-Z), Date Added (newest), Date Added (oldest), Rating (highest), Progress (highest). The selected sort SHALL be applied to the filtered book list before rendering. Default sort is Date Added (newest).

#### Scenario: Sort by Title orders books alphabetically
- **WHEN** the user selects "Title (A-Z)"
- **THEN** books are rendered in ascending alphabetical order by title

#### Scenario: Sort by Rating puts highest-rated books first
- **WHEN** the user selects "Rating (highest)"
- **THEN** books with a rating are shown first in descending order; unrated books appear at the end

#### Scenario: Sort state persists across view mode changes
- **WHEN** the user selects "Author (A-Z)" then switches to List view
- **THEN** books in List view are also sorted by author

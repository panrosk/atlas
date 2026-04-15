## ADDED Requirements

### Requirement: Add Book button in toolbar
The Library toolbar SHALL display an "+ Add Book" button. Clicking it SHALL open the Add Book panel within the main window, using the same side panel mechanism as the book detail panel.

#### Scenario: Add Book button is always visible
- **WHEN** the library is rendered in any view mode
- **THEN** the "+ Add Book" button is visible in the toolbar

#### Scenario: Clicking Add Book opens the panel
- **WHEN** the user clicks "+ Add Book"
- **THEN** the Add Book panel slides in from the right, replacing any open book detail panel

### Requirement: Add Book via file import
The Add Book panel SHALL provide a "Import File" option that invokes the system file picker. The user SHALL be able to select a file (EPUB, PDF, MOBI, AZW3, or other supported formats). After selection, the system SHALL call `BookService::create_book` with the file path and infer format from the file extension. On success, the book SHALL appear in the library immediately.

#### Scenario: File picker opens on import action
- **WHEN** the user clicks "Import File" in the Add Book panel
- **THEN** the system file picker opens filtered to supported book file extensions

#### Scenario: Successful import adds book to library
- **WHEN** the user selects a valid EPUB file
- **THEN** the file is imported, a new `Book` record is created, and the book appears in the library grid/list

#### Scenario: Unsupported file type shows error
- **WHEN** the user selects a file with an unsupported extension
- **THEN** an inline error message is shown in the Add Book panel

### Requirement: Add Book via manual entry
The Add Book panel SHALL provide a "Manual Entry" form with fields: Title (required), Author (optional), ISBN (optional), Format (selector), Status (selector, default: To Read). Submitting the form SHALL call `BookService::create_book` with the entered data. On success, the panel SHALL close and the new book SHALL appear in the library.

#### Scenario: Submitting manual entry with required fields creates a book
- **WHEN** the user fills in Title and clicks "Add"
- **THEN** a new Book is created and appears in the library

#### Scenario: Empty title prevents submission
- **WHEN** the user attempts to submit with an empty Title field
- **THEN** an inline validation message is shown and no book is created

#### Scenario: Add Book panel can be dismissed
- **WHEN** the user clicks a close/cancel button or presses Escape
- **THEN** the Add Book panel closes without creating a book

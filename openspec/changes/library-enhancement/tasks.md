## 1. Library State Architecture

- [x] 1.1 Convert `Library` from a transient struct to a stateful component: add fields `view_mode`, `status_filter`, `search_query`, `sort_by`, and owned `books: Vec<(Book, Option<Handle>)>`
- [x] 1.2 Add `Library::set_books()` method so `Atlas` can push updated book lists after add/update operations
- [x] 1.3 Store `Library` as a field in `Atlas` (initialized at boot) instead of constructing it transiently in `view()`
- [x] 1.4 Expand `LibraryMessage` enum with new variants: `ViewModeChanged`, `StatusFilterChanged`, `SearchQueryChanged`, `SortChanged`, `BookSelected`, `PanelClosed`, `AddBookPressed`
- [x] 1.5 Update `Atlas::update()` to delegate library messages to `library.update()` and handle returned effects (open reader, save book, etc.)

## 2. Filter, Sort, and Search

- [x] 2.1 Add `apply_filters_and_sort()` private method on `Library` that returns a filtered+sorted slice given current `status_filter`, `search_query`, and `sort_by`
- [x] 2.2 Implement status chip filter bar (All / Reading / To Read / Finished) in `Library::view()`
- [x] 2.3 Implement text search input widget in the toolbar; emit `SearchQueryChanged` on input
- [x] 2.4 Implement sort selector (PickList or button group) with options: Title, Author, Date Added (newest/oldest), Rating, Progress

## 3. View Mode Toolbar

- [x] 3.1 Add view mode toggle buttons (Grid / List / Collections) to the toolbar
- [x] 3.2 Wire toggle buttons to emit `ViewModeChanged` and update `Library.view_mode`
- [x] 3.3 Visually highlight the active view mode button

## 4. List View

- [x] 4.1 Implement `BookListRow` component in `library.rs` (or a new `list_row.rs`) with: small cover thumbnail, title, author, status badge, progress bar + percentage, star rating
- [x] 4.2 Render the filtered+sorted book list as `BookListRow` items when `view_mode == List`
- [x] 4.3 Make list rows emit `BookSelected` on click

## 5. Progress Indicators

- [x] 5.1 Add a thin progress bar at the bottom of the grid card cover area (proportional to `progress_percent`, hidden when `progress == None`)
- [x] 5.2 Add inline progress bar + numeric percentage to `BookListRow`

## 6. Currently Reading Shelf

- [x] 6.1 Filter books with `ReadStatus::Reading` for the shelf (independent of active status filter)
- [x] 6.2 Render a horizontal scrollable strip labeled "Currently Reading" above the main content when at least one reading book exists
- [x] 6.3 Wire shelf card clicks to emit `BookSelected`

## 7. Collections View

- [x] 7.1 Add `collections: Vec<Collection>` field to `Atlas`; load all collections at boot via `BookService` (or `CollectionService`)
- [x] 7.2 Pass `collections` slice into `Library` alongside books
- [x] 7.3 Implement collections view: group books by `book.collections`, render section headers with collection name (and color if set)
- [x] 7.4 Add "Uncollected" section at the bottom for books with no collection membership
- [x] 7.5 Handle empty collections case with graceful fallback notice

## 8. Book Detail Panel

- [x] 8.1 Create `src/components/book_detail.rs` with a `BookDetailPanel` struct holding the selected `Book` and `edit_state`
- [x] 8.2 Implement read-only metadata display: cover (large), title, author, format, source, status, progress, dates, series, publisher, publication date, page count, rating, tags, description
- [x] 8.3 Implement "Open" button that emits an `OpenBook` effect (same as current card click)
- [ ] 8.4 Implement editable fields: title (TextInput), author (TextInput), rating (star picker), read status (selector), tags (add/remove chips), notes (multiline TextInput)
- [ ] 8.5 Add "Save" button that calls `BookService::update_book` with changed fields; update the book in `atlas.books` and call `library.set_books()` on success
- [x] 8.6 Integrate panel into `Library::view()`: when `selected_book.is_some()`, split the layout — library on the left, panel on the right
- [x] 8.7 Add close button and Escape key handling to dismiss the panel

## 9. Add Book Panel

- [ ] 9.1 Create add-book panel state in `Library` (or a dedicated `AddBookPanel` struct): tracks active tab (Import / Manual), form field values, and error message
- [ ] 9.2 Implement "Import File" tab: button to open async file picker (`rfd::AsyncFileDialog`), display selected file path, submit calls `BookService::create_book` with file path and inferred format
- [ ] 9.3 Implement "Manual Entry" tab: Title (required), Author, ISBN, Format selector, Status selector; validate non-empty title before submission
- [ ] 9.4 On successful add, call `library.set_books()` with the updated book list and close the panel
- [ ] 9.5 Add error display for failed imports or validation failures
- [x] 9.6 Add "+ Add Book" button to the toolbar that opens the add-book panel (closing any open detail panel)
- [ ] 9.7 Add `rfd` dependency to `apps/desktop/Cargo.toml` if not already present

## 10. Wiring and Cleanup

- [x] 10.1 Update `mod.rs` to export `book_detail` module
- [x] 10.2 Remove `InfiniteLibrary` from navigation if superseded, or keep as a separate toggle — confirm with design intent
- [x] 10.3 Verify window resize still updates `Library` width correctly with the new stateful architecture
- [ ] 10.4 Smoke test: add a book via file import, verify it appears in library
- [ ] 10.5 Smoke test: edit a book title in the detail panel, verify it persists after app restart

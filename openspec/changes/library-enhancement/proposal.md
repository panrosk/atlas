## Why

The desktop library is a static grid of book cards with no interactivity beyond opening a reader window. Users cannot search, filter, sort, add books, view reading progress at a glance, or edit book metadata — all of which are core expectations of a reading management app.

## What Changes

- The `Library` component becomes stateful, owning `view_mode`, `search_query`, `sort_by`, and `status_filter`
- Three view modes: Grid (current), List (new), Collections (new)
- Shallow filter bar: status chips (All / Reading / To Read / Finished) and a text search input
- Sort controls: title, author, added date, rating, progress, recently read
- Progress indicators on grid cards (thin bar at card bottom) and list rows (inline bar)
- "Currently Reading" horizontal shelf shown at top when at least one book has `ReadStatus::Reading`
- Add Book flow: file import (EPUB, PDF, etc.) and manual entry form
- Book detail panel: slide-in or side panel showing full metadata, with inline editing for title, author, tags, rating, status, notes
- Collections view requires loading `Collection` domain alongside books in `Atlas`

## Capabilities

### New Capabilities

- `library-view-modes`: Grid, List, and Collections view rendering with toggle controls
- `library-filters-sort`: Status chip filters, text search, and sort controls within the Library component
- `library-progress-display`: Reading progress indicators on cards and list rows
- `library-currently-reading-shelf`: Horizontal shelf for in-progress books at top of library
- `library-add-book`: Add book via file import or manual entry form
- `library-book-detail-panel`: Side panel for viewing and editing book metadata

### Modified Capabilities

## Impact

- `apps/desktop/src/components/library.rs`: Major rewrite — Library becomes stateful with `update()` owning filter/sort/view state
- `apps/desktop/src/main.rs`: Atlas must load `Collection` list alongside books; `LibraryMessage` variants expand
- `core/books/src/services/book.rs`: No changes needed — `create_book`, `search_books`, `list_books`, `update_book` already exist
- `core/books/src/domain/collection.rs`: `Collection` struct already defined, needs to be loaded in app boot
- New file: `apps/desktop/src/components/book_detail.rs` for the detail/edit panel
- Iced `TextInput` widget needed for search and form fields; `PickList` for sort/status selectors

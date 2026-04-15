## Context

The desktop app is built with Iced (Rust GUI framework) using a daemon/multi-window architecture. The current `Library` component is fully stateless — it takes a `&[(Book, Option<Handle>)]` slice and a width, produces a view, and discards all intermediate state on every frame. The `Atlas` struct in `main.rs` owns the book list and delegates to `Library` transiently.

The `BookService` already supports `create_book`, `update_book`, `search_books`, `list_books` (with status/tag/collection filters), and `scan_and_import`. The `Collection` domain is defined but not loaded at runtime. The `Book` domain carries `read_status`, `progress`, `tags`, `collections`, `metadata.rating`, `metadata.series_name`, etc. — all unused by the current library UI.

## Goals / Non-Goals

**Goals:**
- Make `Library` a stateful component that owns view mode, filter, sort, and search state
- Implement Grid, List, and Collections view modes with a toolbar toggle
- Add a shallow filter bar (status chips + text search)
- Add sort controls
- Show reading progress on cards and list rows
- Show a "Currently Reading" shelf when applicable
- Add an "Add Book" flow (file import + manual entry)
- Add a book detail/edit panel as a side panel within the main window

**Non-Goals:**
- Deep filter UI (genre, language, source, date ranges) — deferred
- Nested collections in the collections view — flat grouping only for now
- Tag browser sidebar — deferred
- Timeline view — deferred
- Bulk editing — deferred

## Decisions

### Decision 1: Library owns its own state

**Chosen**: `Library` becomes a proper stateful struct stored in `Atlas`, not reconstructed transiently on each view call.

**Rationale**: Search query, view mode, active sort, and filter selections must survive between frames. The current pattern of `Library::new(&atlas.books, width).view()` cannot hold that state. Storing `Library` in `Atlas` is the simplest extension of the existing architecture — `Atlas` already owns `readers: HashMap<Id, Reader>` as stateful components.

**Alternative considered**: Store all filter/sort state directly in `Atlas`. Rejected because it couples `Atlas` with library-specific concerns and makes `Atlas` grow unboundedly as features are added.

**Migration**: `Atlas` changes from calling `Library::new(...)` transiently to storing a `Library` field initialized at boot. `Library::update()` is called for library messages; `Library::view()` is called for rendering.

---

### Decision 2: Book detail panel is a side panel within the main window, not a new window

**Chosen**: When a book is selected, a detail/edit panel slides in on the right side of the library. The library grid/list shrinks to accommodate it.

**Rationale**: Opening a reader window for every book (including browsing) is too heavyweight. A side panel keeps the user in context, allows quick metadata edits without losing their library position, and matches the pattern used by apps like Music.app and Finder's preview panel. Iced supports conditional layout width adjustments.

**Alternative considered**: Modal overlay. Rejected — hides the library context and feels heavier for quick metadata glances.

**Alternative considered**: New window (like reader). Rejected — too expensive for browsing; detail isn't an independent task.

---

### Decision 3: Collections view requires loading `Collection` list at boot

**Chosen**: `Atlas` loads all `Collection` objects at startup alongside books, stores them in `atlas.collections: Vec<Collection>`, and passes them to `Library`.

**Rationale**: The collections view must render group headings with names and colors. `Book.collections` only stores `CollectionId` (UUIDs), so the name/color data requires the `Collection` objects. `BookService` already has `list_collections` (or can use the collection service).

**Alternative considered**: Lazy-load collections only when switching to collections view. Rejected — adds async complexity and a loading state for a view toggle. Upfront load is simpler and collections are small.

---

### Decision 4: Add Book flow uses a panel, not a new window

**Chosen**: "Add Book" opens a form panel (same side panel mechanism as book detail) with two tabs: "Import File" and "Manual Entry".

**Rationale**: Consistent with the book detail panel pattern. Avoids managing another window lifecycle. The file picker (`rfd` crate or Iced's native file dialog) can be invoked as a `Task` from within the main window.

**Alternative considered**: New window for Add Book. Rejected for same reasons as book detail.

---

### Decision 5: Filtering and sorting happen client-side within Library::view()

**Chosen**: `Library` stores the full unfiltered book list. `Library::view()` applies search, status filter, and sort on the fly before rendering.

**Rationale**: The book list for a typical personal library is small (hundreds to low thousands). Client-side filtering is instant and avoids async round-trips. The `search_books` service method exists but requires an async call; for interactive search-as-you-type, synchronous in-memory filtering is better UX.

**Alternative considered**: Call `search_books` on the service for text search. Deferred — can be added later if library size warrants it.

---

### Decision 6: Progress bar rendered as a custom widget overlay or container

**Chosen**: Progress bar on grid cards rendered as a thin colored strip at the bottom of the cover container using Iced's `canvas` or a narrow `container` with background color computed from `progress_percent`.

**Rationale**: Iced doesn't have a built-in progress bar that easily composes inside a button/container tree. A thin `container` with a fixed height and width proportional to `progress_percent` is the simplest approach and matches the visual style already established.

## Risks / Trade-offs

**[Risk] Library state diverges from Atlas book list** → When books are added or updated, `Atlas` must push the updated list into `Library` (call `library.set_books(books)`). If `Library` holds its own copy, mutations must be kept in sync. Mitigation: `Library` holds an owned `Vec<(Book, Option<Handle>)>` and `Atlas` calls `library.set_books()` after any mutation that reloads the list.

**[Risk] Side panel layout reduces grid width significantly on small windows** → Mitigation: Collapse the panel or make it overlapping below a width threshold (e.g., < 900px).

**[Risk] File picker async integration with Iced** → Iced's `Task::perform` handles async well, but `rfd` (file dialog) may require care on macOS with main-thread constraints. Mitigation: Use `rfd::AsyncFileDialog` which is designed for async runtimes.

**[Risk] Collections view with no loaded collections** → If `Atlas` fails to load collections, the collections view would show books with no group headings. Mitigation: Graceful fallback — show all books ungrouped with a notice.

## Open Questions

- Should the "Currently Reading" shelf appear above the filter bar or below it? (UX preference)
- Should editing metadata in the detail panel auto-save on change or require an explicit "Save" button?
- Is `rfd` already a dependency, or does it need to be added?

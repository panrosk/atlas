## 1. Dependencies & Setup

- [x] 1.1 Add `books`, `highlights`, `feeds`, `bookmarks` as workspace dependencies in `core/agent/Cargo.toml`
- [x] 1.2 Add `BookmarkService` field to `AppContext` in `apps/cli/src/commands/mod.rs`

## 2. Books Tools

- [x] 2.1 Implement `ListBooksTool` in `core/agent/src/tools/books.rs`
- [x] 2.2 Implement `GetBookTool`
- [x] 2.3 Implement `SearchBooksTool`
- [x] 2.4 Implement `GetLibraryStatsTool`
- [x] 2.5 Implement `UpdateBookStatusTool`

## 3. Collections Tools

- [x] 3.1 Implement `ListCollectionsTool` in `core/agent/src/tools/collections.rs`
- [x] 3.2 Implement `GetCollectionTool`
- [x] 3.3 Implement `CreateCollectionTool`
- [x] 3.4 Implement `AddBookToCollectionTool`
- [x] 3.5 Implement `GetBookCollectionsTool`

## 4. Highlights Tools

- [x] 4.1 Implement `ListHighlightsTool` in `core/agent/src/tools/highlights.rs`
- [x] 4.2 Implement `SearchHighlightsTool`
- [x] 4.3 Implement `GetRandomHighlightTool`
- [x] 4.4 Implement `CreateHighlightTool`

## 5. Feeds Tools

- [x] 5.1 Implement `ListFeedsTool` in `core/agent/src/tools/feeds.rs`
- [x] 5.2 Implement `AddFeedTool`
- [x] 5.3 Implement `FetchFeedTool`
- [x] 5.4 Implement `ListArticlesTool`

## 6. Bookmarks Tools

- [x] 6.1 Implement `ListBookmarksTool` in `core/agent/src/tools/bookmarks.rs`
- [x] 6.2 Implement `AddBookmarkTool`
- [x] 6.3 Implement `GetBookmarkTool`

## 7. Wire Up

- [x] 7.1 Update `core/agent/src/tools/mod.rs` to re-export all tool constructors
- [x] 7.2 Update `apps/cli/src/commands/ai.rs` to construct and pass all 21 tools into `AtlasAgent`
- [x] 7.3 Verify `cargo build` succeeds with no errors

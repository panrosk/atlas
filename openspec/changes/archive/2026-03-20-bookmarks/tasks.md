## 1. ABF Extension

- [x] 1.1 Add WebFormatData struct to core/abf/src/manifest.rs
- [x] 1.2 Add web: Option<WebFormatData> to FormatData enum
- [x] 1.3 Add AbfManifest::new_web() constructor method
- [x] 1.4 Test ABF manifest serialization with WebFormatData

## 2. Database Schema

- [x] 2.1 Create core/bookmarks/Cargo.toml with dependencies
- [x] 2.2 Create core/bookmarks/src/lib.rs module structure
- [x] 2.3 Create bookmarks domain types (Bookmark, FetchStatus)
- [x] 2.4 Create repository migration SQL (bookmarks table)
- [x] 2.5 Implement BookmarkRepository trait
- [x] 2.6 Implement BookmarkSqlite (SQLite implementation)
- [x] 2.7 Implement init_database() function

## 3. Storage Layer

- [x] 3.1 Implement BookmarkStore for ABF file operations
- [x] 3.2 Add create_bookmark_dir() method
- [x] 3.3 Add bookmark_path() method for ABF files
- [x] 3.4 Add list_bookmarks() method for TUI
- [x] 3.5 Implement ABF creation for web content

## 4. Service Layer

- [x] 4.1 Create BookmarkService with add_bookmark() method
- [x] 4.2 Implement URL validation and duplicate check
- [x] 4.3 Implement fetch pipeline (fetch → extract → convert)
- [x] 4.4 Implement metadata extraction (og:title, og:author, og:published_time)
- [x] 4.5 Implement ABF conversion with WebFormatData
- [x] 4.6 Add list_bookmarks() service method
- [x] 4.7 Add mark_read/unread service methods
- [x] 4.8 Add delete_bookmark() service method
- [x] 4.9 Add retry failed fetch logic
- [x] 4.10 Add tag/note management methods

## 5. CLI Integration

- [x] 5.1 Create apps/cli/src/commands/bookmarks.rs
- [x] 5.2 Add `atlas bookmarks add <url>` command
- [x] 5.3 Add `atlas bookmarks list` command
- [x] 5.4 Add `atlas bookmarks fetch` command
- [x] 5.5 Add `atlas bookmarks remove <slug>` command
- [x] 5.6 Add `atlas bookmarks read <slug>` command
- [x] 5.7 Add `atlas bookmarks tag <slug> add/remove` commands
- [x] 5.8 Add `atlas bookmarks note <slug>` command
- [x] 5.9 Wire Bookmarks into apps/cli/src/app.rs
- [x] 5.10 Add BookmarkService to AppContext

## 6. Testing

- [x] 6.1 Add unit tests for BookmarkRepository
- [x] 6.2 Add unit tests for BookmarkService
- [x] 6.3 Add integration test for add → fetch → read flow
- [x] 6.4 Add test for paywalled content handling
- [x] 6.5 Add test for failed fetch retry
- [x] 6.6 Add test for tag and note functionality

## 7. Documentation

- [x] 7.1 Add bookmarks to AGENTS.md CLI section
- [x] 7.2 Update Cargo.toml workspace members
- [x] 7.3 Test all CLI commands work correctly
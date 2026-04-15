## 1. New filesystem tool module

- [x] 1.1 Create `core/agent/src/tools/filesystem.rs` with the `ok()` and `err()` helpers (matching the pattern in `books.rs`)
- [x] 1.2 Implement `LsTool` — lists directory contents, caps at 200 entries, includes `truncated` flag
- [x] 1.3 Implement `ReadFileTool` — reads text file with `offset`+`limit` params (default 500 lines), returns `total_lines` and `returned_lines` metadata
- [x] 1.4 Implement `FindFilesTool` — recursive glob search (std::fs, no walkdir needed), caps at 200 results with `truncated` flag
- [x] 1.5 Implement `StatTool` — returns exists/is_file/is_dir/size_bytes/modified for a path
- [x] 1.6 Implement `CopyFileTool` — copies source file into the atlas books directory; constructor takes `books_dir: PathBuf`; validates destination is inside books dir via `canonicalize` + `starts_with`

## 2. Wire up module exports

- [x] 2.1 Add `pub mod filesystem;` to `core/agent/src/tools/mod.rs`
- [x] 2.2 Re-export all five tools from `mod.rs`: `LsTool`, `ReadFileTool`, `FindFilesTool`, `StatTool`, `CopyFileTool`

## 3. Register tools in CLI

- [x] 3.1 In `apps/cli/src/commands/ai.rs`, import the five filesystem tools
- [x] 3.2 Construct and add all five tools to the `tools` vec, passing `ctx._config.storage.books_path` to `CopyFileTool`

## 4. Verify

- [x] 4.1 Run `cargo build -p agent` and confirm it compiles without errors
- [x] 4.2 Run `cargo build -p atlas` and confirm end-to-end compilation
- [ ] 4.3 Manually test: start `atlas ai`, ask "list files in ~/Downloads" — confirm `ls` tool fires
- [ ] 4.4 Manually test: ask agent to copy an epub into the library — confirm `copy_file` fires and `BookWatcher` picks it up

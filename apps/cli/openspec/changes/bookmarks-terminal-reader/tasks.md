## 1. TUI Reader Component

- [x] 1.1 Create `MarkdownReader` component in `core/tui-components/src/components/reader.rs`
- [x] 1.2 Implement viewport-aware text wrapping and pagination
- [x] 1.3 Add header with title and domain display
- [x] 1.4 Add footer with progress bar and position indicator
- [x] 1.5 Add help overlay component with keyboard shortcuts
- [x] 1.6 Export component from `tui-components` crate

## 2. CLI Integration

- [x] 2.1 Update `cmd_read` in `apps/cli/src/commands/bookmarks.rs` to use AbfReader
- [x] 2.2 Add terminal raw mode setup with crossterm
- [x] 2.3 Implement main event loop for keyboard input handling
- [x] 2.4 Add navigation: next page (right/n/space), prev page (left/p)
- [x] 2.5 Add jump commands: start (g/Home), end (G/End)
- [x] 2.6 Add exit commands: q, Escape (with session save)
- [x] 2.7 Add help toggle: '?' key
- [x] 2.8 Handle terminal resize events gracefully
- [x] 2.9 Add error handling for unfetched/pending bookmarks

## 3. Session Persistence

- [x] 3.1 Integrate AbfReader session save on exit
- [x] 3.2 Verify session restore on bookmark reopen

## 4. Testing & Polish

- [x] 4.1 Add unit tests for pagination logic (in reader.rs)
- [x] 4.2 Test with various terminal sizes
- [x] 4.3 Test edge cases: empty content, very long lines, special characters
- [x] 4.4 Verify progress calculation accuracy

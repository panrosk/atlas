## Why

Bookmarks are saved as ABF files (same format as books), but there's no way to actually read them in the terminal. The CLI `bookmarks read` command exists but shows only a TODO placeholder. Users need a terminal reading experience for saved web articles to complete the read-it-later workflow.

## What Changes

- **New TUI reader component** for reading bookmark content in the terminal
- **CLI integration** - `atlas bookmarks read <slug>` launches interactive reader
- **Bookmark list view** - optional TUI for browsing bookmarks before reading
- **Reading session persistence** - remember position, progress, and stats

## Capabilities

### New Capabilities
- `bookmark-reader`: Terminal-based reading experience for bookmarked web articles with navigation (next/prev page), progress tracking, and session persistence

### Modified Capabilities
- None (existing bookmark commands remain unchanged, read command gets implementation)

## Impact

- **CLI**: `apps/cli/src/commands/bookmarks.rs` - implement `cmd_read` with TUI reader
- **TUI Components**: `core/tui-components/` - new reader component for markdown content
- **ABF**: Already supports web format, may need minor adjustments for single-chapter content
- **Dependencies**: ratatui for TUI, crossterm for terminal handling (already in use)

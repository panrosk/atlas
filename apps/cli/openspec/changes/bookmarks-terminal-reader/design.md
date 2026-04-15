## Context

Atlas uses ABF (Atlas Book Format) as a unified container for both books and web articles. Bookmarks are fetched, converted to markdown, and stored as ABF files. The existing `AbfReader` in `core/abf/src/reader.rs` already supports reading content with navigation (next/prev page, chapters, progress tracking, session persistence).

The TUI components in `core/tui-components/` provide reusable ratatui-based widgets. The CLI's `bookmarks read` command currently exists but is a stub that prints a TODO message.

## Goals / Non-Goals

**Goals:**
- Implement terminal reading experience for bookmarked web articles
- Reuse existing `AbfReader` for content navigation
- Add reading session persistence (position, progress)
- Integrate with existing CLI `bookmarks read` command

**Non-Goals:**
- Full bookmark management TUI (list, search, filter) - basic list is sufficient
- Image rendering in terminal
- Annotation/highlighting support
- Desktop GUI changes

## Decisions

### D1: Reuse AbfReader directly
**Decision**: Use `AbfReader` from `core/abf` for bookmark reading instead of creating a separate reader.

**Rationale**: Bookmarks are already stored as ABF files with web format data. AbfReader provides:
- Page-based navigation with viewport awareness
- Progress tracking
- Session persistence
- Chapter support (single chapter for web articles)

**Alternatives considered**:
- Create separate BookmarkReader: Would duplicate logic, bookmarks are already ABF
- Use markdown directly: Would lose session persistence and progress tracking

### D2: Single-chapter content model
**Decision**: Web articles are stored as single-chapter ABF files with content at `content/article.md`.

**Rationale**: Simplifies navigation - users only need next/prev page, not chapter navigation. The TOC in web format data has a single entry.

### D3: TUI reader component in tui-components crate
**Decision**: Create `MarkdownReader` component in `core/tui-components` that works with any text content.

**Rationale**: 
- Reusable for books and other markdown content in the future
- Follows existing component patterns (BookCard, BookGrid)
- Separates rendering logic from CLI command

### D4: Terminal raw mode with crossterm
**Decision**: Use crossterm for terminal handling (already a dependency).

**Rationale**: Already used by tui-components, cross-platform, well-maintained.

## Risks / Trade-offs

- **Risk: Terminal size variations** → Set minimum viewport size, graceful degradation for small terminals
- **Risk: Long articles may have many pages** → Add jump-to-percentage command (e.g., `50%` jumps to middle)
- **Risk: Session corruption** → Session file is small JSON, easy to recreate if corrupted

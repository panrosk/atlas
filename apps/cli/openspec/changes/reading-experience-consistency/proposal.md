## Why

Feed articles and bookmarks are structurally identical (single-chapter markdown content stored as ABF), but their reading experiences are completely different — feeds use a raw line-scroll renderer with no progress bar, no help, and a UUID in the header, while bookmarks use the polished `MarkdownReader` component. The list chrome across feed screens is also inconsistent in header content and metadata display.

## What Changes

- **Replace** feeds article content renderer: swap the custom line-scroll implementation in `FeedReaderState` for the shared `MarkdownReader` component (same pagination, progress bar, help overlay, and keybindings already used by bookmarks)
- **Fix** feeds article list header: show feed's actual title (`FeedMetadata.title`) instead of the slug
- **Fix** feeds article content header: show article title (`ArticleSummary.title`) instead of article UUID/id
- **Enhance** feeds article list items: surface `published_at` as secondary metadata alongside read/unread indicator
- **Align** footer hint bar styling across feed picker, article list, and article content screens

## Capabilities

### New Capabilities
- `feeds-article-reader`: Consistent paginated reading experience for feed articles using the shared `MarkdownReader` component, with progress tracking, help overlay, and uniform keybindings

### Modified Capabilities
- (none — feeds had no prior spec)

## Impact

- `apps/cli/src/commands/feeds.rs`: primary file — replace `draw_article_content`, `handle_key_content`, and associated state fields (`content_lines`, `scroll_offset`, `reader`) with `MarkdownReader` integration; fix header text in `draw_article_list` and `draw_article_content`
- `core/tui-components`: no changes needed — `MarkdownReader` and `ReaderData` are already exported and ready to use
- No new dependencies — `tui-components` already in scope for feeds CLI

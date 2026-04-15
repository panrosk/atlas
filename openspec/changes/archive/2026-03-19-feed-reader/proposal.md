## Why

Atlas can read books but has no way to subscribe to and read RSS/Atom feeds. Users need a first-class feed reading workflow that fits the existing CLI + TUI experience — subscribe, fetch, and read articles the same way they read books.

## What Changes

- New `atlas feeds` CLI subcommand with `add`, `list`, `fetch`, `read`, `remove` operations
- Feed storage layout: `~/.atlas/feeds/<feed-slug>/` with `metadata.json` + `articles/<article-slug>.abf`
- Each article saved as an individual `.abf` file (one chapter, no pagination)
- `metadata.json` owns feed config (url, title, tags, fetch history) and read state (set of read article IDs)
- New `FeedStore` in `core/feeds` handling folder layout, metadata I/O, and article deduplication by ID
- New single-article converter (`convert_item_to_abf_content`) alongside existing multi-article converter
- Feed reader TUI: article list screen (browse, open, mark read/unread) + article content screen (full scroll)
- `AppContext` exposes `feeds_path` from config
- Feed name conflict resolution: slug suffix `-2`, `-3`

## Capabilities

### New Capabilities

- `feed-subscription`: Subscribe to RSS/Atom feeds, store metadata, manage the feeds folder layout
- `feed-fetching`: Fetch and sync feed articles, deduplicate by article ID, write per-article ABF files
- `feed-reader-tui`: TUI for browsing article lists and reading individual articles with full-scroll content view

### Modified Capabilities

## Impact

- `core/feeds/src/` — new `store.rs`, new single-article converter path in `converter.rs`, updated `lib.rs` public API
- `apps/cli/src/commands/` — new `feeds.rs` command module, wired into `mod.rs` and `main.rs`
- `apps/cli/src/commands/mod.rs` — `AppContext` gains `feeds_path: PathBuf`
- `core/shared/src/config/domain.rs` — `feeds_path` already present, no change needed
- No breaking changes to existing book or highlight workflows

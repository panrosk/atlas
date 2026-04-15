## Why

The Atlas agent (`core/agent`) has no tools — it can't access books, highlights, feeds, or any other Atlas data. Without tools the agent is just a chat wrapper; with them it becomes a genuine reading assistant that can query, organise, and annotate the user's library on demand.

## What Changes

- Add `core/agent/src/tools/books.rs` — 5 fine-grained book tools
- Add `core/agent/src/tools/collections.rs` — 5 collection tools
- Add `core/agent/src/tools/highlights.rs` — 4 highlight tools
- Add `core/agent/src/tools/feeds.rs` — 4 feed tools
- Add `core/agent/src/tools/bookmarks.rs` — 3 bookmark tools
- Update `core/agent/src/tools/mod.rs` to re-export all tool constructors
- Update `core/agent/Cargo.toml` to depend on `books`, `highlights`, `feeds`, `bookmarks`, `shared`
- Update `apps/cli/src/commands/ai.rs` to wire all tools into `AtlasAgent`

## Capabilities

### New Capabilities

- `atlas-services-tools`: Fine-grained `AgentTool` implementations for all 5 Atlas services (books, collections, highlights, feeds, bookmarks). Each tool is a single struct wrapping one service operation, injected with an `Arc` service handle.

### Modified Capabilities

## Impact

- `core/agent` gains 5 new source files and workspace dependencies on `books`, `highlights`, `feeds`, `bookmarks`
- `apps/cli` `ai` command wires 21 tool instances into `AtlasAgent` from `AppContext`
- No public API changes; no breaking changes to existing agent interface
- `BookmarkService` must be added to `AppContext` (currently initialised but not stored there)

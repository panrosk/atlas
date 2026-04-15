## Why

The Atlas agent currently only knows about library domain concepts (books, highlights, collections). It has no ability to inspect the filesystem, which prevents natural workflows like discovering epub/pdf files in local folders before importing them into the library.

## What Changes

- Add a new `filesystem` tool module to `core/agent/src/tools/`
- Implement 5 read-only or non-destructive tools: `ls`, `read`, `find`, `stat`, `copy`
- Expose these tools in `core/agent/src/tools/mod.rs` alongside existing domain tools
- The `copy` tool is scoped to copying files into the atlas-watched books directory, enabling the existing `BookWatcher` to auto-import them

## Capabilities

### New Capabilities

- `agent-filesystem-tools`: Read-only and non-destructive filesystem tools for the Atlas agent — ls, read, find, stat, copy

### Modified Capabilities

- `atlas-services-tools`: New filesystem tools are added to the agent tool registry alongside existing domain tools

## Impact

- New file: `core/agent/src/tools/filesystem.rs`
- Modified: `core/agent/src/tools/mod.rs` (expose new tools)
- No new dependencies — uses `std::fs` only
- `copy` destination is restricted to the atlas books directory (from config) to prevent arbitrary filesystem writes
- No breaking changes to existing tools

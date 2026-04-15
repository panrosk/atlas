## Context

The Atlas agent (`core/agent`) exposes domain-specific tools (books, collections, highlights, etc.) via `yoagent::types::AgentTool`. The agent has no awareness of the filesystem — it cannot discover local files, read text files, or inspect paths. This blocks natural workflows like "import all epubs from ~/Downloads".

The existing `BookWatcher` (`core/books/src/services/watcher.rs`) already auto-imports files dropped into the configured books directory. The filesystem tools should integrate with this: `copy` deposits files into the watched directory, the watcher handles the rest.

## Goals / Non-Goals

**Goals:**
- Add `ls`, `read`, `find`, `stat`, `copy` as `AgentTool` implementations in `core/agent/src/tools/filesystem.rs`
- All tools are either read-only or non-destructive (copy never deletes source)
- `copy` is restricted to copying files **into** the atlas books directory only
- No new crate dependencies — use `std::fs` and `std::path` only
- Follow the exact same tool pattern as existing tools in `books.rs`, `bookmarks.rs`, etc.

**Non-Goals:**
- No `write` (create/overwrite arbitrary files)
- No `edit` (modify file contents)
- No `delete`, `move`, or `rename`
- No shell execution (`bash`)
- No image/binary file reading (text only for `read`)
- No watching or async filesystem events (already handled by `BookWatcher`)

## Decisions

### Decision: 5 specific tools over a generic `bash` tool
**Rationale**: A raw `bash` tool has unbounded blast radius. Named tools with defined parameters are self-documenting for the LLM and safe by construction. The model cannot accidentally delete files or run network commands.

**Alternative considered**: Allowlisted `bash` (only permit `ls`, `find`, `cat`). Rejected — harder to validate, still exposes shell injection surface, and the LLM gets less structured output.

### Decision: `copy` restricted to atlas books directory
**Rationale**: The only write operation should feed the existing `BookWatcher` pipeline. Restricting destination to `~/.atlas/books/` (or configured path) means `copy` has exactly one purpose: staging files for import. The agent cannot copy files to arbitrary locations.

**Alternative considered**: Allow copy to any destination. Rejected — too broad, no clear use case for Atlas.

### Decision: `read` is text-only with line limit
**Rationale**: Binary/image files would produce garbage output and waste context. A default line limit (500 lines) with optional `offset`+`limit` params prevents huge files from filling the context window.

### Decision: No new crate dependencies
**Rationale**: `std::fs`, `std::path`, and `glob`-style matching via `walkdir` (already in workspace, used by `BookDiscovery`) are sufficient. Keeping the dependency footprint flat.

### Decision: Tools receive books directory path via constructor
**Rationale**: `copy` needs to know the atlas books directory. Rather than reading config at call time, the path is injected at construction (same pattern as service injection in other tools). The CLI `ai.rs` passes `ctx.config.books_dir` when constructing `CopyFileTool`.

## Risks / Trade-offs

- **Large directory listings** → `ls` and `find` cap results at 200 entries (same as `LIST_LIMIT` pattern). Risk: user has 500 epubs, agent only sees 200. Mitigation: return a `truncated: true` flag so the agent knows to narrow the search.
- **Symlinks** → `stat` and `find` follow symlinks by default. Could expose unexpected paths. Mitigation: document behavior, treat as acceptable for a personal tool.
- **Path traversal in `copy`** → source path is user-provided. Mitigation: `copy` validates destination is strictly inside the books directory using `Path::starts_with` after canonicalization.
- **`read` on large files** → default 500-line limit. User can paginate with `offset`+`limit`. Risk of partial reads misleading the model — mitigated by returning `{ total_lines, returned_lines }` metadata.

## Context

`core/agent` contains `AtlasAgent`, a thin wrapper around `yoagent::Agent` that accepts
`Vec<Box<dyn AgentTool>>` at construction. The tools directory is empty — only commented
stubs exist. All Atlas services (`BookService`, `CollectionService`, `HighlightService`,
`FeedService`, `BookmarkService`) are already implemented and used by the CLI via `AppContext`.
The agent crate currently has no dependencies on any domain crate.

## Goals / Non-Goals

**Goals:**
- Implement all 21 tools as fine-grained structs in `core/agent/src/tools/`
- Each tool receives its service via `Arc<XxxService>` at construction — no global state
- Tools return JSON strings; errors serialize to `{ "error": "..." }` so the LLM can reason about failures
- Wire tools into the CLI `ai` command from the existing `AppContext`

**Non-Goals:**
- No new service methods — tools call only methods that already exist
- No agent conversation persistence (that is the reading tool spec)
- No tool for adding/importing books from filesystem (agent shouldn't own file I/O)

## Decisions

### D1: One struct per operation (fine-grained), not one struct per service

Fine-grained tools give the LLM clearer intent signals in its tool-use decision.
`list_books` vs `get_book` is unambiguous; a generic `books` tool with an `action` param
forces the LLM to reason about an extra layer of dispatch.

Alternative considered: one tool per service with an `action` enum param. Rejected
because it produces larger input schemas and weaker tool descriptions.

### D2: Service injected via `Arc` at construction, not accessed through a shared context

Each tool owns an `Arc<XxxService>`. The caller (CLI `ai` command) clones `Arc` handles
from `AppContext` and passes them into tool constructors.

Alternative considered: passing a single `Arc<AppContext>` into every tool. Rejected
because it creates unnecessary coupling — a `ListFeedsTool` has no reason to know about
`BookService`.

### D3: `agent` crate depends directly on domain crates, not on CLI

`core/agent/Cargo.toml` adds workspace deps on `books`, `highlights`, `feeds`, `bookmarks`.
The CLI still owns `AppContext` and constructs services; it just passes `Arc` handles down.

Alternative considered: keeping `agent` dependency-free and passing trait objects. Rejected
as premature abstraction — there is one concrete implementation per service.

### D4: `BookmarkService` added to `AppContext`

Currently `BookmarkService` is initialised inline in the `bookmarks` CLI command but not
stored on `AppContext`. Adding it to `AppContext` is the minimal change needed so the `ai`
command can construct `AddBookmarkTool` etc. without duplicating setup logic.

## Risks / Trade-offs

- [Compile time] Adding 4 domain crates to `agent` increases incremental compile scope.
  → Mitigation: workspace caching keeps this negligible in practice.

- [Schema drift] Tool input schemas are hardcoded strings in each `AgentTool` impl. If a
  service method signature changes, tools won't fail to compile — only at runtime.
  → Mitigation: integration test in `apps/cli` that constructs all tools and calls each once.

- [BookmarkService on AppContext] Small AppContext change could touch unrelated commands.
  → Mitigation: additive only — existing commands ignore the new field.

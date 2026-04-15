## Context

`atlas ai` uses `AtlasAgent` (yoagent) with a set of library tools registered at startup. The chat loop in `apps/cli/src/commands/ai.rs` is a ratatui terminal UI that streams agent responses. The ABF format already has first-class support for conversations (`conversations/<uuid>.jsonl`), reading sessions (`reading-sessions/default.json`), annotations, and chapter content — everything needed for a reading companion is already in the container.

Currently `AbfHandle` is not `Clone` and opens a new ZIP reader per operation. `AbfReader` is stateful (current chapter, page offset, viewport). The agent tool registry is built once at startup and tools share services via `Arc`.

## Goals / Non-Goals

**Goals:**
- Slash commands (`/next-chapter` etc.) intercepted in the CLI before reaching the agent — zero LLM latency for navigation
- Reader block: a distinct chat message variant rendered as styled content, not a chat bubble
- Conversation persisted incrementally into ABF (append per turn, no sync-on-exit needed)
- Per-session conversation: new JSONL on every `open_reading_session` call
- History picker: browse past conversations for the open book
- Global fallback store when no book is open (`~/.atlas/conversations/global/<date>.jsonl`)
- Agent tools for content access (fetch chapter, TOC, annotations, write highlight/note)

**Non-Goals:**
- Intent detection — agent never guesses if you want to navigate vs. talk
- Auto-injecting current page into context on every turn
- Replacing `atlas read` — the standalone reader stays as-is
- Multi-book sessions (only one book open at a time)
- Syncing annotations back to the library database (ABF is the source of truth for reading annotations)

## Decisions

### 1. Slash commands intercepted in ai.rs, not routed to agent

**Decision:** The CLI checks if input starts with `/` before calling `agent.prompt()`. Navigation commands are handled locally, update `ReadingSessionState`, append a `Reader` turn to the conversation JSONL, and render a `ChatMessage::Reader` block.

**Why:** Zero latency, no token spend on navigation. The agent doesn't need to reason about "go to next chapter" — it's a deterministic operation. Keeps the agent focused on conversation.

**Alternative considered:** Agent detects navigation intent and calls tools. Rejected: adds LLM round-trip, introduces ambiguity, wastes tokens.

### 2. ReadingSessionState shared via Arc<Mutex<>>

**Decision:** A `ReadingSessionState` struct holds the open `AbfReader`, current JSONL temp path, ABF path, and book metadata. It's wrapped in `Arc<Mutex<ReadingSessionState>>` and passed to both the CLI handler (for slash commands) and the agent tools.

```rust
struct ReadingSessionState {
    abf_path: PathBuf,
    reader: AbfReader,           // stateful cursor
    conversation_path: PathBuf,  // temp JSONL being appended to
    book_info: BookInfo,         // title, author, chapter count
}
```

**Why:** `AbfReader` is not `Clone` or `Send` on its own — wrapping in `Arc<Mutex<>>` lets the CLI loop and async tool handlers both access it safely.

### 3. Conversation appended per-turn directly to ABF

**Decision:** Each turn (user message, assistant message, Reader block, context push) is appended immediately to the JSONL file inside the ABF ZIP using `rewrite_zip_entry`. No temp file extract/sync cycle.

**Why:** Simpler than extract→append→sync. The existing `rewrite_zip_entry` helper already does atomic ZIP replacement. Crash-safety: if the process dies mid-session, all prior turns are already persisted.

**Alternative considered:** Extract to temp file, sync on exit. Rejected: loses data on crash, adds complexity.

### 4. New conversation JSONL per open_reading_session call

**Decision:** `open_reading_session` creates `conversations/<RFC3339-timestamp>.jsonl` with a header entry. Position at open, book metadata, and chapter count are stamped in the header. Each subsequent turn appends.

**Why:** Matches mental model — each time you sit down to read is a distinct session with its own context. History is browsable because every session has a timestamp + position.

### 5. Reader block as a new ChatMessage variant

**Decision:** Add `ChatMessage::Reader { chapter_title, chapter_index, total_chapters, progress, content }` to `tui-components`. Rendered as a full-width styled block distinct from assistant messages.

**Why:** Navigation output is not a chat response — it's content being displayed. Giving it its own variant lets the renderer style it differently (border, chapter header, progress line) and lets history browsing distinguish "I read this" from "I discussed this".

### 6. Content NOT in LLM context after navigation

**Decision:** When `/next-chapter` runs, the chapter content is rendered in the Reader block but is NOT inserted into the conversation history sent to the LLM. The agent only gets content when it calls `get_current_chapter()` tool explicitly.

**Why:** A full chapter can be 5–20k tokens. Auto-injecting on every navigation would burn context fast. The agent asks for content when the user asks a content question — this is the right moment.

### 7. Global conversation store for non-reading turns

**Decision:** When no book is open, turns append to `~/.atlas/conversations/global/<YYYY-MM-DD>.jsonl`. One file per day. When a book is opened, routing switches to the ABF. When closed, routing returns to global.

**Why:** Keeps library management conversations (collections, search, stats) out of individual book files. Simple daily rotation avoids unbounded single-file growth.

## Risks / Trade-offs

- **AbfReader is sync, agent tools are async** → Mutex blocking on every tool call. Mitigation: chapter reads are fast (local ZIP), blocking time is negligible.
- **ZIP rewrite on every turn append** → O(n) where n = ZIP size. For large books with many images this could be slow. Mitigation: measure; if too slow, fall back to temp file with sync on close.
- **One book open at a time** → user can't compare two books in one session. Accepted trade-off for now; multi-book support is a future concern.
- **Reader block content not in LLM history** → agent has no memory of what was displayed unless it fetches it. This is intentional but could confuse users who expect the agent to "remember" what was shown. Mitigation: system prompt notes this behavior.

## Open Questions

- Should history picker show conversation previews (first user message) or just timestamp + position?
- Should `/chapter` with no argument show current chapter info, or open TOC picker?
- Max conversation list in history picker — cap at 20? All?

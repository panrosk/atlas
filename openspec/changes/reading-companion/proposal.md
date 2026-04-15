## Why

`atlas ai` is a general library assistant but has no way to actually read a book — you can manage your library but not engage with content. The reading experience lives in a separate `atlas read` command with no AI integration, making it impossible to discuss, annotate, or navigate books through conversation.

## What Changes

- `atlas ai` gains reading tools: open/close a book, navigate chapters, fetch content, manage annotations
- Slash commands (`/next-chapter`, `/prev-chapter`, `/goto-chapter <n>`, `/chapter`) trigger navigation without going to the agent — rendered as a `Reader` block in the chat UI
- Everything else typed is conversation — agent decides whether to fetch content via tool
- Opening a book creates a new `conversations/<timestamp>.jsonl` inside the ABF; all turns during that session append to it incrementally
- Closing a book routes conversation back to a global store (`~/.atlas/conversations/global/`)
- Past conversations per book are navigable via a history picker in the chat UI
- Reading position is persisted in the ABF on every navigation command

## Capabilities

### New Capabilities

- `reading-session`: Open/close a book within the chat, persist reading position and conversation into ABF on every turn
- `book-navigation`: Slash-command-driven chapter navigation rendered as Reader blocks in chat UI, bypassing the agent
- `abf-conversation-store`: Per-book conversation history stored as JSONL files inside the ABF, with a navigable history picker
- `reading-companion-tools`: Agent tools for fetching chapter content, TOC, annotations, and writing highlights/notes from within the chat

### Modified Capabilities

- `atlas-services-tools`: Reading session state and ABF tools added to the agent tool registry

## Impact

- `core/agent` — new `tools/reader.rs` with reading session and content tools
- `core/tui-components` — new `ChatMessage::Reader` variant and Reader block render logic; history picker component
- `apps/cli/src/commands/ai.rs` — slash command interception, reading session state (`Arc<Mutex<ReadingSessionState>>`), conversation routing (ABF vs global)
- `core/abf/conversations.rs` — already handles JSONL extract/sync; needs `list_conversations` surfaced for history picker
- New dependency: `abf` crate added to `agent` crate

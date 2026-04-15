## 1. ABF Conversation Store

- [x] 1.1 Add `list_conversations()` to `AbfHandle` returning `Vec<ConversationMeta>` (timestamp, position_at_open, first user message preview)
- [x] 1.2 Add `create_conversation(header: ConversationHeader)` to `AbfHandle` — creates new JSONL with header entry
- [x] 1.3 Add `append_conversation_turn(id, turn: ConversationTurn)` to `AbfHandle` — appends single entry to existing JSONL
- [x] 1.4 Add `read_conversation(id)` to `AbfHandle` — returns all turns for history viewer
- [x] 1.5 Define `ConversationTurn` enum: `UserMessage`, `AssistantMessage`, `ReaderBlock`, `ContextPush`

## 2. Reading Session State

- [x] 2.1 Define `ReadingSessionState` struct in `core/agent` with `abf_path`, `reader: AbfReader`, `active_conversation_id`, `book_info`
- [x] 2.2 Wrap in `Arc<Mutex<ReadingSessionState>>` and add to agent tool context
- [x] 2.3 Implement `open_reading_session(path)` tool — opens ABF, restores position, creates conversation JSONL, returns book info
- [x] 2.4 Implement `close_reading_session()` tool — saves position to `reading-sessions/default.json`, clears state
- [x] 2.5 Implement global fallback store: append to `~/.atlas/conversations/global/<YYYY-MM-DD>.jsonl` when no session active

## 3. Reading Companion Tools (core/agent)

- [x] 3.1 Implement `get_current_chapter()` tool — returns markdown + title + index from active `AbfReader`
- [x] 3.2 Implement `get_chapter(index)` tool — fetches chapter by index from active `AbfHandle`
- [x] 3.3 Implement `get_toc()` tool — returns ordered chapter list from manifest, marks current chapter
- [x] 3.4 Implement `get_annotations()` tool — returns all highlights + notes from ABF with chapter context
- [x] 3.5 Implement `add_highlight(text)` tool — appends to `annotations/highlights.json` anchored to current chapter
- [x] 3.6 Implement `add_note(text, body)` tool — appends to `annotations/notes.json` anchored to current chapter
- [x] 3.7 Register all new tools in `AtlasAgent` tool registry

## 4. ChatMessage::Reader Variant (core/tui-components)

- [x] 4.1 Add `ChatMessage::Reader { chapter_title, chapter_index, total_chapters, progress, content }` variant
- [x] 4.2 Implement Reader block renderer: bordered block with chapter header, content area, progress footer
- [x] 4.3 Ensure Reader block is visually distinct from assistant and user message bubbles

## 5. Slash Command Handling (apps/cli/ai.rs)

- [x] 5.1 Add input pre-processing in the chat loop: check if input starts with `/` before calling agent
- [x] 5.2 Implement `/next-chapter` handler — advances reader, saves position, appends Reader turn, renders `ChatMessage::Reader`
- [x] 5.3 Implement `/prev-chapter` handler — same pattern going back
- [x] 5.4 Implement `/goto-chapter <n>` handler — validates index, jumps, renders Reader block
- [x] 5.5 Implement `/chapter` handler — renders current chapter info without full content
- [x] 5.6 Implement `/history` handler — calls `list_conversations()`, renders picker, on select calls `read_conversation()` and renders read-only view
- [x] 5.7 Add error messages for navigation commands when no book is open

## 6. Reading Context in System Prompt

- [x] 6.1 Add `build_reading_system_prompt(book_info, position)` function that returns context block string
- [x] 6.2 Inject reading context block into agent system prompt when session is active
- [x] 6.3 Update context block on every successful navigation command
- [x] 6.4 Remove context block when `close_reading_session` is called

## 7. Wire Up and Integration

- [x] 7.1 Add `abf` crate dependency to `core/agent/Cargo.toml`
- [x] 7.2 Pass `Arc<Mutex<Option<ReadingSessionState>>>` through CLI app state to both slash command handler and tool registry
- [x] 7.3 Ensure conversation routing: active session → ABF JSONL; no session → global store
- [ ] 7.4 Test: open book → navigate 3 chapters → ask question → close → verify ABF contains conversation with 3 reader entries + 1 user message + 1 assistant message

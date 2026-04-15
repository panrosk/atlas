## 1. Core Agent Crate Scaffold

- [x] 1.1 Create `core/agent/` directory with `Cargo.toml` (deps: yoagent, tokio, serde, serde_json, anyhow) and add to workspace `Cargo.toml`
- [x] 1.2 Create `src/lib.rs` with module declarations (config, atlas_agent, tools)
- [x] 1.3 Create `src/config.rs` with `AgentConfig` struct (provider, model, api_key) — derive Clone, Debug
- [x] 1.4 Create `src/atlas_agent.rs` with `AtlasAgent` struct wrapping yoagent `Agent`, `new(config)` constructor, `prompt()` method
- [x] 1.5 Create `src/tools/mod.rs` with commented placeholder submodule declarations (book_search, annotations, bookmarks, collections, feeds)
- [x] 1.6 Verify `cargo check -p agent` compiles

## 2. Chat State Types

- [x] 2.1 Create `core/tui-components/src/components/chat.rs` with `ChatMessage` enum (User, Assistant, ToolExecution variants)
- [x] 2.2 Define `ToolStatus` enum (Running, Done, Error) and `ChatState` struct (messages, input_buffer, scroll_offset, is_streaming, model_name)
- [x] 2.3 Implement `ChatState` methods: `add_message()`, `append_to_streaming()`, `finish_streaming()`, `clear_input()`
- [x] 2.4 Add scroll logic: `scroll_up()`, `scroll_down()`, `scroll_to_bottom()`, `is_at_bottom()`

## 3. Chat View Rendering

- [x] 3.1 Implement `ChatView::render()` — three-section layout (header, messages, input) using ratatui Layout
- [x] 3.2 Render header bar with "Atlas AI", model name, and streaming status indicator
- [x] 3.3 Render user messages with "You:" label and plain text
- [x] 3.4 Render assistant messages with "AI:" label and markdown formatting (reuse existing markdown styling)
- [x] 3.5 Render streaming cursor (block char) when `is_streaming=true` on latest assistant message
- [x] 3.6 Render tool execution blocks — bordered box with tool name, input summary, status icon, output summary
- [x] 3.7 Render single-line input bar with prompt character and current input_buffer text
- [x] 3.8 Implement scroll-aware message area rendering (only draw visible messages based on scroll_offset)

## 4. Chat View Testing

- [x] 4.1 Create mock `ChatState` factory functions with sample conversations (user, assistant with markdown, tool executions)
- [x] 4.2 Write render test: construct ChatState with mock data, render to ratatui TestBackend, assert no panic
- [x] 4.3 Write test: verify scroll_to_bottom after adding message when at bottom
- [x] 4.4 Write test: verify scroll pauses auto-scroll when manually scrolled up
- [x] 4.5 Write test: verify empty input submit is ignored

## 5. CLI Command Wiring

- [x] 5.1 Create `apps/cli/src/commands/ai.rs` with `Ai` struct implementing `AppCommand`
- [x] 5.2 Wire `atlas ai` subcommand in `app.rs` (add to command list and match)
- [x] 5.3 Implement full-screen ratatui setup (alternate screen, raw mode) matching existing `read` command pattern
- [x] 5.4 Implement event loop with `tokio::select!` — crossterm key events + agent event receiver
- [x] 5.5 Handle key events: typing into input buffer, Enter to send, Up/Down/PageUp/PageDown for scroll, Esc/q to quit
- [x] 5.6 Handle agent events: map `AgentEvent::MessageUpdate`, `ToolExecution`, `AgentEnd` to ChatState mutations
- [x] 5.7 Add `core/agent` dependency to `apps/cli/Cargo.toml`

## 6. Integration Smoke Test

- [x] 6.1 Run `atlas ai` — verify chat UI launches, renders header/input, and exits cleanly on Esc
- [x] 6.2 Verify typing text appears in input bar and Enter clears it (agent may not respond without API key — that's expected)

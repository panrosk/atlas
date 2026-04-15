## Context

Atlas is a CLI reading/knowledge management tool built with Rust, ratatui for TUI, and a domain-driven `core/` crate structure. The user wants to add an AI assistant (`atlas ai`) powered by yoagent (a minimal Rust agent loop crate). This first phase focuses on a testable chat UI component and agent crate scaffolding — no tool implementations yet.

Existing patterns:
- TUI components live in `core/tui-components` as stateful ratatui widgets
- The `read` command in `apps/cli` demonstrates the full-screen ratatui event loop pattern (crossterm + terminal draw)
- Services are `Arc`-wrapped and passed through `AppContext`

## Goals / Non-Goals

**Goals:**
- Testable `ChatView` ratatui component that can render with mock data (no agent needed)
- Markdown rendering in assistant messages (reuse existing markdown parsing)
- Visible tool execution blocks inline in the chat
- Single-line input with basic editing
- `core/agent` crate with module structure, config types, `AtlasAgent` wrapper stub
- `atlas ai` command that launches the chat TUI

**Non-Goals:**
- Implementing actual Atlas tools (user builds those separately)
- Provider selection UI or API key management flows
- Conversation persistence / save/restore
- Multi-line input or rich text editing
- Sub-agent support

## Decisions

### 1. ChatView as a stateless render component

The `ChatView` takes a `&ChatState` reference and renders it. All mutation happens outside the component through the event loop. This matches the ratatui pattern and makes the component testable — construct a `ChatState` with mock messages, render to a test buffer, assert layout.

**Alternative**: Stateful component that owns the message list. Rejected because it couples rendering to business logic and makes testing harder.

### 2. Dual event loop with `tokio::select!`

The `atlas ai` command runs a loop that selects on both crossterm events (keyboard) and the yoagent `mpsc::Receiver<AgentEvent>` channel. This is the standard pattern for async TUI apps with external event sources.

**Alternative**: Separate thread for agent events with a shared mutex. More complex, no benefit.

### 3. ChatMessage enum for message types

```
ChatMessage::User { text }
ChatMessage::Assistant { text, is_streaming }
ChatMessage::ToolExecution { name, input_summary, output_summary, status }
```

Tool executions are first-class messages rendered inline, not metadata on assistant messages. This simplifies rendering and scrolling.

### 4. `core/agent` wraps yoagent, doesn't re-export it

`AtlasAgent` exposes its own `prompt()` → `Receiver<AgentEvent>` interface. Consumers don't depend on yoagent directly. If yoagent's API changes, only `core/agent` needs updating.

**Alternative**: Re-export yoagent types. Rejected to keep the blast radius of yoagent API churn contained.

### 5. Simple full-text markdown re-render on each delta

When streaming, accumulate the assistant's text and re-parse the full markdown on each render frame. Markdown parsing is fast enough for terminal frame rates. No incremental parsing needed.

## Risks / Trade-offs

- **yoagent 0.7.x API instability** → Pin exact version, keep wrapper thin so updates are localized to `core/agent`
- **Streaming markdown can flicker with partial syntax** → Accept minor visual artifacts during streaming; text settles when complete
- **Chat UI is new pattern in this codebase** → Follow existing `MarkdownReader` component structure closely to stay consistent

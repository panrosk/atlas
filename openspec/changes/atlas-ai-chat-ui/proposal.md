## Why

Atlas needs an AI assistant feature (`atlas ai`) that lets users interact with their library through natural language. This change lays the groundwork: a testable ratatui chat UI component and the scaffolding for a `core/agent` crate that will wrap yoagent with Atlas-specific tools.

## What Changes

- New `ChatView` component in `core/tui-components` — full ratatui chat interface with markdown-rendered messages, tool execution indicators, single-line input, and scrollable message history. Built testable-first with mock data before any agent wiring.
- New `core/agent` crate scaffold — module structure, `Cargo.toml`, config types, and the `AtlasAgent` wrapper type. Tools are stubbed but not implemented (user will build those separately).
- New `atlas ai` command in `apps/cli` — wires `ChatView` + `AtlasAgent` together with a dual event loop (crossterm input + agent event stream).

## Capabilities

### New Capabilities
- `chat-ui`: Ratatui chat view component with message rendering, markdown support, tool execution display, input handling, and auto-scroll
- `agent-core`: Core agent crate scaffolding — AtlasAgent wrapper, provider config, tool trait re-exports, and system prompt

### Modified Capabilities

## Impact

- **New crate**: `core/agent` added to workspace `Cargo.toml`
- **New dependency**: `yoagent` added to `core/agent/Cargo.toml`
- **Modified crates**: `core/tui-components` (new chat component), `apps/cli` (new `ai` command + `core/agent` dep)
- **No breaking changes** to existing commands or APIs

# yoagent — Minimal Agent Harness for Rust

**Status:** Research
**Question:** Can yoagent serve as the agent loop for an Atlas chat/assistant feature?

## What It Is

A Rust crate (`yoagent 0.7.4`, MIT) that implements the canonical agent loop:

```
Prompt → LLM Stream → Tool Execution → Loop if tool calls → Done
```

No planning layers, no reflection, no RAG — just the loop. Everything is observable via a typed event stream.

- **Repo:** https://github.com/yologdev/yoagent
- **Crates.io:** https://crates.io/crates/yoagent
- **Docs:** https://docs.rs/yoagent

## Architecture

```
yoagent/src/
├── types.rs              # AgentMessage, AgentEvent, StreamDelta, AgentTool trait
├── agent_loop.rs         # Core loop: agent_loop(), agent_loop_continue()
├── agent.rs              # Stateful Agent wrapper (steering, follow-up queues, abort)
├── context.rs            # Token tracking, smart truncation, execution limits
├── sub_agent.rs          # SubAgentTool — delegate to child agent loops
├── tools/
│   ├── bash.rs           # Shell commands (timeout, denial patterns)
│   ├── file.rs           # Read/write with auto-mkdir
│   ├── edit.rs           # Search/replace with fuzzy match hints
│   ├── list.rs           # Directory listing via find
│   └── search.rs         # Pattern search (ripgrep/grep)
└── provider/
    ├── traits.rs         # StreamProvider trait
    ├── model.rs          # ModelConfig, ApiProtocol
    ├── registry.rs       # ProviderRegistry for dispatch
    ├── anthropic.rs      # Claude API
    ├── openai_compat.rs  # 15+ OpenAI-compatible providers
    ├── azure_openai.rs   # Azure variant
    ├── google.rs         # Gemini
    ├── google_vertex.rs  # Vertex AI
    ├── bedrock.rs        # AWS Bedrock
    ├── sse.rs            # SSE streaming utilities
    └── mock.rs           # Testing provider (no API key needed)
```

## Core Types

### AgentMessage

```rust
enum AgentMessage {
    User(String),
    Assistant(Content),
    ToolCall(ToolCall),
    ToolResult(ToolResult),
    Extension(serde_json::Value),  // custom app data, doesn't affect LLM context
}
```

### AgentEvent (full lifecycle)

```
AgentStart → TurnStart → MessageUpdate(StreamDelta) → ToolExecution → TurnEnd → AgentEnd
```

StreamDelta variants: `Text { delta }`, `ToolCall { id, name, args }`, `ToolResult { tool_call_id, result }`

### AgentTool trait

```rust
pub trait AgentTool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn input_schema(&self) -> serde_json::Value;
    async fn execute(
        &self,
        input: serde_json::Value,
        on_update: Box<dyn Fn(String) + Send>,
    ) -> Result<ToolResult, String>;
}
```

The `on_update` callback enables streaming progress from tools back to the UI.

## Provider System

7 API protocols covering 20+ providers:

| Protocol | Providers |
|----------|-----------|
| Anthropic Messages | Claude (all versions) |
| OpenAI Completions | OpenAI, xAI, Groq, Cerebras, OpenRouter, Mistral, DeepSeek, etc. |
| OpenAI Responses | OpenAI (newer API) |
| Azure OpenAI | Azure |
| Google Generative AI | Gemini |
| Google Vertex | Vertex AI |
| Bedrock ConverseStream | AWS Bedrock |

Configuration is straightforward:

```rust
// Anthropic
Agent::new(AnthropicProvider).with_api_key(key).with_model("claude-sonnet-4-20250514")

// Any OpenAI-compatible
let model = ModelConfig::openai_compat("groq", "llama-3.3-70b", "https://api.groq.com/openai/v1");

// Local models
// --api-url http://localhost:1234/v1 --model my-model
```

## Key Features

### Tool Execution Strategies
- **Parallel** (default) — all tool calls concurrently
- **Sequential** — one at a time
- **Batched** — configurable batch size

### Context Management
- Token tracking (real counts from provider + estimation fallback)
- Tiered compaction: truncate tool output → summarize old turns → drop middle segments
- Execution limits: `max_turns`, `max_tokens`, `timeout`
- Overflow detection for all major providers

### Sub-Agents
Delegate tasks to child agent instances with independent tool sets:

```rust
let parent = Agent::new(provider)
    .with_tools(vec![
        SubAgentTool::new("search_docs", child_agent, child_tools, "Search knowledge base")
    ]);
```

### Skills System (Claude Code compatible)
```
skills/
└── git/
    └── SKILL.md   # YAML frontmatter + instructions
```

Agent sees a compact index in prompt; loads full SKILL.md via `read_file` when needed. Cross-compatible with Claude Code, Cursor, Gemini CLI.

### MCP Support
```rust
let mcp_client = McpClient::connect("stdio://python ./server.py")?;
agent.with_mcp(mcp_client)
```

### State Persistence
- `save_messages()` / `restore_messages()` — serialize and resume conversations

### Lifecycle Hooks
- `before_turn`, `after_turn`, `on_error`
- Steering: interrupt mid-run or queue follow-up work

### Retry
- Exponential backoff with jitter
- Rate limit (429) and server error (5xx) handling

### Multimodal
- `Content::Image { data, mime_type }` — embedded or URL
- Flows through tool results across all providers

## Minimal Usage Example

```rust
use yoagent::agent::Agent;
use yoagent::provider::AnthropicProvider;
use yoagent::types::*;

#[tokio::main]
async fn main() {
    let mut agent = Agent::new(AnthropicProvider)
        .with_system_prompt("You are helpful.")
        .with_model("claude-sonnet-4-20250514")
        .with_api_key(std::env::var("ANTHROPIC_API_KEY").unwrap());

    let mut rx = agent.prompt("What is Rust ownership?").await;

    while let Some(event) = rx.recv().await {
        match event {
            AgentEvent::MessageUpdate {
                delta: StreamDelta::Text { delta }, ..
            } => print!("{}", delta),
            AgentEvent::AgentEnd { .. } => break,
            _ => {}
        }
    }
}
```

## Dependencies

Core: `tokio`, `serde`, `serde_json`, `reqwest`, `async-trait`, `futures`, `thiserror`, `tracing`
Optional: `openapiv3`, `serde_yaml` (for OpenAPI/skills features)

## Integration with Atlas

### What yoagent gives us
- Agent loop with streaming events — we just consume `AgentEvent` in our ratatui render loop
- Built-in coding tools (bash, file read/write/edit, search, list) — usable out of the box
- Custom `AgentTool` trait — we can implement Atlas-specific tools (book search, annotation lookup, feed management)
- Provider agnostic — user picks their LLM
- MockProvider — testable without API keys
- Sub-agents — potential for specialized sub-tasks (e.g., summarize chapter, extract highlights)

### What we'd need to build
- **Ratatui chat view** — new component in `tui-components` that renders `AgentEvent` stream as a chat UI (input box, message bubbles, tool execution indicators, streaming text)
- **Atlas-specific tools** — implement `AgentTool` for: book search, reading session queries, bookmark/annotation CRUD, collection management, feed operations
- **CLI command** — new `atlas chat` or `atlas agent` command wiring the Agent to the TUI
- **Configuration** — API key storage, model selection, provider config (could extend `shared::config`)

### Estimated surface area
- Chat TUI component: ~400-600 lines (input, messages, streaming indicators)
- Atlas tools (5-8 tools): ~100-150 lines each
- CLI command + wiring: ~200-300 lines
- Config additions: ~50-100 lines
- **Total: ~1,500-2,500 lines of new code**, no rewrites needed

### Risk / Concerns
- yoagent is at 0.7.x — API may still shift. Pin version, expect some churn.
- Adds `reqwest` + `tokio` (already in our dep tree) but also provider-specific HTTP logic
- The built-in tools (bash, file) overlap with what an agent would do — evaluate security boundaries (e.g., sandboxing shell access)
- No TUI included — the entire chat UI is on us

## Alternatives Considered

| Crate | Pros | Cons |
|-------|------|------|
| **miniagent** | Even simpler, MCP support | Less mature, fewer providers |
| **rig** | More structured workflows | Heavier, more abstraction |
| **roll your own** | Full control | More code to maintain, provider compat is tedious |
| **pi_agent_rust** | Battle-tested, rich output | Monolithic binary, not a library |

## Verdict

yoagent is the right fit. It's the thinnest viable layer between "make HTTP calls to an LLM" and "have a working agent loop with tools." The event stream maps cleanly to a ratatui render loop, the tool trait is simple to implement, and it doesn't impose architectural opinions on the rest of Atlas.

**Next step:** If we decide to build this, move to `openspec/changes/` with a concrete proposal for the `atlas chat` feature.

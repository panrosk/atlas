## ADDED Requirements

### Requirement: Agent crate structure
The `core/agent` crate SHALL exist with module structure for config, agent wrapper, and tools, and SHALL compile as part of the workspace.

#### Scenario: Crate compiles
- **WHEN** `cargo check -p agent` is run
- **THEN** the crate compiles without errors

#### Scenario: Module structure present
- **WHEN** the crate is inspected
- **THEN** it contains modules: `lib.rs`, `config.rs`, `atlas_agent.rs`, and `tools/mod.rs`

### Requirement: Agent configuration types
The `core/agent` crate SHALL define an `AgentConfig` struct that holds provider name, model identifier, and API key.

#### Scenario: Config construction
- **WHEN** an `AgentConfig` is constructed with provider="anthropic", model="claude-sonnet-4-20250514", api_key="sk-..."
- **THEN** all fields are accessible and the struct is Clone + Debug

### Requirement: AtlasAgent wrapper
The `core/agent` crate SHALL define an `AtlasAgent` struct that wraps yoagent's `Agent` and exposes a `prompt()` method returning a receiver of agent events.

#### Scenario: AtlasAgent stub compiles
- **WHEN** `AtlasAgent::new(config)` is called with a valid `AgentConfig`
- **THEN** it returns an `AtlasAgent` instance (tools list is empty in this phase)

### Requirement: Tools module scaffold
The `core/agent` crate SHALL have a `tools/` module with placeholder submodules for future Atlas-specific tools.

#### Scenario: Tools module exists
- **WHEN** `tools/mod.rs` is inspected
- **THEN** it contains commented-out or empty submodule declarations for planned tools (book_search, annotations, bookmarks, collections, feeds)

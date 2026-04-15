## ADDED Requirements

### Requirement: Filesystem tools are registered in the agent tool registry
The agent tool registry in `core/agent/src/tools/mod.rs` SHALL export all five filesystem tools (`LsTool`, `ReadFileTool`, `FindFilesTool`, `StatTool`, `CopyFileTool`) alongside the existing domain tools. The CLI `ai` command SHALL instantiate and register these tools when building the tool list for `AtlasAgent`.

#### Scenario: Filesystem tools available in agent session
- **WHEN** the user starts an `atlas ai` session
- **THEN** the agent has access to `ls`, `read_file`, `find_files`, `stat`, and `copy_file` tools in addition to all existing domain tools

#### Scenario: CopyFileTool receives books directory path
- **WHEN** `CopyFileTool` is constructed in `apps/cli/src/commands/ai.rs`
- **THEN** it receives the atlas books directory path from `AppContext` config so copy destination is always correctly scoped

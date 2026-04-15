pub mod config;
pub mod atlas_agent;
pub mod tools;

pub use atlas_agent::{AtlasAgent, ATLAS_BASE_SYSTEM_PROMPT};
pub use config::AgentConfig;
pub use tools::reader::{
    AddHighlightTool, AddNoteTool, CloseReadingSessionTool, GetAnnotationsTool, GetChapterTool,
    GetCurrentChapterTool, GetTocTool, OpenReadingSessionTool, SharedReadingSession,
    build_reading_context, new_shared_session,
};

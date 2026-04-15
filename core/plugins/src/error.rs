use thiserror::Error;

#[derive(Error, Debug)]
pub enum PluginError {
    #[error("Lua error: {0}")]
    LuaError(#[from] mlua::Error),

    #[error("HTTP error: {0}")]
    HttpError(#[from] reqwest::Error),

    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("Plugin not found: {0}")]
    PluginNotFound(String),

    #[error("Plugin execution error: {0}")]
    ExecutionError(String),

    #[error("Plugin load error: {0}")]
    LoadError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, PluginError>;

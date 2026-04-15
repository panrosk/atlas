use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    pub storage: Storage,
    pub preferences: Preferences,
    pub sync: Option<Syncronization>,
    pub advanced: Option<Advanced>,
    #[serde(default)]
    pub books: BooksConfig,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Storage {
    pub highlights_dir: PathBuf,
    pub bookmarks_dir: PathBuf,
    pub books_path: PathBuf,
    pub db_path: PathBuf,
    pub raw_sources_dir: PathBuf,
    #[serde(default = "default_plugins_dir")]
    pub plugins_dir: PathBuf,
    #[serde(default = "default_feeds_path")]
    pub feeds_path: PathBuf,
}

fn default_plugins_dir() -> PathBuf {
    PathBuf::from("plugins")
}

fn default_feeds_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".atlas").join("feeds")
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Preferences {
    pub language: String,
    pub theme: String,
    pub default_editor: String,
    pub export_format: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Syncronization {
    pub enabled: bool,
    pub provider: String,
    pub remote_path: Option<String>,
    pub interval_minutes: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Advanced {
    pub debug_mode: bool,
    pub log_level: String,
    pub experimental_features: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BooksConfig {
    /// Directory where imported books are stored
    #[serde(default = "default_books_dir")]
    pub books_dir: PathBuf,

    /// Directory where cover images are stored
    #[serde(default = "default_covers_dir")]
    pub covers_dir: PathBuf,

    /// Tags to automatically apply to imported books
    #[serde(default = "default_auto_tags")]
    pub auto_tags: Vec<String>,

    /// Watch settings for automatic book imports
    #[serde(default)]
    pub watch: WatchConfig,
}

impl Default for BooksConfig {
    fn default() -> Self {
        Self {
            books_dir: default_books_dir(),
            covers_dir: default_covers_dir(),
            auto_tags: default_auto_tags(),
            watch: WatchConfig::default(),
        }
    }
}

fn default_books_dir() -> PathBuf {
    PathBuf::from("books")
}

fn default_covers_dir() -> PathBuf {
    PathBuf::from("covers")
}

fn default_auto_tags() -> Vec<String> {
    vec!["imported".to_string()]
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WatchConfig {
    /// Whether to automatically start watching for new books
    #[serde(default)]
    pub enabled: bool,

    /// Number of seconds to wait before importing a file (debouncing)
    #[serde(default = "default_debounce_seconds")]
    pub debounce_seconds: u64,
}

impl Default for WatchConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            debounce_seconds: default_debounce_seconds(),
        }
    }
}

fn default_debounce_seconds() -> u64 {
    3
}

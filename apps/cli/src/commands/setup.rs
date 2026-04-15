use clap::{Arg, ArgMatches, Command};
use shared::config::setup::{is_configuration_setup, load_configuration};
use std::path::PathBuf;

use crate::commands::{AppCommand, AppContext};

pub struct Setup {}

impl Setup {
    /// Handle setup command without needing AppContext (since it creates the config)
    pub async fn handle_without_context(matches: &ArgMatches) {
        let custom_path = matches.get_one::<String>("path").map(|s| PathBuf::from(s));

        if let Some(ref path) = custom_path {
            if !path.is_absolute() {
                println!("Error: Path must be absolute");
                return;
            }
        }

        if is_configuration_setup() {
            println!("Configuration is already set up!");
            return;
        }

        println!("Setting up Atlas configuration...");
        let config = load_configuration(custom_path.as_ref()).await;
        println!("✓ Configuration created successfully!");
        println!("  Database: {}", config.storage.db_path.display());
        println!("  Highlights: {}", config.storage.highlights_dir.display());
        println!("  Bookmarks: {}", config.storage.bookmarks_dir.display());
    }
}

#[async_trait::async_trait]
impl AppCommand for Setup {
    fn command() -> Command {
        Command::new("setup")
            .about("Setup the root directory for Atlas configuration")
            .arg(
                Arg::new("path")
                    .long("path")
                    .short('p')
                    .value_name("PATH")
                    .help("Absolute path for MindShelf root directory (e.g., /home/user/mindshelf)")
                    .required(false),
            )
    }

    async fn handle(_ctx: AppContext, matches: &ArgMatches) {
        Self::handle_without_context(matches).await;
    }
}

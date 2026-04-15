use anyhow::Result;
use clap::{Arg, Command};
use shared::config::setup::load_configuration;
use tracing_subscriber::EnvFilter;

use crate::commands::ai::Ai;
use crate::commands::annotations::Annotations;
use crate::commands::books::Books;
use crate::commands::bookmarks::Bookmarks;
use crate::commands::collections::Collections;
use crate::commands::devices::Devices;
use crate::commands::feeds::Feeds;
use crate::commands::highlights::Highlights;
use crate::commands::markdown::Markdown;
use crate::commands::plugin::Plugin;
use crate::commands::read::Reading;
use crate::commands::setup::Setup;
use crate::commands::{AppCommand, AppContext};

pub struct App;

impl App {
    fn command() -> Command {
        Command::new("atlas")
            .version("0.0.1")
            .arg(Arg::new("name").help("Does things"))
            .subcommand(Setup::command())
            .subcommand(Books::command())
            .subcommand(Devices::command())
            .subcommand(Feeds::command())
            .subcommand(Bookmarks::command())
            .subcommand(Highlights::command())
            .subcommand(Reading::command())
            .subcommand(Markdown::command())
            .subcommand(Plugin::command())
            .subcommand(Annotations::command())
            .subcommand(Collections::command())
            .subcommand(Ai::command())
    }

    pub async fn run() -> Result<()> {
        // Log to file when ATLAS_DEBUG is set, so the TUI isn't polluted.
        if std::env::var("ATLAS_DEBUG").is_ok() {
            let log_path = dirs::home_dir()
                .unwrap_or_else(|| std::path::PathBuf::from("."))
                .join(".atlas")
                .join("debug.log");
            if let Some(parent) = log_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&log_path)
                .expect("cannot open debug log");
            tracing_subscriber::fmt()
                .with_writer(std::sync::Mutex::new(file))
                .with_env_filter(
                    EnvFilter::try_from_env("ATLAS_LOG").unwrap_or_else(|_| EnvFilter::new("debug")),
                )
                .with_ansi(false)
                .init();
            tracing::info!("Atlas debug logging started → {}", log_path.display());
        }

        let matches = Self::command().get_matches();

        // Setup command doesn't need config, so handle it separately
        if let Some(("setup", sub_matches)) = matches.subcommand() {
            Setup::handle_without_context(sub_matches).await;
            return Ok(());
        }

        // Load configuration for all other commands
        let config = load_configuration(None::<&std::path::Path>).await;
        let ctx = match AppContext::new(config).await {
            Ok(ctx) => ctx,
            Err(e) => {
                eprintln!("Failed to initialize application context: {}", e);
                return Err(e);
            }
        };

        match matches.subcommand() {
            Some(("books", sub_matches)) => {
                Books::handle(ctx, sub_matches).await;
            }
            Some(("highlights", sub_matches)) => {
                Highlights::handle(ctx, sub_matches).await;
            }
            Some(("read", sub_matches)) => {
                Reading::handle(ctx, sub_matches).await;
            }
            Some(("markdown", sub_matches)) => {
                Markdown::handle(ctx, sub_matches).await;
            }
            Some(("feeds", sub_matches)) => {
                Feeds::handle(ctx, sub_matches).await;
            }
            Some(("bookmarks", sub_matches)) => {
                Bookmarks::handle(ctx, sub_matches).await;
            }
            Some(("plugin", sub_matches)) => {
                Plugin::handle(ctx, sub_matches).await;
            }
            Some(("annotations", sub_matches)) => {
                Annotations::handle(ctx, sub_matches).await;
            }
            Some(("collections", sub_matches)) => {
                Collections::handle(ctx, sub_matches).await;
            }
            Some(("ai", sub_matches)) => {
                Ai::handle(ctx, sub_matches).await;
            }
            Some(("devices", sub_matches)) => {
                Devices::handle(ctx, sub_matches).await;
            }
            Some((name, _)) => {
                println!("Unknown subcommand: {}", name);
            }
            None => {
                println!("No command provided");
            }
        };
        Ok(())
    }
}

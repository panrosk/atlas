use crate::commands::providers::get_available_extractors;
use crate::commands::{AppCommand, AppContext};
use clap::{ArgMatches, Command};
use datasources::domain::{DataSource, DataSourceType};
use inquire::{Select, Text};
use strum::IntoEnumIterator;
use uuid::Uuid;

pub struct Highlights {}

impl Highlights {
    pub async fn free_form(ctx: AppContext) {
        let source_type = match Select::new(
            "Select your data source",
            DataSourceType::iter().collect::<Vec<_>>(),
        )
        .prompt()
        {
            Ok(st) => st,
            Err(_) => {
                eprintln!("Data source selection cancelled.");
                return;
            }
        };

        let datasource = match source_type {
            DataSourceType::Book => {
                let title = match Text::new("Book title:").prompt() {
                    Ok(t) => t,
                    Err(_) => {
                        eprintln!("Input cancelled.");
                        return;
                    }
                };
                let author = match Text::new("Author:").prompt() {
                    Ok(a) => a,
                    Err(_) => {
                        eprintln!("Input cancelled.");
                        return;
                    }
                };
                let cover = match Text::new("Cover URL (optional, press Enter to skip):").prompt() {
                    Ok(c) if !c.trim().is_empty() => Some(c),
                    _ => None,
                };
                DataSource::new_book(title, author, cover)
            }
            DataSourceType::Website => {
                let url = match Text::new("Website URL:").prompt() {
                    Ok(u) => u,
                    Err(_) => {
                        eprintln!("Input cancelled.");
                        return;
                    }
                };
                let title = match Text::new("Page title (optional, press Enter to skip):").prompt()
                {
                    Ok(t) if !t.trim().is_empty() => Some(t),
                    _ => None,
                };
                DataSource::new_website(url, title)
            }
            DataSourceType::RSSFeed => {
                let feed_url = match Text::new("RSS Feed URL:").prompt() {
                    Ok(u) => u,
                    Err(_) => {
                        eprintln!("Input cancelled.");
                        return;
                    }
                };
                let episode_title =
                    match Text::new("Episode title (optional, press Enter to skip):").prompt() {
                        Ok(t) if !t.trim().is_empty() => Some(t),
                        _ => None,
                    };
                DataSource::new_rss_feed(feed_url, episode_title)
            }
            DataSourceType::SocialMedia => {
                let platform = match Text::new("Platform (e.g., Twitter, LinkedIn):").prompt() {
                    Ok(p) => p,
                    Err(_) => {
                        eprintln!("Input cancelled.");
                        return;
                    }
                };
                let username = match Text::new("Username (optional, press Enter to skip):").prompt()
                {
                    Ok(u) if !u.trim().is_empty() => Some(u),
                    _ => None,
                };
                DataSource::new_social_media(platform, username)
            }
            DataSourceType::Podcast => {
                let show_name = match Text::new("Podcast show name:").prompt() {
                    Ok(s) => s,
                    Err(_) => {
                        eprintln!("Input cancelled.");
                        return;
                    }
                };
                let episode_title = match Text::new("Episode title:").prompt() {
                    Ok(e) => e,
                    Err(_) => {
                        eprintln!("Input cancelled.");
                        return;
                    }
                };
                DataSource::new_podcast(episode_title, show_name)
            }
            DataSourceType::Other => DataSource::new_other(),
        };

        let content = match Text::new("Enter your highlight:").prompt() {
            Ok(c) => c,
            Err(_) => {
                eprintln!("Input cancelled.");
                return;
            }
        };

        match ctx
            .highlight_service
            .create_highlight(content, datasource)
            .await
        {
            Ok(highlight) => {
                println!("\nHighlight saved successfully!\n");
                println!("{}", highlight);
            }
            Err(e) => {
                eprintln!("Error saving highlight: {}", e);
            }
        }
    }
}

#[async_trait::async_trait]
impl AppCommand for Highlights {
    fn command() -> Command {
        Command::new("highlights")
            .about("This utility is for managing highlights")
            .subcommand_required(true)
            .arg_required_else_help(true)
            .subcommand(
                Command::new("extract")
                    .about("Extract highlights from a source")
                    .arg(clap::arg!(--provider <PROVIDER> "Specify the provider")),
            )
            .subcommand(Command::new("free-form").about("Insert a freeform highligt from the cli"))
            .subcommand(
                Command::new("list")
                    .about("List all highlights or filter by source")
                    .arg(clap::arg!(--source <SOURCE> "Filter by data source").required(false)),
            )
            .subcommand(
                Command::new("search")
                    .about("Search highlights by content")
                    .arg(clap::arg!(<QUERY> "Search query")),
            )
            .subcommand(
                Command::new("get")
                    .about("Get a specific highlight by ID")
                    .arg(clap::arg!(<ID> "Highlight UUID")),
            )
            .subcommand(
                Command::new("get_random").about("Gets a random highlight from your colletion"),
            )
    }

    async fn handle(ctx: AppContext, matches: &ArgMatches) {
        match matches.subcommand() {
            Some(("extract", sub_matches)) => {
                let extractors = get_available_extractors();

                let selected_extractor =
                    if let Some(provider_name) = sub_matches.get_one::<String>("provider") {
                        // Provider specified via CLI argument
                        extractors
                            .into_iter()
                            .find(|e| e.name().eq_ignore_ascii_case(provider_name))
                    } else {
                        // Show selection menu
                        let options: Vec<String> = extractors
                            .iter()
                            .map(|e| format!("{} - {}", e.name(), e.description()))
                            .collect();

                        match Select::new("Select an extractor:", options).prompt() {
                            Ok(selected) => {
                                let selected_name = selected.split(" - ").next().unwrap();
                                extractors.into_iter().find(|e| e.name() == selected_name)
                            }
                            Err(_) => {
                                eprintln!("Extractor selection cancelled.");
                                return;
                            }
                        }
                    };

                match selected_extractor {
                    Some(extractor) => {
                        println!("Running {} extractor...", extractor.name());
                        match extractor.extract(&ctx).await {
                            Ok(highlights) => {
                                println!("Extracted {} highlights", highlights.len());
                                for highlight in highlights {
                                    let content = highlight.content().to_string();
                                    let datasource = highlight.datasource().clone();
                                    match ctx
                                        .highlight_service
                                        .create_highlight(content, datasource)
                                        .await
                                    {
                                        Ok(_) => println!("Saved: {}", highlight.content()),
                                        Err(e) => eprintln!("Error saving highlight: {}", e),
                                    }
                                }
                            }
                            Err(e) => eprintln!("Error extracting highlights: {}", e),
                        }
                    }
                    None => {
                        eprintln!("Unknown extractor. Available extractors:");
                        for extractor in get_available_extractors() {
                            eprintln!("  - {}", extractor.name());
                        }
                    }
                }
            }
            Some(("free-form", _sub_matches)) => Highlights::free_form(ctx).await,
            Some(("list", _sub_matches)) => match ctx.highlight_service.list_all_highlights().await
            {
                Ok(highlights) => {
                    if highlights.is_empty() {
                        println!("No highlights found.");
                    } else {
                        println!("Found {} highlight(s):\n", highlights.len());
                        for highlight in highlights {
                            println!("{}", highlight);
                            println!();
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Error listing highlights: {}", e);
                }
            },
            Some(("search", sub_matches)) => {
                if let Some(query) = sub_matches.get_one::<String>("QUERY") {
                    match ctx.highlight_service.search_highlights(query).await {
                        Ok(highlights) => {
                            if highlights.is_empty() {
                                println!("No highlights found matching '{}'", query);
                            } else {
                                println!(
                                    "Found {} highlight(s) matching '{}':\n",
                                    highlights.len(),
                                    query
                                );
                                for highlight in highlights {
                                    println!("{}", highlight);
                                    println!();
                                }
                            }
                        }
                        Err(e) => {
                            eprintln!("Error searching highlights: {}", e);
                        }
                    }
                }
            }
            Some(("get", sub_matches)) => {
                if let Some(id_str) = sub_matches.get_one::<String>("ID") {
                    match Uuid::parse_str(id_str) {
                        Ok(id) => match ctx.highlight_service.get_highlight(id).await {
                            Ok(Some(highlight)) => {
                                println!("{}", highlight);
                            }
                            Ok(None) => {
                                println!("No highlight found with ID: {}", id_str);
                            }
                            Err(e) => {
                                eprintln!("Error fetching highlight: {}", e);
                            }
                        },
                        Err(_) => {
                            eprintln!("Invalid UUID format: {}", id_str);
                        }
                    }
                }
            }
            Some(("get_random", _)) => match ctx.highlight_service.get_random_highlight().await {
                Ok(Some(highlight)) => {
                    println!("{}", highlight);
                }
                Ok(None) => {
                    println!("No highlights found in your collection.");
                }
                Err(e) => {
                    eprintln!("Error fetching random highlight: {}", e);
                }
            },
            _ => {
                println!("No valid subcommand provided");
            }
        }
    }
}

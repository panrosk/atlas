use books::services::book::ListBooksOptions;
use books::services::collection::CreateCollectionInput;
use clap::{Arg, ArgMatches, Command};
use uuid::Uuid;

use crate::commands::{AppCommand, AppContext};

pub struct Collections;

#[async_trait::async_trait]
impl AppCommand for Collections {
    fn command() -> Command {
        Command::new("collections")
            .about("Manage collections (group books, bookmarks, highlights, notes)")
            .subcommand(
                Command::new("new")
                    .about("Create a new collection")
                    .arg(
                        Arg::new("name")
                            .required(true)
                            .index(1)
                            .help("Collection name"),
                    )
                    .arg(
                        Arg::new("description")
                            .long("description")
                            .short('d')
                            .value_name("TEXT")
                            .help("Optional description"),
                    )
                    .arg(
                        Arg::new("parent")
                            .long("parent")
                            .value_name("ID")
                            .help("Parent collection ID (for nested collections)"),
                    ),
            )
            .subcommand(Command::new("list").about("List all collections"))
            .subcommand(
                Command::new("delete")
                    .about("Delete a collection (books are not deleted)")
                    .arg(
                        Arg::new("id")
                            .required(true)
                            .index(1)
                            .help("Collection ID"),
                    ),
            )
            .subcommand(
                Command::new("add")
                    .about("Add a book to a collection")
                    .arg(
                        Arg::new("collection")
                            .required(true)
                            .index(1)
                            .help("Collection ID"),
                    )
                    .arg(
                        Arg::new("book")
                            .required(true)
                            .index(2)
                            .help("Book ID"),
                    ),
            )
            .subcommand(
                Command::new("remove")
                    .about("Remove a book from a collection")
                    .arg(
                        Arg::new("collection")
                            .required(true)
                            .index(1)
                            .help("Collection ID"),
                    )
                    .arg(
                        Arg::new("book")
                            .required(true)
                            .index(2)
                            .help("Book ID"),
                    ),
            )
            .subcommand(
                Command::new("show")
                    .about("Show books in a collection")
                    .arg(
                        Arg::new("id")
                            .required(true)
                            .index(1)
                            .help("Collection ID"),
                    ),
            )
    }

    async fn handle(ctx: AppContext, matches: &ArgMatches) {
        match matches.subcommand() {
            Some(("new", sub)) => Self::handle_new(&ctx, sub).await,
            Some(("list", _)) => Self::handle_list(&ctx).await,
            Some(("delete", sub)) => Self::handle_delete(&ctx, sub).await,
            Some(("add", sub)) => Self::handle_add(&ctx, sub).await,
            Some(("remove", sub)) => Self::handle_remove(&ctx, sub).await,
            Some(("show", sub)) => Self::handle_show(&ctx, sub).await,
            _ => {
                println!("Use `atlas collections --help` to see available subcommands.");
            }
        }
    }
}

impl Collections {
    async fn handle_new(ctx: &AppContext, matches: &ArgMatches) {
        let name = matches.get_one::<String>("name").unwrap().clone();
        let description = matches.get_one::<String>("description").cloned();
        let parent_id = matches
            .get_one::<String>("parent")
            .and_then(|s| Uuid::parse_str(s).ok());

        let input = CreateCollectionInput {
            name,
            description,
            parent_id,
            color: None,
            icon: None,
        };

        match ctx.collection_service.create_collection(input).await {
            Ok(c) => {
                println!("Collection created");
                println!("  ID:   {}", c.id);
                println!("  Name: {}", c.name);
                if let Some(desc) = &c.description {
                    println!("  Desc: {}", desc);
                }
                if let Some(parent) = c.parent_id {
                    println!("  Parent: {}", parent);
                }
            }
            Err(e) => eprintln!("Error creating collection: {}", e),
        }
    }

    async fn handle_list(ctx: &AppContext) {
        match ctx.collection_service.list_all_collections().await {
            Ok(collections) if collections.is_empty() => {
                println!("No collections found. Use `atlas collections new <name>` to create one.");
            }
            Ok(collections) => {
                println!("{:<38}  {}", "ID", "NAME");
                println!("{}", "-".repeat(60));
                for c in &collections {
                    let indent = if c.parent_id.is_some() { "  └ " } else { "" };
                    println!("{:<38}  {}{}", c.id, indent, c.name);
                }
                println!("\n{} collection(s)", collections.len());
            }
            Err(e) => eprintln!("Error listing collections: {}", e),
        }
    }

    async fn handle_delete(ctx: &AppContext, matches: &ArgMatches) {
        let id_str = matches.get_one::<String>("id").unwrap();
        let id = match Uuid::parse_str(id_str) {
            Ok(id) => id,
            Err(_) => {
                eprintln!("Invalid collection ID: {}", id_str);
                return;
            }
        };

        match ctx.collection_service.delete_collection(id).await {
            Ok(()) => println!("Collection {} deleted.", id),
            Err(e) => eprintln!("Error deleting collection: {}", e),
        }
    }

    async fn handle_add(ctx: &AppContext, matches: &ArgMatches) {
        let collection_str = matches.get_one::<String>("collection").unwrap();
        let book_str = matches.get_one::<String>("book").unwrap();

        let collection_id = match Uuid::parse_str(collection_str) {
            Ok(id) => id,
            Err(_) => {
                eprintln!("Invalid collection ID: {}", collection_str);
                return;
            }
        };
        let book_id = match Uuid::parse_str(book_str) {
            Ok(id) => id,
            Err(_) => {
                eprintln!("Invalid book ID: {}", book_str);
                return;
            }
        };

        match ctx
            .collection_service
            .add_book_to_collection(collection_id, book_id)
            .await
        {
            Ok(()) => println!("Book {} added to collection {}.", book_id, collection_id),
            Err(e) => eprintln!("Error adding book to collection: {}", e),
        }
    }

    async fn handle_remove(ctx: &AppContext, matches: &ArgMatches) {
        let collection_str = matches.get_one::<String>("collection").unwrap();
        let book_str = matches.get_one::<String>("book").unwrap();

        let collection_id = match Uuid::parse_str(collection_str) {
            Ok(id) => id,
            Err(_) => {
                eprintln!("Invalid collection ID: {}", collection_str);
                return;
            }
        };
        let book_id = match Uuid::parse_str(book_str) {
            Ok(id) => id,
            Err(_) => {
                eprintln!("Invalid book ID: {}", book_str);
                return;
            }
        };

        match ctx
            .collection_service
            .remove_book_from_collection(collection_id, book_id)
            .await
        {
            Ok(()) => println!("Book {} removed from collection {}.", book_id, collection_id),
            Err(e) => eprintln!("Error removing book from collection: {}", e),
        }
    }

    async fn handle_show(ctx: &AppContext, matches: &ArgMatches) {
        let id_str = matches.get_one::<String>("id").unwrap();
        let id = match Uuid::parse_str(id_str) {
            Ok(id) => id,
            Err(_) => {
                eprintln!("Invalid collection ID: {}", id_str);
                return;
            }
        };

        // Show collection info
        match ctx.collection_service.get_collection(id).await {
            Ok(Some(c)) => {
                println!("Collection: {}", c.name);
                if let Some(desc) = &c.description {
                    println!("Description: {}", desc);
                }
                println!("ID: {}", c.id);
            }
            Ok(None) => {
                eprintln!("Collection not found: {}", id);
                return;
            }
            Err(e) => {
                eprintln!("Error fetching collection: {}", e);
                return;
            }
        }

        // Show books in collection
        match ctx
            .book_service
            .list_books(ListBooksOptions {
                collection_id: Some(id),
                ..Default::default()
            })
            .await
        {
            Ok(books) if books.is_empty() => {
                println!("\nNo books in this collection.");
            }
            Ok(books) => {
                println!("\nBooks ({}):", books.len());
                println!("{:<38}  {}", "ID", "TITLE");
                println!("{}", "-".repeat(60));
                for b in &books {
                    println!("{:<38}  {}", b.id, b.title);
                }
            }
            Err(e) => eprintln!("Error listing books: {}", e),
        }
    }
}

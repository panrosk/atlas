use crate::commands::{AppCommand, AppContext};
use books::domain::book::{BookFormat, BookMetadata, SourceType};
use books::services::book::CreateBookInput;
use books::services::{BookDiscovery, BookWatcher};
use clap::{ArgMatches, Command};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

#[cfg(feature = "pdf-reader")]
use books::readers::pdf::{PdfReader, PdfReaderOptions};
#[cfg(feature = "pdf-reader")]
use books::readers::reader::Locator;

pub struct Books {}

impl Books {
    /// Detect book format from file extension
    fn detect_format(path: &PathBuf) -> BookFormat {
        match path.extension().and_then(|s| s.to_str()) {
            Some("epub") => BookFormat::EPUB,
            Some("mobi") => BookFormat::MOBI,
            Some("azw3") => BookFormat::AZW3,
            Some("pdf") => BookFormat::PDF,
            Some("html") | Some("htm") => BookFormat::HTML,
            Some("md") | Some("markdown") => BookFormat::Markdown,
            Some("txt") => BookFormat::PlainText,
            Some("djvu") => BookFormat::DJVU,
            Some("cbz") => BookFormat::CBZ,
            Some("cbr") => BookFormat::CBR,
            _ => BookFormat::Unknown,
        }
    }

    /// Extract metadata from EPUB file
    /// For now, returns None - in future can parse EPUB metadata
    fn extract_epub_metadata(_path: &PathBuf) -> Option<(String, Option<String>)> {
        // TODO: Implement EPUB metadata extraction
        // This would use the EpubReader to extract title and author
        None
    }

    /// Handle the 'add' subcommand to import a single book
    async fn handle_add(ctx: AppContext, matches: &ArgMatches) {
        let file_path = matches.get_one::<String>("file").unwrap();
        let path = PathBuf::from(file_path);

        // Verify file exists
        if !path.exists() {
            eprintln!("Error: File not found: {}", file_path);
            return;
        }

        // Detect format
        let format = Self::detect_format(&path);
        if matches!(format, BookFormat::Unknown) {
            eprintln!("Error: Unsupported file format");
            eprintln!("Supported formats: epub, mobi, azw3, pdf, html, md, txt, djvu, cbz, cbr");
            return;
        }

        // Get title and author
        let (title, author) = if let Some(title_override) = matches.get_one::<String>("title") {
            // User provided title via flag
            (
                title_override.clone(),
                matches.get_one::<String>("author").cloned(),
            )
        } else if matches!(format, BookFormat::EPUB) {
            // Try to extract from EPUB metadata
            if let Some((extracted_title, extracted_author)) = Self::extract_epub_metadata(&path) {
                (extracted_title, extracted_author)
            } else {
                // Fall back to filename
                let filename = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Unknown Book")
                    .to_string();
                println!("Warning: Could not extract metadata from EPUB, using filename as title");
                (filename, None)
            }
        } else {
            // Use filename as title for non-EPUB files
            let filename = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Unknown Book")
                .to_string();
            (filename, matches.get_one::<String>("author").cloned())
        };

        println!("Importing book...");
        println!("  Title: {}", title);
        if let Some(ref author) = author {
            println!("  Author: {}", author);
        }
        println!("  Format: {:?}", format);

        // Create book input
        let input = CreateBookInput {
            title: title.clone(),
            author: author.clone(),
            isbn: matches.get_one::<String>("isbn").cloned(),
            source_type: SourceType::Manual,
            format: format.clone(),
            metadata: BookMetadata {
                publisher: matches.get_one::<String>("publisher").cloned(),
                publication_date: None,
                edition: None,
                language: Some("en".to_string()), // TODO: Make configurable
                page_count: None,
                word_count: None,
                description: None,
                genre: vec![],
                categories: vec![],
                cover_url: None,
                cover_path: None,
                rating: None,
                abf_package_path: None,
                review: None,
                notes: None,
                series_name: None,
                series_position: None,
                file_path: None,
                file_size: None,
                file_hash: None,
                custom_fields: HashMap::new(),
            },
            collections: vec![],
            tags: matches
                .get_many::<String>("tags")
                .map(|vals| vals.map(|s| s.to_string()).collect())
                .unwrap_or_default(),
            source_file_path: Some(path),
        };

        // Import the book
        match ctx.book_service.create_book(input).await {
            Ok(book) => {
                println!("\nBook imported successfully!");
                println!("  ID: {}", book.id);
                println!("  Title: {}", book.title);
                if let Some(author) = &book.author {
                    println!("  Author: {}", author);
                }
                if let Some(file_path) = &book.metadata.file_path {
                    println!("  Stored at: {}", file_path.display());
                }
                if let Some(size) = book.metadata.file_size {
                    println!("  File size: {} bytes", size);
                }
            }
            Err(e) => {
                eprintln!("Error importing book: {}", e);
            }
        }
    }

    /// Handle the 'list' subcommand to display all books
    async fn handle_list(ctx: AppContext, matches: &ArgMatches) {
        let verbose = matches.get_flag("verbose");
        let tag_filter = matches.get_one::<String>("tag");
        let recently_added = matches.get_flag("recently-added");

        match ctx
            .book_service
            .list_books(books::services::book::ListBooksOptions::default())
            .await
        {
            Ok(mut books) => {
                // Apply tag filter
                if let Some(tag) = tag_filter {
                    books.retain(|book| book.tags.contains(tag));
                }

                // Sort by most recently added if requested
                if recently_added {
                    books.sort_by(|a, b| b.added_date.cmp(&a.added_date));
                    // Limit to 20 most recent
                    books.truncate(20);
                }

                if books.is_empty() {
                    if tag_filter.is_some() {
                        println!("No books found with tag: {}", tag_filter.unwrap());
                    } else {
                        println!("No books found in your library.");
                        println!(
                            "\nUse 'atlas books scan' to import books from your books directory"
                        );
                        println!("Or use 'atlas books add <file>' to import a specific book");
                    }
                } else {
                    let header = if let Some(tag) = tag_filter {
                        format!("Books tagged '{}' ({} books):", tag, books.len())
                    } else if recently_added {
                        format!("Recently Added Books ({} books):", books.len())
                    } else {
                        format!("Your Library ({} books):", books.len())
                    };
                    println!("{}\n", header);

                    for book in books {
                        let status_icon = match book.read_status {
                            books::domain::book::ReadStatus::ToRead => "[ ]",
                            books::domain::book::ReadStatus::Reading => "[~]",
                            books::domain::book::ReadStatus::Finished => "[x]",
                            books::domain::book::ReadStatus::Abandoned => "[!]",
                            books::domain::book::ReadStatus::Reference => "[*]",
                        };

                        println!("{} {}", status_icon, book.title);
                        if let Some(author) = &book.author {
                            println!("    by {}", author);
                        }

                        if verbose {
                            println!("    ID: {}", book.id);
                            if let Some(isbn) = &book.isbn {
                                println!("    ISBN: {}", isbn);
                            }
                        }

                        println!(
                            "    Format: {:?} | Added: {}",
                            book.format,
                            book.added_date.format("%Y-%m-%d")
                        );

                        if verbose {
                            if let Some(file_path) = &book.metadata.file_path {
                                println!("    Location: {}", file_path.display());
                            }
                            if let Some(page_count) = book.metadata.page_count {
                                println!("    Pages: {}", page_count);
                            }
                            if let Some(file_size) = book.metadata.file_size {
                                let size_mb = file_size as f64 / 1_048_576.0;
                                println!("    File size: {:.2} MB", size_mb);
                            }
                        }

                        if !book.tags.is_empty() {
                            println!("    Tags: {}", book.tags.join(", "));
                        }
                        println!();
                    }
                }
            }
            Err(e) => {
                eprintln!("Error listing books: {}", e);
            }
        }
    }

    /// Handle the 'scan' subcommand to discover and import books from a directory
    async fn handle_scan(ctx: AppContext, matches: &ArgMatches) {
        // Determine directory to scan
        let dir_path = if let Some(directory) = matches.get_one::<String>("dir") {
            PathBuf::from(directory)
        } else {
            // Use default books directory from config
            ctx._config.storage.books_path.clone()
        };

        if !dir_path.exists() {
            eprintln!("Error: Directory not found: {}", dir_path.display());
            eprintln!("Tip: Create the directory or specify a different path with --dir");
            return;
        }

        if !dir_path.is_dir() {
            eprintln!("Error: Path is not a directory: {}", dir_path.display());
            return;
        }

        let recursive = matches.get_flag("recursive");
        let verbose = matches.get_flag("verbose");
        let ocr_enabled = matches.get_flag("ocr");
        let ocr_language = matches
            .get_one::<String>("ocr-lang")
            .cloned()
            .unwrap_or_else(|| "eng".to_string());
        let ocr_min_text_len = matches
            .get_one::<String>("ocr-min-text")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(50);
        let ocr_force = matches.get_flag("ocr-force");
        let ocr_max_pages = matches
            .get_one::<String>("ocr-max-pages")
            .and_then(|v| v.parse::<usize>().ok());

        println!("Scanning {} for book files...", dir_path.display());
        if recursive {
            println!("  Mode: Recursive (including subdirectories)");
        }
        if ocr_enabled {
            println!(
                "  OCR: enabled (lang={}, min_text={})",
                ocr_language, ocr_min_text_len
            );
            if ocr_force {
                println!("  OCR: force enabled");
            }
            if let Some(max_pages) = ocr_max_pages {
                println!("  OCR: max pages {}", max_pages);
            }
        }
        println!();

        // Create discovery service with covers directory
        let covers_dir = ctx._config.storage.books_path.join("covers");
        let discovery = BookDiscovery::with_covers_dir(covers_dir);

        // Scan directory
        let discovered_books = match discovery.scan_directory(&dir_path, recursive).await {
            Ok(books) => books,
            Err(e) => {
                eprintln!("Error scanning directory: {}", e);
                return;
            }
        };

        if discovered_books.is_empty() {
            println!("No book files found in directory");
            println!("\nSupported formats: epub, pdf, mobi, azw3, txt, md, html, djvu, cbz, cbr");
            return;
        }

        let total_books = discovered_books.len();
        println!("Found {} book(s)\n", total_books);
        println!("Importing books:\n");

        let mut imported = 0;
        let mut skipped = 0;
        let mut failed = 0;

        for discovered in discovered_books {
            if verbose {
                println!("Processing: {}", discovered.file_path.display());
            }

            // Store values before moving discovered
            let book_format = discovered.format.clone();
            let suggested_title = discovered.suggested_title.clone();
            let suggested_author = discovered.suggested_author.clone();
            let suggested_isbn = discovered.suggested_isbn.clone();

            // Create book input from discovered book
            let input = CreateBookInput {
                title: suggested_title.clone(),
                author: suggested_author.clone(),
                isbn: suggested_isbn.clone(),
                source_type: SourceType::Import("scan".to_string()),
                format: book_format.clone(),
                metadata: discovered.metadata,
                collections: vec![],
                tags: vec!["imported".to_string()],
                source_file_path: Some(discovered.file_path.clone()),
            };

            // Try to import the book
            match ctx.book_service.create_book(input).await {
                Ok(book) => {
                    let status_line = if let Some(ref author) = suggested_author {
                        format!("✓ {} - {} ({:?})", suggested_title, author, book_format)
                    } else {
                        format!("✓ {} ({:?})", suggested_title, book_format)
                    };

                    if let Some(isbn) = &suggested_isbn {
                        println!("{} ISBN: {}", status_line, isbn);
                    } else {
                        println!("{}", status_line);
                    }

                    if verbose {
                        if let Some(page_count) = book.metadata.page_count {
                            println!("    {} pages", page_count);
                        }
                        if let Some(file_size) = book.metadata.file_size {
                            println!("    {} bytes", file_size);
                        }
                    }

                    if ocr_enabled && matches!(book_format, BookFormat::PDF) {
                        if let Some(file_path) = &book.metadata.file_path {
                            let ocr_result = ocr_pdf_scan(
                                file_path,
                                ocr_language.clone(),
                                ocr_min_text_len,
                                ocr_force,
                                ocr_max_pages,
                                ctx._config.storage.books_path.join(".ocr-cache"),
                                verbose,
                            )
                            .await;

                            if let Err(err) = ocr_result {
                                println!("    OCR: failed ({})", err);
                            }
                        }
                    }

                    imported += 1;
                }
                Err(e) => {
                    if e.to_string().contains("already exists") {
                        println!("○ {} - Already in library", suggested_title);
                        skipped += 1;
                    } else {
                        println!("✗ {} - Failed: {}", suggested_title, e);
                        if verbose {
                            eprintln!("    Error details: {:?}", e);
                        }
                        failed += 1;
                    }
                }
            }
        }

        println!("\nImport Summary:");
        println!("  Successfully imported: {}/{}", imported, total_books);
        if skipped > 0 {
            println!("  Skipped (already exists): {}", skipped);
        }
        if failed > 0 {
            println!("  Failed: {}", failed);
        }
    }

    /// Handle the 'watch' subcommand to monitor directory for new books
    async fn handle_watch(ctx: AppContext, _matches: &ArgMatches) {
        let books_dir = ctx._config.storage.books_path.clone();

        if !books_dir.exists() {
            eprintln!("Error: Books directory not found: {}", books_dir.display());
            eprintln!("Creating directory...");
            if let Err(e) = std::fs::create_dir_all(&books_dir) {
                eprintln!("Failed to create directory: {}", e);
                return;
            }
        }

        println!("Watching {} for new book files...", books_dir.display());
        println!("Press Ctrl+C to stop.\n");

        // Create channel for import reports
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();

        // Start the watcher
        let watcher =
            match BookWatcher::start(books_dir.clone(), Arc::clone(&ctx.book_service), Some(tx)) {
                Ok(w) => w,
                Err(e) => {
                    eprintln!("Failed to start watcher: {}", e);
                    return;
                }
            };

        // Process import reports
        while let Some(report) = rx.recv().await {
            let timestamp = chrono::Local::now().format("%H:%M:%S");

            if report.success {
                println!("[{}] ✓ Imported: {}", timestamp, report.message);
                if let Some(book_id) = report.book_id {
                    println!("    Book ID: {}", book_id);
                }
            } else {
                println!("[{}] ✗ {}", timestamp, report.message);
                println!("    File: {}", report.file_path.display());
            }
        }

        // Keep watcher alive until Ctrl+C
        drop(watcher);
    }

    /// Handle the 'dedup' subcommand to remove duplicate book entries.
    async fn handle_dedup(ctx: AppContext, matches: &ArgMatches) {
        let dry_run = matches.get_flag("dry-run");
        let books_path = ctx._config.storage.books_path.clone();

        let all_books = match ctx.book_service.list_books(books::services::book::ListBooksOptions::default()).await {
            Ok(b) => b,
            Err(e) => { eprintln!("Failed to load books: {}", e); return; }
        };

        // Group by title
        let mut groups: std::collections::HashMap<String, Vec<_>> = std::collections::HashMap::new();
        for book in &all_books {
            groups.entry(book.title.clone()).or_default().push(book);
        }

        let mut removed = 0usize;
        let mut kept = 0usize;

        for (title, mut entries) in groups {
            if entries.len() <= 1 {
                kept += 1;
                continue;
            }

            // Score each entry: prefer one whose file_path exists on disk (after resolving -N suffix)
            let score = |book: &&books::domain::book::Book| -> i32 {
                if let Some(p) = &book.metadata.file_path {
                    if p.exists() { return 2; }
                    let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
                    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
                    let clean_stem = strip_numeric_suffix_static(stem).unwrap_or(stem);
                    let candidate = books_path.join(format!("{}.{}", clean_stem, ext));
                    if candidate.exists() { return 1; }
                }
                0
            };

            entries.sort_by(|a, b| score(b).cmp(&score(a)));
            let keep = entries[0];
            let to_remove = &entries[1..];

            if dry_run {
                println!("[DRY RUN] Keep:   '{}' (id={})", title, keep.id);
                for book in to_remove {
                    println!("[DRY RUN] Remove: '{}' (id={}, path={:?})", title, book.id, book.metadata.file_path);
                }
            } else {
                for book in to_remove {
                    if let Err(e) = ctx.book_service.delete_book(book.id, false).await {
                        eprintln!("Failed to delete {} ({}): {}", title, book.id, e);
                    } else {
                        removed += 1;
                    }
                }
                kept += 1;
            }
        }

        if dry_run {
            println!("\nDry run complete. Use without --dry-run to apply changes.");
        } else {
            println!("Dedup complete: kept {}, removed {} duplicates.", kept, removed);
        }
    }
}

#[cfg(feature = "pdf-reader")]
async fn ocr_pdf_scan(
    file_path: &PathBuf,
    ocr_language: String,
    ocr_min_text_len: usize,
    ocr_force: bool,
    ocr_max_pages: Option<usize>,
    ocr_cache_dir: PathBuf,
    verbose: bool,
) -> Result<(), String> {
    if !cfg!(feature = "ocr-tesseract") {
        return Err(
            "OCR support not enabled. Rebuild CLI with --features ocr-tesseract.".to_string(),
        );
    }

    let mut options = PdfReaderOptions::default();
    options.ocr_enabled = true;
    options.ocr_languages = ocr_language;
    options.ocr_min_text_len = if ocr_force {
        usize::MAX
    } else {
        ocr_min_text_len
    };
    options.ocr_cache_dir = ocr_cache_dir;

    let reader = PdfReader::new_with_options(file_path.clone(), options)
        .map_err(|e| format!("Failed to create PDF reader: {}", e))?;

    let total_pages = reader
        .get_view("pages")
        .await
        .map_err(|e| format!("Failed to read PDF pages: {}", e))?
        .items
        .len();

    let page_limit = ocr_max_pages.unwrap_or(total_pages);
    let mut processed = 0usize;
    for page in 1..=total_pages {
        if processed >= page_limit {
            break;
        }
        let locator = Locator::new("page", page.to_string());
        if let Err(err) = reader.open(&locator).await {
            return Err(format!("OCR failed on page {}: {}", page, err));
        }
        processed += 1;
        if verbose {
            println!("    OCR: page {} done", page);
        }
    }

    if verbose {
        println!("    OCR: cached {} page(s)", processed);
    } else {
        println!("    OCR: cached {} page(s)", processed);
    }
    Ok(())
}

#[cfg(not(feature = "pdf-reader"))]
async fn ocr_pdf_scan(
    _file_path: &PathBuf,
    _ocr_language: String,
    _ocr_min_text_len: usize,
    _ocr_force: bool,
    _ocr_max_pages: Option<usize>,
    _ocr_cache_dir: PathBuf,
    _verbose: bool,
) -> Result<(), String> {
    Err("PDF reader not enabled. Rebuild CLI with --features pdf-reader (and ocr-tesseract if needed).".to_string())
}

fn strip_numeric_suffix_static(stem: &str) -> Option<&str> {
    let bytes = stem.as_bytes();
    let dash = bytes.iter().rposition(|&b| b == b'-')?;
    let suffix = &stem[dash + 1..];
    if !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit()) {
        Some(&stem[..dash])
    } else {
        None
    }
}

#[async_trait::async_trait]
impl AppCommand for Books {
    fn command() -> Command {
        Command::new("books")
            .about("Manage your book library")
            .subcommand_required(true)
            .arg_required_else_help(true)
            .subcommand(
                Command::new("add")
                    .about("Import a book into your library")
                    .arg(
                        clap::arg!(<file> "Path to the book file")
                            .value_parser(clap::value_parser!(String)),
                    )
                    .arg(
                        clap::arg!(-t --title <TITLE> "Override book title")
                            .required(false),
                    )
                    .arg(
                        clap::arg!(-a --author <AUTHOR> "Override author name")
                            .required(false),
                    )
                    .arg(
                        clap::arg!(--isbn <ISBN> "Book ISBN")
                            .required(false),
                    )
                    .arg(
                        clap::arg!(-p --publisher <PUBLISHER> "Publisher name")
                            .required(false),
                    )
                    .arg(
                        clap::arg!(--tags <TAGS> "Comma-separated tags")
                            .value_delimiter(',')
                            .required(false),
                    ),
            )
            .subcommand(
                Command::new("list")
                    .about("List all books in your library")
                    .arg(
                        clap::arg!(--tag <TAG> "Filter by tag")
                            .required(false),
                    )
                    .arg(
                        clap::arg!(--"recently-added" "Show recently added books")
                            .required(false)
                            .action(clap::ArgAction::SetTrue),
                    )
                    .arg(
                        clap::arg!(-v --verbose "Show detailed information")
                            .required(false)
                            .action(clap::ArgAction::SetTrue),
                    ),
            )
            .subcommand(
                Command::new("scan")
                    .about("Scan and import books from a directory")
                    .arg(
                        clap::arg!(--dir <DIRECTORY> "Directory to scan (defaults to configured books directory)")
                            .required(false)
                            .value_parser(clap::value_parser!(String)),
                    )
                    .arg(
                        clap::arg!(-r --recursive "Scan subdirectories recursively")
                            .required(false)
                            .action(clap::ArgAction::SetTrue),
                    )
                    .arg(
                        clap::arg!(--ocr "Run OCR for scanned PDF files")
                            .required(false)
                            .action(clap::ArgAction::SetTrue),
                    )
                    .arg(
                        clap::arg!(--"ocr-lang" <LANG> "OCR language(s), e.g. 'eng' or 'eng+spa'")
                            .required(false)
                            .value_parser(clap::value_parser!(String)),
                    )
                    .arg(
                        clap::arg!(--"ocr-min-text" <N> "Minimum embedded text length before OCR runs")
                            .required(false)
                            .value_parser(clap::value_parser!(String)),
                    )
                    .arg(
                        clap::arg!(--"ocr-force" "Force OCR even if embedded text exists")
                            .required(false)
                            .action(clap::ArgAction::SetTrue),
                    )
                    .arg(
                        clap::arg!(--"ocr-max-pages" <N> "Limit OCR to first N pages")
                            .required(false)
                            .value_parser(clap::value_parser!(String)),
                    )
                    .arg(
                        clap::arg!(-v --verbose "Show detailed output for each book")
                            .required(false)
                            .action(clap::ArgAction::SetTrue),
                    ),
            )
            .subcommand(
                Command::new("watch")
                    .about("Watch directory for new books and auto-import them")
            )
            .subcommand(
                Command::new("dedup")
                    .about("Remove duplicate book entries from the library, keeping the one whose file exists on disk")
                    .arg(
                        clap::arg!(--"dry-run" "Show what would be removed without deleting")
                            .required(false)
                            .action(clap::ArgAction::SetTrue),
                    ),
            )
    }

    async fn handle(ctx: AppContext, matches: &ArgMatches) {
        match matches.subcommand() {
            Some(("add", sub_matches)) => Self::handle_add(ctx, sub_matches).await,
            Some(("list", sub_matches)) => Self::handle_list(ctx, sub_matches).await,
            Some(("scan", sub_matches)) => Self::handle_scan(ctx, sub_matches).await,
            Some(("watch", sub_matches)) => Self::handle_watch(ctx, sub_matches).await,
            Some(("dedup", sub_matches)) => Self::handle_dedup(ctx, sub_matches).await,
            _ => {
                println!("No valid subcommand provided");
            }
        }
    }
}

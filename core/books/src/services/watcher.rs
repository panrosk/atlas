use anyhow::{Context, Result};
use notify::{
    Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher as NotifyWatcher,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::sleep;

use super::book::{BookService, CreateBookInput};
use super::discovery::BookDiscovery;
use crate::domain::book::SourceType;
use crate::repository::{BookRepository, FileRepository};

/// Report of a book import attempt
#[derive(Debug, Clone)]
pub struct ImportReport {
    pub file_path: PathBuf,
    pub success: bool,
    pub message: String,
    pub book_id: Option<uuid::Uuid>,
}

/// File watcher for automatic book imports
pub struct BookWatcher {
    _watcher: RecommendedWatcher,
    books_dir: PathBuf,
}

impl BookWatcher {
    /// Start watching a directory for new books
    ///
    /// # Arguments
    /// * `books_dir` - Directory to watch
    /// * `book_service` - Service to use for importing books
    /// * `report_tx` - Optional channel to send import reports
    ///
    /// # Returns
    /// A BookWatcher instance that continues watching until dropped
    pub fn start<R, F>(
        books_dir: PathBuf,
        book_service: Arc<BookService<R, F>>,
        report_tx: Option<mpsc::UnboundedSender<ImportReport>>,
    ) -> Result<Self>
    where
        R: BookRepository + Send + Sync + 'static,
        F: FileRepository + Send + Sync + 'static,
    {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let books_dir_clone = books_dir.clone();

        // Create the file system watcher
        let mut watcher = RecommendedWatcher::new(
            move |res: notify::Result<Event>| {
                if let Ok(event) = res {
                    let _ = tx.send(event);
                }
            },
            Config::default(),
        )?;

        // Start watching the books directory
        watcher
            .watch(&books_dir, RecursiveMode::Recursive)
            .context("Failed to start watching directory")?;

        // Spawn a task to process file system events
        tokio::spawn(async move {
            let discovery = BookDiscovery::new();
            let mut pending_files: std::collections::HashMap<PathBuf, tokio::time::Instant> =
                std::collections::HashMap::new();

            loop {
                tokio::select! {
                    // Process file system events
                    Some(event) = rx.recv() => {
                        if let Err(e) = Self::handle_event(
                            event,
                            &books_dir_clone,
                            &discovery,
                            &mut pending_files,
                        ).await {
                            eprintln!("Error handling file event: {}", e);
                        }
                    }

                    // Check pending files (debouncing - wait for file to finish copying)
                    _ = sleep(Duration::from_secs(2)) => {
                        let now = tokio::time::Instant::now();
                        let ready_files: Vec<PathBuf> = pending_files
                            .iter()
                            .filter(|(_, timestamp)| now.duration_since(**timestamp) > Duration::from_secs(3))
                            .map(|(path, _)| path.clone())
                            .collect();

                        for file_path in ready_files {
                            pending_files.remove(&file_path);

                            // Import the book
                            let report = Self::import_book(
                                &file_path,
                                &book_service,
                                &discovery,
                            ).await;

                            // Send report if channel is available
                            if let Some(ref tx) = report_tx {
                                let _ = tx.send(report);
                            }
                        }
                    }
                }
            }
        });

        Ok(Self {
            _watcher: watcher,
            books_dir,
        })
    }

    /// Handle a file system event
    async fn handle_event(
        event: Event,
        books_dir: &Path,
        discovery: &BookDiscovery,
        pending_files: &mut std::collections::HashMap<PathBuf, tokio::time::Instant>,
    ) -> Result<()> {
        match event.kind {
            EventKind::Create(_) | EventKind::Modify(_) => {
                for path in event.paths {
                    // Only process files, not directories
                    if !path.is_file() {
                        continue;
                    }

                    // Only process files in the books directory
                    if !path.starts_with(books_dir) {
                        continue;
                    }

                    // Check if it's a supported format
                    if discovery.is_supported_format(&path) {
                        // Add to pending files for debouncing
                        pending_files.insert(path, tokio::time::Instant::now());
                    }
                }
            }
            _ => {}
        }

        Ok(())
    }

    /// Import a single book file
    async fn import_book<R, F>(
        file_path: &Path,
        book_service: &BookService<R, F>,
        discovery: &BookDiscovery,
    ) -> ImportReport
    where
        R: BookRepository,
        F: FileRepository,
    {
        // Check if file still exists (might have been deleted)
        if !file_path.exists() {
            return ImportReport {
                file_path: file_path.to_path_buf(),
                success: false,
                message: "File no longer exists".to_string(),
                book_id: None,
            };
        }

        // Process the file to extract metadata
        let discovered = match discovery.process_file(file_path).await {
            Ok(d) => d,
            Err(e) => {
                return ImportReport {
                    file_path: file_path.to_path_buf(),
                    success: false,
                    message: format!("Failed to process file: {}", e),
                    book_id: None,
                };
            }
        };

        // Create book input
        let input = CreateBookInput {
            title: discovered.suggested_title,
            author: discovered.suggested_author,
            isbn: discovered.suggested_isbn,
            source_type: SourceType::Import("file-watcher".to_string()),
            format: discovered.format,
            metadata: discovered.metadata,
            collections: vec![],
            tags: vec!["auto-imported".to_string()],
            source_file_path: Some(file_path.to_path_buf()),
        };

        // Import the book
        match book_service.create_book(input).await {
            Ok(book) => ImportReport {
                file_path: file_path.to_path_buf(),
                success: true,
                message: format!("Successfully imported: {}", book.title),
                book_id: Some(book.id),
            },
            Err(e) => {
                // Check if it's a duplicate error
                let message = if e.to_string().contains("already exists") {
                    format!("Book already exists (duplicate): {}", e)
                } else {
                    format!("Failed to import: {}", e)
                };

                ImportReport {
                    file_path: file_path.to_path_buf(),
                    success: false,
                    message,
                    book_id: None,
                }
            }
        }
    }

    /// Get the directory being watched
    pub fn books_dir(&self) -> &Path {
        &self.books_dir
    }
}

// BookWatcher will automatically stop watching when dropped
impl Drop for BookWatcher {
    fn drop(&mut self) {
        // The watcher is automatically stopped when dropped
    }
}

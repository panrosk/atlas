use anyhow::{Context, Result, anyhow};
use chrono::Utc;
use std::path::PathBuf;
use uuid::Uuid;

use abf::container::{create_abf_from_content, open_abf};
use crate::converters::epub::convert_epub_to_abf_content;
use crate::domain::book::{Book, BookFormat, BookId, BookMetadata, ReadStatus, ReadingProgress};
use crate::repository::{BookRepository, FileRepository};

#[derive(Debug, Clone)]
pub struct CreateBookInput {
    pub title: String,
    pub author: Option<String>,
    pub isbn: Option<String>,
    pub source_type: crate::domain::book::SourceType,
    pub format: BookFormat,
    pub metadata: BookMetadata,
    pub collections: Vec<Uuid>,
    pub tags: Vec<String>,
    /// Optional path to source file to import into Atlas
    pub source_file_path: Option<PathBuf>,
}

/// Input for updating a book
#[derive(Debug, Clone, Default)]
pub struct UpdateBookInput {
    pub title: Option<String>,
    pub author: Option<String>,
    pub isbn: Option<String>,
    pub metadata: Option<BookMetadata>,
    pub tags: Option<Vec<String>>,
    pub read_status: Option<ReadStatus>,
    pub progress: Option<ReadingProgress>,
}

/// Options for listing books
#[derive(Debug, Clone, Default)]
pub struct ListBooksOptions {
    pub status: Option<ReadStatus>,
    pub collection_id: Option<Uuid>,
    pub tag: Option<String>,
    pub limit: Option<usize>,
    pub recently_added: bool,
    pub recently_finished: bool,
    pub currently_reading: bool,
    pub uncategorized: bool,
}

/// Statistics about the library
#[derive(Debug, Clone)]
pub struct LibraryStats {
    pub total_books: i64,
    pub books_to_read: i64,
    pub books_reading: i64,
    pub books_finished: i64,
    pub books_abandoned: i64,
    pub books_reference: i64,
    pub total_tags: usize,
    pub uncategorized_books: usize,
}

/// Service for managing books
///
/// Provides high-level business logic for book operations,
/// including validation, event emission, and orchestration
/// of repository calls.
pub struct BookService<R: BookRepository, F: FileRepository> {
    repository: R,
    file_repository: F,
}

impl<R: BookRepository, F: FileRepository> BookService<R, F> {
    /// Create a new BookService with the given repositories
    ///
    /// # Arguments
    ///
    /// * `repository` - Book database repository
    /// * `file_repository` - File storage repository
    pub fn new(repository: R, file_repository: F) -> Self {
        Self {
            repository,
            file_repository,
        }
    }

    // ========================================================================
    // EPUB to ABF Conversion
    // ========================================================================

    /// Convert an EPUB file to ABF format (as working copy or permanent)
    ///
    /// Two modes:
    /// - `as_working_copy = true`: Keeps original EPUB, creates ABF in cache
    /// - `as_working_copy = false`: Converts and saves as ABF permanently
    ///
    /// Returns (abf_path, enhanced_metadata_from_epub)
    async fn convert_epub_to_abf(
        &self,
        epub_path: &PathBuf,
        title: &str,
        existing_metadata: BookMetadata,
        as_working_copy: bool,
    ) -> Result<(PathBuf, BookMetadata)> {
        // Determine where to save based on mode
        let abf_dir = if as_working_copy {
            self.file_repository.books_dir().join(".abf-cache")
        } else {
            self.file_repository.books_dir().to_path_buf()
        };

        std::fs::create_dir_all(&abf_dir).context("Failed to create ABF directory")?;

        let stem = epub_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("book");
        let abf_dest = abf_dir.join(format!("{}.abf", stem));
        let content = convert_epub_to_abf_content(epub_path).context("Failed to convert EPUB to ABF content")?;
        let abf_path = create_abf_from_content(content, &abf_dest).context("Failed to write ABF")?;

        // Enhance metadata from the manifest written
        let mut enhanced_metadata = existing_metadata;
        if let Ok(handle) = open_abf(&abf_path) {
            let manifest = handle.read_manifest();
            if enhanced_metadata.language.is_none() {
                enhanced_metadata.language = Some(manifest.book.language.clone());
            }
            if enhanced_metadata.description.is_none() {
                enhanced_metadata.description = manifest.book.description.clone();
            }
        }

        enhanced_metadata.abf_package_path = Some(abf_path.clone());
        let _ = title; // title comes from user input, not overridden here

        Ok((abf_path, enhanced_metadata))
    }

    // ========================================================================
    // CRUD Operations
    // ========================================================================

    /// Create a new book in the library
    ///
    /// # Arguments
    /// * `input` - Book creation data
    ///
    /// # Returns
    /// * `Result<Book>` - The created book with generated ID and timestamps
    pub async fn create_book(&self, input: CreateBookInput) -> Result<Book> {
        // Validate input
        self.validate_create_input(&input)?;

        // Check for duplicates if ISBN is provided
        if let Some(isbn) = &input.isbn {
            if let Some(existing) = self.repository.get_by_isbn(isbn).await? {
                return Err(anyhow!(
                    "Book with ISBN {} already exists (ID: {})",
                    isbn,
                    existing.id
                ));
            }
        }

        // Create book entity
        let now = Utc::now();
        let mut book = Book {
            id: Uuid::new_v4(),
            title: input.title.clone(),
            author: input.author,
            isbn: input.isbn,
            source_type: input.source_type,
            format: input.format.clone(),
            metadata: input.metadata,
            collections: input.collections,
            tags: input.tags,
            read_status: ReadStatus::ToRead,
            progress: None,
            device_ids: vec![],
            added_date: now,
            modified_date: now,
            started_date: None,
            finished_date: None,
        };

        // Handle file import if source_file_path is provided
        if let Some(source_path) = &input.source_file_path {
            // Calculate hash first
            let hash = crate::utils::file::calculate_file_hash(source_path)
                .context("Failed to calculate file hash")?;

            // Check if book with this hash already exists in database (fast indexed lookup)
            if let Some(existing_book) = self.repository.get_by_file_hash(&hash).await? {
                // File already imported - reuse the existing paths
                book.metadata.file_path = existing_book.metadata.file_path;
                book.metadata.file_hash = Some(hash);
                book.metadata.file_size = existing_book.metadata.file_size;
                book.metadata.abf_package_path = existing_book.metadata.abf_package_path;
            } else {
                match input.format {
                    BookFormat::ABF => {
                        // Direct ABF import: save ABF file, both paths point to same location
                        let (dest_path, file_hash, size) = self
                            .file_repository
                            .save_book_file(source_path, &input.title, &input.format)
                            .await
                            .context("Failed to save ABF file to Atlas directory")?;

                        book.metadata.file_path = Some(dest_path.clone());
                        book.metadata.abf_package_path = Some(dest_path);
                        book.metadata.file_hash = Some(file_hash);
                        book.metadata.file_size = Some(size);
                    }
                    BookFormat::EPUB => {
                        // EPUB import: keep original EPUB + generate ABF working copy
                        let (dest_path, file_hash, size) = self
                            .file_repository
                            .save_book_file(source_path, &input.title, &input.format)
                            .await
                            .context("Failed to save EPUB file to Atlas directory")?;

                        book.metadata.file_path = Some(dest_path.clone());
                        book.metadata.file_hash = Some(file_hash);
                        book.metadata.file_size = Some(size);

                        // Generate ABF working copy from the imported EPUB
                        let (abf_path, enhanced_metadata) = self
                            .convert_epub_to_abf(
                                &dest_path,
                                &input.title,
                                book.metadata.clone(),
                                true, // as_working_copy = true
                            )
                            .await?;

                        // Apply enhanced metadata (publisher, language, description from EPUB)
                        book.metadata = enhanced_metadata;
                        book.metadata.abf_package_path = Some(abf_path);
                        // Restore file info since convert_epub_to_abf doesn't preserve it
                        book.metadata.file_path = Some(dest_path);
                        book.metadata.file_hash = Some(hash);
                        book.metadata.file_size = Some(size);
                    }
                    _ => {
                        // Other formats: just copy the file, no ABF conversion
                        let (dest_path, file_hash, size) = self
                            .file_repository
                            .save_book_file(source_path, &input.title, &input.format)
                            .await
                            .context("Failed to save book file to Atlas directory")?;

                        book.metadata.file_path = Some(dest_path);
                        book.metadata.file_hash = Some(file_hash);
                        book.metadata.file_size = Some(size);
                    }
                }
            }
        }

        // Persist to repository
        self.repository.create(book.clone()).await?;

        // TODO: Emit BookCreated event

        Ok(book)
    }

    /// Get a book by ID
    pub async fn get_book(&self, id: BookId) -> Result<Option<Book>> {
        self.repository.get(id).await
    }

    /// Get a book by ID or return an error if not found
    pub async fn get_book_or_fail(&self, id: BookId) -> Result<Book> {
        self.repository
            .get(id)
            .await?
            .ok_or_else(|| anyhow!("Book not found: {}", id))
    }

    /// Update a book
    ///
    /// # Arguments
    /// * `id` - Book ID
    /// * `input` - Fields to update (only non-None fields are updated)
    ///
    /// # Returns
    /// * `Result<Book>` - The updated book
    pub async fn update_book(&self, id: BookId, input: UpdateBookInput) -> Result<Book> {
        // Get existing book
        let mut book = self.get_book_or_fail(id).await?;

        // Apply updates
        if let Some(title) = input.title {
            book.title = title;
        }
        if let Some(author) = input.author {
            book.author = Some(author);
        }
        if let Some(isbn) = input.isbn {
            // Check for duplicate ISBN
            if let Some(existing) = self.repository.get_by_isbn(&isbn).await? {
                if existing.id != id {
                    return Err(anyhow!(
                        "ISBN {} is already used by book {}",
                        isbn,
                        existing.id
                    ));
                }
            }
            book.isbn = Some(isbn);
        }
        if let Some(metadata) = input.metadata {
            book.metadata = metadata;
        }
        if let Some(tags) = input.tags {
            book.tags = tags;
        }
        if let Some(read_status) = input.read_status {
            book.read_status = read_status.clone();

            // Update timestamps based on status change
            match read_status {
                ReadStatus::Reading => {
                    if book.started_date.is_none() {
                        book.started_date = Some(Utc::now());
                    }
                }
                ReadStatus::Finished | ReadStatus::Abandoned => {
                    if book.finished_date.is_none() {
                        book.finished_date = Some(Utc::now());
                    }
                }
                _ => {}
            }
        }
        if let Some(progress) = input.progress {
            book.progress = Some(progress);
        }

        // Update modified timestamp
        book.modified_date = Utc::now();

        // Persist changes
        self.repository.update(id, book.clone()).await?;

        // TODO: Emit BookUpdated event

        Ok(book)
    }

    /// Delete a book
    ///
    /// # Arguments
    /// * `id` - Book ID
    /// * `delete_file` - Whether to delete the associated file (if any)
    ///
    /// # Returns
    /// * `Result<()>`
    pub async fn delete_book(&self, id: BookId, delete_file: bool) -> Result<()> {
        // Get book to check if file exists
        let book = self.get_book_or_fail(id).await?;

        // Delete file if requested
        if delete_file {
            if let Some(file_path) = &book.metadata.file_path {
                if file_path.exists() {
                    std::fs::remove_file(file_path).context("Failed to delete book file")?;
                }
            }
        }

        // Delete from repository (cascades to relationships)
        self.repository.delete(id).await?;

        // TODO: Emit BookDeleted event

        Ok(())
    }

    // ========================================================================
    // Query Operations
    // ========================================================================

    /// List books with various filter options
    pub async fn list_books(&self, options: ListBooksOptions) -> Result<Vec<Book>> {
        // Handle uncategorized books
        if options.uncategorized {
            return self.list_uncategorized().await;
        }

        // Handle specific query types
        if options.currently_reading {
            return self.repository.list_currently_reading().await;
        }

        if options.recently_added {
            let limit = options.limit.unwrap_or(10);
            return self.repository.list_recently_added(limit).await;
        }

        if options.recently_finished {
            let limit = options.limit.unwrap_or(10);
            return self.repository.list_recently_finished(limit).await;
        }

        // Handle filtered queries
        if let Some(status) = options.status {
            return self.repository.list_by_status(status).await;
        }

        if let Some(collection_id) = options.collection_id {
            return self.repository.list_by_collection(collection_id).await;
        }

        if let Some(tag) = options.tag {
            return self.repository.list_by_tag(&tag).await;
        }

        // Default: list all books
        self.repository.list_all().await
    }

    /// List books that are not in any collection
    pub async fn list_uncategorized(&self) -> Result<Vec<Book>> {
        let all_books = self.repository.list_all().await?;
        Ok(all_books
            .into_iter()
            .filter(|book| book.collections.is_empty())
            .collect())
    }

    /// Search for books by title or author
    pub async fn search_books(&self, query: &str) -> Result<Vec<Book>> {
        if query.trim().is_empty() {
            return Err(anyhow!("Search query cannot be empty"));
        }

        self.repository.search(query).await
    }

    /// Find a book by ISBN
    pub async fn find_by_isbn(&self, isbn: &str) -> Result<Option<Book>> {
        self.repository.get_by_isbn(isbn).await
    }

    // ========================================================================
    // Reading Progress Operations
    // ========================================================================

    /// Update reading progress for a book
    pub async fn update_progress(&self, book_id: BookId, progress: ReadingProgress) -> Result<()> {
        // Verify book exists
        self.get_book_or_fail(book_id).await?;

        // Validate progress
        if progress.progress_percent < 0.0 || progress.progress_percent > 100.0 {
            return Err(anyhow!(
                "Progress percentage must be between 0.0 and 100.0, got {}",
                progress.progress_percent
            ));
        }

        self.repository.update_progress(book_id, progress).await?;

        // TODO: Emit ProgressUpdated event

        Ok(())
    }

    /// Update read status for a book
    pub async fn update_status(&self, book_id: BookId, status: ReadStatus) -> Result<()> {
        // Verify book exists
        let mut book = self.get_book_or_fail(book_id).await?;

        // Update status and timestamps
        book.read_status = status.clone();
        match status {
            ReadStatus::Reading => {
                if book.started_date.is_none() {
                    book.started_date = Some(Utc::now());
                }
            }
            ReadStatus::Finished | ReadStatus::Abandoned => {
                if book.finished_date.is_none() {
                    book.finished_date = Some(Utc::now());
                }
            }
            _ => {}
        }

        book.modified_date = Utc::now();

        // Persist changes
        self.repository.update(book_id, book).await?;

        // TODO: Emit StatusChanged event

        Ok(())
    }

    /// Start reading a book (sets status to Reading and records start date)
    pub async fn start_reading(&self, book_id: BookId) -> Result<()> {
        self.update_status(book_id, ReadStatus::Reading).await
    }

    /// Mark a book as finished
    pub async fn finish_reading(&self, book_id: BookId) -> Result<()> {
        self.update_status(book_id, ReadStatus::Finished).await
    }

    // ========================================================================
    // Tag Operations
    // ========================================================================

    /// Add a tag to a book
    pub async fn add_tag(&self, book_id: BookId, tag: String) -> Result<()> {
        // Verify book exists
        self.get_book_or_fail(book_id).await?;

        // Validate tag
        let tag = tag.trim().to_string();
        if tag.is_empty() {
            return Err(anyhow!("Tag cannot be empty"));
        }

        self.repository.add_tag(book_id, tag).await?;

        // TODO: Emit TagAdded event

        Ok(())
    }

    /// Remove a tag from a book
    pub async fn remove_tag(&self, book_id: BookId, tag: String) -> Result<()> {
        // Verify book exists
        self.get_book_or_fail(book_id).await?;

        self.repository.remove_tag(book_id, tag).await?;

        // TODO: Emit TagRemoved event

        Ok(())
    }

    /// Get all unique tags in the library
    pub async fn list_all_tags(&self) -> Result<Vec<String>> {
        self.repository.list_all_tags().await
    }

    // ========================================================================
    // Statistics
    // ========================================================================

    /// Get library statistics
    pub async fn get_library_stats(&self) -> Result<LibraryStats> {
        let total_books = self.repository.count_total().await?;
        let books_to_read = self.repository.count_by_status(ReadStatus::ToRead).await?;
        let books_reading = self.repository.count_by_status(ReadStatus::Reading).await?;
        let books_finished = self
            .repository
            .count_by_status(ReadStatus::Finished)
            .await?;
        let books_abandoned = self
            .repository
            .count_by_status(ReadStatus::Abandoned)
            .await?;
        let books_reference = self
            .repository
            .count_by_status(ReadStatus::Reference)
            .await?;

        let tags = self.repository.list_all_tags().await?;
        let total_tags = tags.len();

        let uncategorized = self.list_uncategorized().await?;
        let uncategorized_books = uncategorized.len();

        Ok(LibraryStats {
            total_books,
            books_to_read,
            books_reading,
            books_finished,
            books_abandoned,
            books_reference,
            total_tags,
            uncategorized_books,
        })
    }

    // ========================================================================
    // Book Discovery and Import
    // ========================================================================

    /// Scan a directory and import all discovered books
    ///
    /// # Arguments
    /// * `dir_path` - Directory to scan for book files
    /// * `recursive` - Whether to scan subdirectories recursively
    ///
    /// # Returns
    /// Vector of import reports (success/failure for each book)
    pub async fn scan_and_import(
        &self,
        dir_path: &std::path::Path,
        recursive: bool,
    ) -> Result<Vec<super::watcher::ImportReport>> {
        use super::discovery::BookDiscovery;
        use crate::domain::book::SourceType;

        let discovery = BookDiscovery::new();
        let discovered_books = discovery.scan_directory(dir_path, recursive).await?;

        let mut reports = Vec::new();

        for discovered in discovered_books {
            let input = CreateBookInput {
                title: discovered.suggested_title.clone(),
                author: discovered.suggested_author.clone(),
                isbn: discovered.suggested_isbn.clone(),
                source_type: SourceType::Import("directory-scan".to_string()),
                format: discovered.format,
                metadata: discovered.metadata,
                collections: vec![],
                tags: vec!["imported".to_string()],
                source_file_path: Some(discovered.file_path.clone()),
            };

            let report = match self.create_book(input).await {
                Ok(book) => super::watcher::ImportReport {
                    file_path: discovered.file_path,
                    success: true,
                    message: format!("Successfully imported: {}", book.title),
                    book_id: Some(book.id),
                },
                Err(e) => {
                    let message = if e.to_string().contains("already exists") {
                        format!("Book already exists (duplicate): {}", e)
                    } else {
                        format!("Failed to import: {}", e)
                    };

                    super::watcher::ImportReport {
                        file_path: discovered.file_path,
                        success: false,
                        message,
                        book_id: None,
                    }
                }
            };

            reports.push(report);
        }

        Ok(reports)
    }

    /// Get the books directory path from the file repository
    pub fn books_dir(&self) -> &std::path::Path {
        self.file_repository.books_dir()
    }

    // ========================================================================
    // Validation Helpers
    // ========================================================================

    fn validate_create_input(&self, input: &CreateBookInput) -> Result<()> {
        if input.title.trim().is_empty() {
            return Err(anyhow!("Book title cannot be empty"));
        }

        // Validate ISBN format if provided
        if let Some(isbn) = &input.isbn {
            self.validate_isbn(isbn)?;
        }

        Ok(())
    }

    fn validate_isbn(&self, isbn: &str) -> Result<()> {
        let cleaned = isbn.replace(['-', ' '], "");

        // ISBN-10 or ISBN-13
        if cleaned.len() != 10 && cleaned.len() != 13 {
            return Err(anyhow!(
                "ISBN must be 10 or 13 digits (got {} after removing dashes)",
                cleaned.len()
            ));
        }

        // Check all characters are digits (except last char of ISBN-10 can be X)
        for (i, ch) in cleaned.chars().enumerate() {
            if cleaned.len() == 10 && i == 9 && ch == 'X' {
                continue; // ISBN-10 check digit can be X
            }
            if !ch.is_ascii_digit() {
                return Err(anyhow!("ISBN contains invalid character: {}", ch));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::book::SourceType;
    use crate::repository::create_in_memory_database;
    use crate::repository::{BookSqlite, LocalFileStorage};
    use tempfile::TempDir;

    async fn setup_service() -> (BookService<BookSqlite, LocalFileStorage>, TempDir) {
        let pool = create_in_memory_database()
            .await
            .expect("Failed to create in-memory database");
        let repo = BookSqlite::new(pool);

        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let file_repo = LocalFileStorage::new(temp_dir.path().to_path_buf());

        (BookService::new(repo, file_repo), temp_dir)
    }

    fn create_test_input() -> CreateBookInput {
        CreateBookInput {
            title: "Test Book".to_string(),
            author: Some("Test Author".to_string()),
            isbn: Some("978-0-123456-78-9".to_string()),
            source_type: SourceType::Manual,
            format: BookFormat::EPUB,
            metadata: BookMetadata {
                publisher: Some("Test Publisher".to_string()),
                publication_date: None,
                edition: None,
                language: Some("en".to_string()),
                page_count: Some(200),
                word_count: None,
                description: Some("A test book".to_string()),
                genre: vec!["Fiction".to_string()],
                categories: vec![],
                cover_url: None,
                cover_path: None,
                rating: None,
                review: None,
                notes: None,
                series_name: None,
                series_position: None,
                file_path: None,
                file_size: None,
                file_hash: None,
                abf_package_path: None,
                custom_fields: Default::default(),
            },
            collections: vec![],
            tags: vec!["test".to_string()],
            source_file_path: None,
        }
    }

    #[tokio::test]
    async fn test_create_book() {
        let (service, _temp_dir) = setup_service().await;
        let input = create_test_input();

        let book = service
            .create_book(input)
            .await
            .expect("Failed to create book");

        assert_eq!(book.title, "Test Book");
        assert_eq!(book.author, Some("Test Author".to_string()));
        assert_eq!(book.read_status, ReadStatus::ToRead);
        assert!(book.collections.is_empty()); // No collections by default
    }

    #[tokio::test]
    async fn test_create_duplicate_isbn() {
        let (service, _temp_dir) = setup_service().await;
        let input = create_test_input();

        service
            .create_book(input.clone())
            .await
            .expect("Failed to create first book");

        let result = service.create_book(input).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("already exists"));
    }

    #[tokio::test]
    async fn test_update_book() {
        let (service, _temp_dir) = setup_service().await;
        let input = create_test_input();

        let book = service
            .create_book(input)
            .await
            .expect("Failed to create book");

        let update = UpdateBookInput {
            title: Some("Updated Title".to_string()),
            author: Some("Updated Author".to_string()),
            ..Default::default()
        };

        let updated = service
            .update_book(book.id, update)
            .await
            .expect("Failed to update book");

        assert_eq!(updated.title, "Updated Title");
        assert_eq!(updated.author, Some("Updated Author".to_string()));
    }

    #[tokio::test]
    async fn test_start_reading() {
        let (service, _temp_dir) = setup_service().await;
        let input = create_test_input();

        let book = service
            .create_book(input)
            .await
            .expect("Failed to create book");

        service
            .start_reading(book.id)
            .await
            .expect("Failed to start reading");

        let updated = service
            .get_book(book.id)
            .await
            .expect("Failed to get book")
            .unwrap();
        assert_eq!(updated.read_status, ReadStatus::Reading);
        assert!(updated.started_date.is_some());
    }

    #[tokio::test]
    async fn test_finish_reading() {
        let (service, _temp_dir) = setup_service().await;
        let input = create_test_input();

        let book = service
            .create_book(input)
            .await
            .expect("Failed to create book");

        service
            .finish_reading(book.id)
            .await
            .expect("Failed to finish reading");

        let updated = service
            .get_book(book.id)
            .await
            .expect("Failed to get book")
            .unwrap();
        assert_eq!(updated.read_status, ReadStatus::Finished);
        assert!(updated.finished_date.is_some());
    }

    #[tokio::test]
    async fn test_list_uncategorized() {
        let (service, _temp_dir) = setup_service().await;

        // Create book without collections
        let input = create_test_input();
        service
            .create_book(input)
            .await
            .expect("Failed to create book");

        let uncategorized = service
            .list_uncategorized()
            .await
            .expect("Failed to list uncategorized");
        assert_eq!(uncategorized.len(), 1);
    }

    #[tokio::test]
    async fn test_library_stats() {
        let (service, _temp_dir) = setup_service().await;

        // Create books with different statuses
        let mut input1 = create_test_input();
        input1.title = "Book 1".to_string();
        input1.isbn = Some("978-0-111111-11-1".to_string());
        let _book1 = service
            .create_book(input1)
            .await
            .expect("Failed to create book 1");

        let mut input2 = create_test_input();
        input2.title = "Book 2".to_string();
        input2.isbn = Some("978-0-222222-22-2".to_string());
        let book2 = service
            .create_book(input2)
            .await
            .expect("Failed to create book 2");

        service
            .start_reading(book2.id)
            .await
            .expect("Failed to start reading");

        let stats = service
            .get_library_stats()
            .await
            .expect("Failed to get stats");

        assert_eq!(stats.total_books, 2);
        assert_eq!(stats.books_to_read, 1);
        assert_eq!(stats.books_reading, 1);
        assert_eq!(stats.books_finished, 0);
        assert_eq!(stats.uncategorized_books, 2);
    }

    #[tokio::test]
    async fn test_add_remove_tag() {
        let (service, _temp_dir) = setup_service().await;
        let input = create_test_input();

        let book = service
            .create_book(input)
            .await
            .expect("Failed to create book");

        service
            .add_tag(book.id, "new-tag".to_string())
            .await
            .expect("Failed to add tag");

        let updated = service
            .get_book(book.id)
            .await
            .expect("Failed to get book")
            .unwrap();
        assert!(updated.tags.contains(&"new-tag".to_string()));

        service
            .remove_tag(book.id, "new-tag".to_string())
            .await
            .expect("Failed to remove tag");

        let updated = service
            .get_book(book.id)
            .await
            .expect("Failed to get book")
            .unwrap();
        assert!(!updated.tags.contains(&"new-tag".to_string()));
    }
}

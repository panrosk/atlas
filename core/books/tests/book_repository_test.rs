use books::domain::book::{
    Book, BookFormat, BookMetadata, ReadStatus, ReadingProgress, SourceType,
};
use books::repository::{BookRepository, BookSqlite, create_in_memory_database};
use chrono::Utc;
use std::collections::HashMap;
use uuid::Uuid;

/// Helper function to create a test book
fn create_test_book(title: &str, author: &str) -> Book {
    Book {
        id: Uuid::new_v4(),
        title: title.to_string(),
        author: Some(author.to_string()),
        isbn: Some(format!(
            "978-{}",
            Uuid::new_v4()
                .to_string()
                .replace('-', "")
                .chars()
                .take(10)
                .collect::<String>()
        )),
        source_type: SourceType::Manual,
        format: BookFormat::EPUB,
        metadata: BookMetadata {
            publisher: Some("Test Publisher".to_string()),
            publication_date: None,
            edition: None,
            language: Some("en".to_string()),
            page_count: Some(300),
            word_count: Some(80000),
            description: Some("A test book description".to_string()),
            genre: vec!["Fiction".to_string()],
            categories: vec!["Literature".to_string()],
            cover_url: None,
            cover_path: None,
            rating: Some(4),
            review: None,
            notes: None,
            series_name: None,
            series_position: None,
            file_path: None,
            file_size: None,
            file_hash: None,
            abf_package_path: None,
            custom_fields: HashMap::new(),
        },
        collections: vec![],
        tags: vec!["test".to_string()],
        read_status: ReadStatus::ToRead,
        progress: None,
        device_ids: vec![],
        added_date: Utc::now(),
        modified_date: Utc::now(),
        started_date: None,
        finished_date: None,
    }
}

#[tokio::test]
async fn test_create_and_get_book() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = BookSqlite::new(pool);

    let book = create_test_book("The Test Book", "Test Author");
    let book_id = book.id;

    // Create book
    repo.create(book.clone()).await.unwrap();

    // Get book
    let retrieved = repo.get(book_id).await.unwrap();
    assert!(retrieved.is_some());

    let retrieved_book = retrieved.unwrap();
    assert_eq!(retrieved_book.id, book_id);
    assert_eq!(retrieved_book.title, "The Test Book");
    assert_eq!(retrieved_book.author, Some("Test Author".to_string()));
}

#[tokio::test]
async fn test_update_book() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = BookSqlite::new(pool);

    let mut book = create_test_book("Original Title", "Original Author");
    let book_id = book.id;

    // Create book
    repo.create(book.clone()).await.unwrap();

    // Update book
    book.title = "Updated Title".to_string();
    book.read_status = ReadStatus::Reading;
    repo.update(book_id, book.clone()).await.unwrap();

    // Verify update
    let retrieved = repo.get(book_id).await.unwrap().unwrap();
    assert_eq!(retrieved.title, "Updated Title");
    assert!(matches!(retrieved.read_status, ReadStatus::Reading));
}

#[tokio::test]
async fn test_delete_book() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = BookSqlite::new(pool);

    let book = create_test_book("Book to Delete", "Author");
    let book_id = book.id;

    // Create and verify
    repo.create(book).await.unwrap();
    assert!(repo.get(book_id).await.unwrap().is_some());

    // Delete
    repo.delete(book_id).await.unwrap();

    // Verify deletion
    assert!(repo.get(book_id).await.unwrap().is_none());
}

#[tokio::test]
async fn test_list_all_books() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = BookSqlite::new(pool);

    // Create multiple books
    for i in 1..=5 {
        let book = create_test_book(&format!("Book {}", i), &format!("Author {}", i));
        repo.create(book).await.unwrap();
    }

    // List all
    let books = repo.list_all().await.unwrap();
    assert_eq!(books.len(), 5);
}

#[tokio::test]
async fn test_search_books() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = BookSqlite::new(pool);

    // Create books with different titles and authors
    let book1 = create_test_book("The Great Gatsby", "F. Scott Fitzgerald");
    let book2 = create_test_book("1984", "George Orwell");
    let book3 = create_test_book("The Great Adventure", "John Doe");

    repo.create(book1).await.unwrap();
    repo.create(book2).await.unwrap();
    repo.create(book3).await.unwrap();

    // Search by title
    let results = repo.search("Great").await.unwrap();
    assert_eq!(results.len(), 2); // Should find both "Great" books

    // Search by author
    let results = repo.search("Orwell").await.unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].title, "1984");
}

#[tokio::test]
async fn test_get_by_isbn() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = BookSqlite::new(pool);

    let mut book = create_test_book("ISBN Test Book", "Author");
    let test_isbn = "978-0-123-45678-9".to_string();
    book.isbn = Some(test_isbn.clone());

    repo.create(book).await.unwrap();

    // Find by ISBN
    let found = repo.get_by_isbn(&test_isbn).await.unwrap();
    assert!(found.is_some());
    assert_eq!(found.unwrap().title, "ISBN Test Book");

    // Try non-existent ISBN
    let not_found = repo.get_by_isbn("978-0-000-00000-0").await.unwrap();
    assert!(not_found.is_none());
}

#[tokio::test]
async fn test_list_by_status() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = BookSqlite::new(pool);

    // Create books with different statuses
    let mut book1 = create_test_book("To Read Book", "Author");
    book1.read_status = ReadStatus::ToRead;

    let mut book2 = create_test_book("Reading Book", "Author");
    book2.read_status = ReadStatus::Reading;

    let mut book3 = create_test_book("Finished Book", "Author");
    book3.read_status = ReadStatus::Finished;

    repo.create(book1).await.unwrap();
    repo.create(book2).await.unwrap();
    repo.create(book3).await.unwrap();

    // Test each status
    let to_read = repo.list_by_status(ReadStatus::ToRead).await.unwrap();
    assert_eq!(to_read.len(), 1);

    let reading = repo.list_by_status(ReadStatus::Reading).await.unwrap();
    assert_eq!(reading.len(), 1);

    let finished = repo.list_by_status(ReadStatus::Finished).await.unwrap();
    assert_eq!(finished.len(), 1);
}

#[tokio::test]
async fn test_list_currently_reading() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = BookSqlite::new(pool);

    let mut book1 = create_test_book("Reading Book 1", "Author");
    book1.read_status = ReadStatus::Reading;

    let mut book2 = create_test_book("Reading Book 2", "Author");
    book2.read_status = ReadStatus::Reading;

    let mut book3 = create_test_book("Finished Book", "Author");
    book3.read_status = ReadStatus::Finished;

    repo.create(book1).await.unwrap();
    repo.create(book2).await.unwrap();
    repo.create(book3).await.unwrap();

    let reading = repo.list_currently_reading().await.unwrap();
    assert_eq!(reading.len(), 2);
}

#[tokio::test]
async fn test_list_recently_added() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = BookSqlite::new(pool);

    // Create books
    for i in 1..=10 {
        let book = create_test_book(&format!("Book {}", i), "Author");
        repo.create(book).await.unwrap();
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
    }

    // Get top 5
    let recent = repo.list_recently_added(5).await.unwrap();
    assert_eq!(recent.len(), 5);

    // Should be in reverse chronological order (most recent first)
    assert_eq!(recent[0].title, "Book 10");
}

#[tokio::test]
async fn test_update_progress() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = BookSqlite::new(pool);

    let book = create_test_book("Progress Test", "Author");
    let book_id = book.id;

    repo.create(book).await.unwrap();

    // Update progress
    let progress = ReadingProgress {
        current_location: "Chapter 5".to_string(),
        progress_percent: 50.0,
        last_read_date: Utc::now(),
        time_spent_minutes: 120,
    };

    repo.update_progress(book_id, progress.clone())
        .await
        .unwrap();

    // Verify
    let retrieved = repo.get(book_id).await.unwrap().unwrap();
    assert!(retrieved.progress.is_some());
    let saved_progress = retrieved.progress.unwrap();
    assert_eq!(saved_progress.current_location, "Chapter 5");
    assert_eq!(saved_progress.progress_percent, 50.0);
    assert_eq!(saved_progress.time_spent_minutes, 120);
}

#[tokio::test]
async fn test_update_status() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = BookSqlite::new(pool);

    let book = create_test_book("Status Test", "Author");
    let book_id = book.id;

    repo.create(book).await.unwrap();

    // Update status
    repo.update_status(book_id, ReadStatus::Reading)
        .await
        .unwrap();

    // Verify
    let retrieved = repo.get(book_id).await.unwrap().unwrap();
    assert!(matches!(retrieved.read_status, ReadStatus::Reading));

    // Update again
    repo.update_status(book_id, ReadStatus::Finished)
        .await
        .unwrap();
    let retrieved = repo.get(book_id).await.unwrap().unwrap();
    assert!(matches!(retrieved.read_status, ReadStatus::Finished));
}

#[tokio::test]
async fn test_add_and_remove_tags() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = BookSqlite::new(pool);

    let book = create_test_book("Tag Test", "Author");
    let book_id = book.id;

    repo.create(book).await.unwrap();

    // Add tags
    repo.add_tag(book_id, "fantasy".to_string()).await.unwrap();
    repo.add_tag(book_id, "adventure".to_string())
        .await
        .unwrap();

    let retrieved = repo.get(book_id).await.unwrap().unwrap();
    assert_eq!(retrieved.tags.len(), 3); // Original "test" + 2 new tags
    assert!(retrieved.tags.contains(&"fantasy".to_string()));
    assert!(retrieved.tags.contains(&"adventure".to_string()));

    // Remove a tag
    repo.remove_tag(book_id, "test".to_string()).await.unwrap();

    let retrieved = repo.get(book_id).await.unwrap().unwrap();
    assert_eq!(retrieved.tags.len(), 2);
    assert!(!retrieved.tags.contains(&"test".to_string()));
}

#[tokio::test]
async fn test_list_by_tag() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = BookSqlite::new(pool);

    let mut book1 = create_test_book("Fantasy Book", "Author");
    book1.tags = vec!["fantasy".to_string(), "magic".to_string()];

    let mut book2 = create_test_book("Sci-Fi Book", "Author");
    book2.tags = vec!["scifi".to_string(), "space".to_string()];

    let mut book3 = create_test_book("Another Fantasy", "Author");
    book3.tags = vec!["fantasy".to_string(), "dragons".to_string()];

    repo.create(book1).await.unwrap();
    repo.create(book2).await.unwrap();
    repo.create(book3).await.unwrap();

    // Find fantasy books
    let fantasy_books = repo.list_by_tag("fantasy").await.unwrap();
    assert_eq!(fantasy_books.len(), 2);

    // Find scifi books
    let scifi_books = repo.list_by_tag("scifi").await.unwrap();
    assert_eq!(scifi_books.len(), 1);
}

#[tokio::test]
async fn test_count_operations() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = BookSqlite::new(pool);

    // Create books with different statuses
    for _ in 0..3 {
        let mut book = create_test_book("To Read", "Author");
        book.read_status = ReadStatus::ToRead;
        repo.create(book).await.unwrap();
    }

    for _ in 0..2 {
        let mut book = create_test_book("Reading", "Author");
        book.read_status = ReadStatus::Reading;
        repo.create(book).await.unwrap();
    }

    for _ in 0..5 {
        let mut book = create_test_book("Finished", "Author");
        book.read_status = ReadStatus::Finished;
        repo.create(book).await.unwrap();
    }

    // Test counts
    let total = repo.count_total().await.unwrap();
    assert_eq!(total, 10);

    let to_read_count = repo.count_by_status(ReadStatus::ToRead).await.unwrap();
    assert_eq!(to_read_count, 3);

    let reading_count = repo.count_by_status(ReadStatus::Reading).await.unwrap();
    assert_eq!(reading_count, 2);

    let finished_count = repo.count_by_status(ReadStatus::Finished).await.unwrap();
    assert_eq!(finished_count, 5);
}

#[tokio::test]
async fn test_list_all_tags() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = BookSqlite::new(pool);

    let mut book1 = create_test_book("Book 1", "Author");
    book1.tags = vec!["fantasy".to_string(), "magic".to_string()];

    let mut book2 = create_test_book("Book 2", "Author");
    book2.tags = vec!["scifi".to_string(), "fantasy".to_string()]; // fantasy appears twice

    let mut book3 = create_test_book("Book 3", "Author");
    book3.tags = vec!["thriller".to_string()];

    repo.create(book1).await.unwrap();
    repo.create(book2).await.unwrap();
    repo.create(book3).await.unwrap();

    let all_tags = repo.list_all_tags().await.unwrap();

    // Should be deduplicated and sorted
    assert_eq!(all_tags.len(), 4); // fantasy, magic, scifi, thriller
    assert!(all_tags.contains(&"fantasy".to_string()));
    assert!(all_tags.contains(&"magic".to_string()));
    assert!(all_tags.contains(&"scifi".to_string()));
    assert!(all_tags.contains(&"thriller".to_string()));

    // Check it's sorted
    assert_eq!(all_tags[0], "fantasy");
    assert_eq!(all_tags[1], "magic");
    assert_eq!(all_tags[2], "scifi");
    assert_eq!(all_tags[3], "thriller");
}

#[tokio::test]
async fn test_list_recently_finished() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = BookSqlite::new(pool);

    // Create finished books
    for i in 1..=5 {
        let mut book = create_test_book(&format!("Finished {}", i), "Author");
        book.read_status = ReadStatus::Finished;
        book.finished_date = Some(Utc::now());
        repo.create(book).await.unwrap();
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
    }

    // Create some unfinished books
    for i in 1..=3 {
        let mut book = create_test_book(&format!("Reading {}", i), "Author");
        book.read_status = ReadStatus::Reading;
        repo.create(book).await.unwrap();
    }

    // Get recently finished
    let recent = repo.list_recently_finished(3).await.unwrap();
    assert_eq!(recent.len(), 3);

    // All should have finished_date
    for book in &recent {
        assert!(book.finished_date.is_some());
    }
}

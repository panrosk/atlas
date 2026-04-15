use books::{BookService, BookSqlite, LocalFileStorage};
use plugins::AtlasRuntime;
use sqlx::{Row, SqlitePool};
use std::sync::Arc;
use tempfile::TempDir;

#[tokio::test]
async fn test_database_api_exposed() {
    println!("🧪 Testing database API is exposed...");

    // Create in-memory database
    let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();

    // Initialize database schema
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS books (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            author TEXT,
            isbn TEXT,
            source_type TEXT NOT NULL,
            format TEXT NOT NULL,
            read_status TEXT NOT NULL,
            metadata_json TEXT NOT NULL,
            tags_json TEXT NOT NULL,
            progress_json TEXT,
            added_date TEXT NOT NULL,
            modified_date TEXT NOT NULL,
            started_date TEXT,
            finished_date TEXT
        );

        CREATE TABLE IF NOT EXISTS book_collections (
            book_id TEXT NOT NULL,
            collection_id TEXT NOT NULL,
            added_date TEXT NOT NULL,
            sort_order INTEGER,
            PRIMARY KEY (book_id, collection_id)
        );
        "#,
    )
    .execute(&pool)
    .await
    .unwrap();

    // Create repositories and service
    let temp_dir = TempDir::new().unwrap();
    let book_repo = BookSqlite::with_pool(&pool);
    let file_repo = LocalFileStorage::new(temp_dir.path().to_path_buf());
    let service = Arc::new(BookService::new(book_repo, file_repo));

    // Create runtime with database
    let runtime = AtlasRuntime::with_database(service).unwrap();

    // Test that book API is available
    runtime
        .execute(
            r#"
        assert(book ~= nil, "book module should be available")
        assert(type(book.get_by_isbn) == "function", "book.get_by_isbn should be a function")
        assert(type(book.search) == "function", "book.search should be a function")
        assert(type(book.list_all) == "function", "book.list_all should be a function")
        print("✓ Database API exposed successfully")
    "#,
        )
        .unwrap();

    println!("✓ Database API test passed");
}

#[tokio::test]
async fn test_get_book_by_isbn() {
    println!("🧪 Testing book.get_by_isbn...");

    let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();

    // Create schema
    sqlx::query(
        r#"
        CREATE TABLE books (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            author TEXT,
            isbn TEXT,
            source_type TEXT NOT NULL,
            format TEXT NOT NULL,
            read_status TEXT NOT NULL,
            metadata_json TEXT NOT NULL,
            tags_json TEXT NOT NULL,
            progress_json TEXT,
            added_date TEXT NOT NULL,
            modified_date TEXT NOT NULL,
            started_date TEXT,
            finished_date TEXT
        );

        CREATE TABLE book_collections (
            book_id TEXT NOT NULL,
            collection_id TEXT NOT NULL,
            added_date TEXT NOT NULL,
            sort_order INTEGER,
            PRIMARY KEY (book_id, collection_id)
        );
        "#,
    )
    .execute(&pool)
    .await
    .unwrap();

    // Insert test book
    let test_isbn = "9780132350884";
    let test_id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    let metadata_json = serde_json::json!({
        "cover_url": "https://example.com/cover.jpg",
        "cover_path": "/path/to/cover.jpg",
        "genre": [],
        "categories": [],
        "custom_fields": {}
    })
    .to_string();

    sqlx::query(
        "INSERT INTO books (id, title, author, isbn, source_type, format, read_status,
         metadata_json, tags_json, progress_json, added_date, modified_date)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&test_id)
    .bind("Clean Code")
    .bind("Robert C. Martin")
    .bind(test_isbn)
    .bind(r#""Manual""#)
    .bind(r#""PDF""#)
    .bind(r#""ToRead""#)
    .bind(&metadata_json)
    .bind("[]")
    .bind(None::<String>)
    .bind(&now)
    .bind(&now)
    .execute(&pool)
    .await
    .unwrap();

    println!("📚 Inserted test book: Clean Code");

    // Create repositories and service
    let temp_dir = TempDir::new().unwrap();
    let book_repo = BookSqlite::with_pool(&pool);
    let file_repo = LocalFileStorage::new(temp_dir.path().to_path_buf());
    let service = Arc::new(BookService::new(book_repo, file_repo));

    // Create runtime with database
    let runtime = AtlasRuntime::with_database(service).unwrap();

    // Test get_by_isbn
    runtime
        .execute_async(&format!(
            r#"
        print("🔍 Looking up book by ISBN: {}")
        local book_data = book.get_by_isbn("{}")

        assert(book_data ~= nil, "Book should be found")
        assert(book_data.title == "Clean Code", "Title should match")
        assert(book_data.author == "Robert C. Martin", "Author should match")
        assert(book_data.isbn == "{}", "ISBN should match")
        assert(book_data.cover_url == "https://example.com/cover.jpg", "Cover URL should be present")
        assert(book_data.cover_path == "/path/to/cover.jpg", "Cover path should be present")

        print("✓ Book found: " .. book_data.title)
        print("  Author: " .. book_data.author)
        print("  ISBN: " .. book_data.isbn)
    "#,
            test_isbn, test_isbn, test_isbn
        ))
        .await
        .unwrap();

    println!("✓ get_by_isbn test passed");
}

#[tokio::test]
async fn test_list_all_tags() {
    println!("🧪 Testing book.list_all_tags...");

    let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();

    // Create schema
    sqlx::query(
        r#"
        CREATE TABLE books (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            author TEXT,
            isbn TEXT,
            source_type TEXT NOT NULL,
            format TEXT NOT NULL,
            read_status TEXT NOT NULL,
            metadata_json TEXT NOT NULL,
            tags_json TEXT NOT NULL,
            progress_json TEXT,
            added_date TEXT NOT NULL,
            modified_date TEXT NOT NULL,
            started_date TEXT,
            finished_date TEXT
        );

        CREATE TABLE book_collections (
            book_id TEXT NOT NULL,
            collection_id TEXT NOT NULL,
            added_date TEXT NOT NULL,
            sort_order INTEGER,
            PRIMARY KEY (book_id, collection_id)
        );
        "#,
    )
    .execute(&pool)
    .await
    .unwrap();

    // Insert test book without cover
    let test_isbn = "9780132350884";
    let test_id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    let metadata_json = serde_json::json!({
        "genre": [],
        "categories": [],
        "custom_fields": {}
    })
    .to_string();

    sqlx::query(
        "INSERT INTO books (id, title, author, isbn, source_type, format, read_status,
         metadata_json, tags_json, progress_json, added_date, modified_date)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&test_id)
    .bind("Clean Code")
    .bind("Robert C. Martin")
    .bind(test_isbn)
    .bind(r#""Manual""#)
    .bind(r#""PDF""#)
    .bind(r#""ToRead""#)
    .bind(&metadata_json)
    .bind("[]")
    .bind(None::<String>)
    .bind(&now)
    .bind(&now)
    .execute(&pool)
    .await
    .unwrap();

    println!("📚 Inserted test book without cover");

    // Create repositories and service
    let temp_dir = TempDir::new().unwrap();
    let book_repo = BookSqlite::with_pool(&pool);
    let file_repo = LocalFileStorage::new(temp_dir.path().to_path_buf());
    let service = Arc::new(BookService::new(book_repo, file_repo));

    // Create runtime with database
    let runtime = AtlasRuntime::with_database(service).unwrap();

    // Test list_all_tags
    runtime
        .execute_async(
            r#"
        print("📋 Listing all tags...")
        local tags = book.list_all_tags()

        assert(type(tags) == "table", "Tags should be a table")
        print("✓ Tags list retrieved successfully")
    "#,
        )
        .await
        .unwrap();

    println!("✓ list_all_tags test passed");
}

#[tokio::test]
async fn test_openlibrary_update_book_cover() {
    println!("🧪 Testing OpenLibrary.update_book_cover integration...");

    let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();

    // Create schema
    sqlx::query(
        r#"
        CREATE TABLE books (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            author TEXT,
            isbn TEXT,
            source_type TEXT NOT NULL,
            format TEXT NOT NULL,
            read_status TEXT NOT NULL,
            metadata_json TEXT NOT NULL,
            tags_json TEXT NOT NULL,
            progress_json TEXT,
            added_date TEXT NOT NULL,
            modified_date TEXT NOT NULL,
            started_date TEXT,
            finished_date TEXT
        );

        CREATE TABLE book_collections (
            book_id TEXT NOT NULL,
            collection_id TEXT NOT NULL,
            added_date TEXT NOT NULL,
            sort_order INTEGER,
            PRIMARY KEY (book_id, collection_id)
        );
        "#,
    )
    .execute(&pool)
    .await
    .unwrap();

    // Insert a real book that OpenLibrary has
    let test_isbn = "9780132350884"; // Clean Code
    let test_id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    let metadata_json = serde_json::json!({
        "genre": [],
        "categories": [],
        "custom_fields": {}
    })
    .to_string();

    sqlx::query(
        "INSERT INTO books (id, title, author, isbn, source_type, format, read_status,
         metadata_json, tags_json, progress_json, added_date, modified_date)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&test_id)
    .bind("Clean Code")
    .bind("Robert C. Martin")
    .bind(test_isbn)
    .bind(r#""Manual""#)
    .bind(r#""PDF""#)
    .bind(r#""ToRead""#)
    .bind(&metadata_json)
    .bind("[]")
    .bind(None::<String>)
    .bind(&now)
    .bind(&now)
    .execute(&pool)
    .await
    .unwrap();

    println!("📚 Inserted Clean Code book in database");

    // Create temp directory for covers
    let temp_dir = TempDir::new().unwrap();
    let covers_dir = temp_dir.path().to_str().unwrap();

    println!("📁 Covers directory: {}", covers_dir);

    // Create repositories and service
    let book_repo = BookSqlite::with_pool(&pool);
    let file_repo = LocalFileStorage::new(temp_dir.path().to_path_buf());
    let service = Arc::new(BookService::new(book_repo, file_repo));

    // Create runtime with database
    let runtime = AtlasRuntime::with_database(service).unwrap();

    // Test the complete workflow
    runtime
        .execute_async(&format!(
            r#"
        print(string.rep("=", 60))
        print("🚀 Testing OpenLibrary.update_book_cover()")
        print(string.rep("=", 60))

        local OpenLibrary = require('openlibrary')

        local isbn = "{}"
        local covers_dir = "{}"

        print("📖 Testing with ISBN: " .. isbn)
        print("📁 Covers directory: " .. covers_dir)

        -- Update the book cover from OpenLibrary
        local success, err = OpenLibrary.update_book_cover(isbn, covers_dir)

        if success then
            print("✓ Book cover updated successfully!")

            -- Verify the book was updated
            local updated_book = book.get_by_isbn(isbn)
            assert(updated_book ~= nil, "Book should still exist")
            assert(updated_book.cover_path ~= nil, "Cover path should be set")
            assert(updated_book.cover_url ~= nil, "Cover URL should be set")

            print("  Updated cover path: " .. updated_book.cover_path)
            print("  Updated cover URL: " .. updated_book.cover_url)
        else
            error("Update failed: " .. (err or "unknown error"))
        end

        print(string.rep("=", 60))
    "#,
            test_isbn, covers_dir
        ))
        .await
        .unwrap();

    // Verify in database
    let row = sqlx::query("SELECT metadata_json FROM books WHERE isbn = ?")
        .bind(test_isbn)
        .fetch_one(&pool)
        .await
        .unwrap();

    let metadata_json: String = row.get("metadata_json");
    let metadata: serde_json::Value = serde_json::from_str(&metadata_json).unwrap();

    println!("📊 Final metadata: {:#?}", metadata);

    assert!(
        metadata.get("cover_path").is_some(),
        "Cover path should be set"
    );
    assert!(
        metadata.get("cover_url").is_some(),
        "Cover URL should be set"
    );

    // Verify the file exists
    let cover_path = metadata.get("cover_path").and_then(|v| v.as_str()).unwrap();
    assert!(
        std::path::Path::new(cover_path).exists(),
        "Cover file should exist"
    );

    println!("✓ Complete integration test passed!");
}

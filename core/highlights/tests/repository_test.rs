use datasources::domain::DataSource;
use highlights::domain::highlight::Highlight;
use highlights::repository::HighlightRepository;
use highlights::repository::create_in_memory_database;
use highlights::repository::local_db::HighlightSqlite;
use sqlx::SqlitePool;
use uuid::Uuid;

/// Helper function to create an in-memory test database
/// Now uses the domain-specific migration system
async fn setup_test_db() -> SqlitePool {
    create_in_memory_database()
        .await
        .expect("Failed to initialize test database with highlights schema")
}

#[tokio::test]
async fn test_create_highlight() {
    let pool = setup_test_db().await;
    let repo = HighlightSqlite::new(pool);

    let datasource = DataSource::new_book("Test Book".to_string(), "Test Author".to_string(), None);
    let highlight = Highlight::new("Test content".to_string(), datasource, None);

    let result = repo.create(highlight).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_create_and_get_highlight() {
    let pool = setup_test_db().await;
    let repo = HighlightSqlite::new(pool);

    let datasource =
        DataSource::new_book("Clean Code".to_string(), "Robert Martin".to_string(), None);
    let highlight = Highlight::new("Write clean code".to_string(), datasource, None);

    let id = highlight.id();
    repo.create(highlight).await.unwrap();

    let retrieved = repo.get(id).await.unwrap();
    assert!(retrieved.is_some());

    let retrieved = retrieved.unwrap();
    assert_eq!(retrieved.id(), id);
    assert_eq!(retrieved.content(), "Write clean code");
}

#[tokio::test]
async fn test_get_nonexistent_highlight() {
    let pool = setup_test_db().await;
    let repo = HighlightSqlite::new(pool);

    let random_id = Uuid::new_v4();
    let result = repo.get(random_id).await.unwrap();

    assert!(result.is_none());
}

#[tokio::test]
async fn test_create_with_specific_uuid() {
    let pool = setup_test_db().await;
    let repo = HighlightSqlite::new(pool);

    let specific_uuid = Uuid::new_v4();
    let datasource = DataSource::new_website(
        "https://example.com".to_string(),
        Some("Example".to_string()),
    );

    let highlight = Highlight::new("Test content".to_string(), datasource, Some(specific_uuid));

    assert_eq!(highlight.id(), specific_uuid);

    repo.create(highlight).await.unwrap();
    let retrieved = repo.get(specific_uuid).await.unwrap().unwrap();

    assert_eq!(retrieved.id(), specific_uuid);
}

#[tokio::test]
async fn test_update_highlight() {
    let pool = setup_test_db().await;
    let repo = HighlightSqlite::new(pool);

    // Create initial highlight
    let datasource = DataSource::new_book(
        "Original Book".to_string(),
        "Original Author".to_string(),
        None,
    );
    let highlight = Highlight::new("Original content".to_string(), datasource, None);
    let id = highlight.id();
    repo.create(highlight).await.unwrap();

    // Update the highlight
    let new_datasource = DataSource::new_book(
        "Updated Book".to_string(),
        "Updated Author".to_string(),
        None,
    );
    let updated_highlight = Highlight::new("Updated content".to_string(), new_datasource, Some(id));

    repo.update(id, updated_highlight).await.unwrap();

    // Verify the update
    let retrieved = repo.get(id).await.unwrap().unwrap();
    assert_eq!(retrieved.content(), "Updated content");
}

#[tokio::test]
async fn test_delete_highlight() {
    let pool = setup_test_db().await;
    let repo = HighlightSqlite::new(pool);

    let datasource = DataSource::new_other();
    let highlight = Highlight::new("To be deleted".to_string(), datasource, None);
    let id = highlight.id();

    repo.create(highlight).await.unwrap();

    // Verify it exists
    assert!(repo.get(id).await.unwrap().is_some());

    // Delete it
    repo.delete(id).await.unwrap();

    // Verify it's gone
    assert!(repo.get(id).await.unwrap().is_none());
}

#[tokio::test]
async fn test_list_all_empty() {
    let pool = setup_test_db().await;
    let repo = HighlightSqlite::new(pool);

    let highlights = repo.list_all().await.unwrap();
    assert_eq!(highlights.len(), 0);
}

#[tokio::test]
async fn test_list_all_multiple_highlights() {
    let pool = setup_test_db().await;
    let repo = HighlightSqlite::new(pool);

    // Create multiple highlights
    for i in 1..=5 {
        let datasource = DataSource::new_book(format!("Book {}", i), format!("Author {}", i), None);
        let highlight = Highlight::new(format!("Content {}", i), datasource, None);
        repo.create(highlight).await.unwrap();
    }

    let highlights = repo.list_all().await.unwrap();
    assert_eq!(highlights.len(), 5);
}

#[tokio::test]
async fn test_get_random_empty() {
    let pool = setup_test_db().await;
    let repo = HighlightSqlite::new(pool);

    let random = repo.get_random().await.unwrap();
    assert!(random.is_none());
}

#[tokio::test]
async fn test_get_random_single_item() {
    let pool = setup_test_db().await;
    let repo = HighlightSqlite::new(pool);

    let datasource = DataSource::new_podcast("Episode 1".to_string(), "Test Podcast".to_string());
    let highlight = Highlight::new("Single highlight".to_string(), datasource, None);
    let id = highlight.id();

    repo.create(highlight).await.unwrap();

    let random = repo.get_random().await.unwrap();
    assert!(random.is_some());
    assert_eq!(random.unwrap().id(), id);
}

#[tokio::test]
async fn test_get_random_multiple_items() {
    let pool = setup_test_db().await;
    let repo = HighlightSqlite::new(pool);

    // Create multiple highlights
    let mut ids = Vec::new();
    for i in 1..=10 {
        let datasource = DataSource::new_website(
            format!("https://example{}.com", i),
            Some(format!("Site {}", i)),
        );
        let highlight = Highlight::new(format!("Content {}", i), datasource, None);
        ids.push(highlight.id());
        repo.create(highlight).await.unwrap();
    }

    // Get a random highlight - it should be one of the ones we created
    let random = repo.get_random().await.unwrap();
    assert!(random.is_some());
    assert!(ids.contains(&random.unwrap().id()));
}

#[tokio::test]
async fn test_create_duplicate_id_ignored() {
    let pool = setup_test_db().await;
    let repo = HighlightSqlite::new(pool);

    let id = Uuid::new_v4();
    let datasource1 =
        DataSource::new_book("First Book".to_string(), "First Author".to_string(), None);
    let highlight1 = Highlight::new("First content".to_string(), datasource1, Some(id));

    repo.create(highlight1).await.unwrap();

    // Try to create another with the same ID
    let datasource2 =
        DataSource::new_book("Second Book".to_string(), "Second Author".to_string(), None);
    let highlight2 = Highlight::new("Second content".to_string(), datasource2, Some(id));

    // Should not fail (INSERT OR IGNORE)
    repo.create(highlight2).await.unwrap();

    // Should still have the first one
    let retrieved = repo.get(id).await.unwrap().unwrap();
    assert_eq!(retrieved.content(), "First content");
}

#[tokio::test]
async fn test_all_datasource_types_persisted() {
    let pool = setup_test_db().await;
    let repo = HighlightSqlite::new(pool);

    let sources = vec![
        DataSource::new_book(
            "Book".to_string(),
            "Author".to_string(),
            Some("cover.jpg".to_string()),
        ),
        DataSource::new_website(
            "https://example.com".to_string(),
            Some("Example".to_string()),
        ),
        DataSource::new_podcast("Episode".to_string(), "Show".to_string()),
        DataSource::new_social_media("Twitter".to_string(), Some("user123".to_string())),
        DataSource::new_rss_feed(
            "https://feed.com".to_string(),
            Some("Episode 1".to_string()),
        ),
        DataSource::new_other(),
    ];

    let mut ids = Vec::new();
    for (i, source) in sources.into_iter().enumerate() {
        let highlight = Highlight::new(format!("Content {}", i), source, None);
        ids.push(highlight.id());
        repo.create(highlight).await.unwrap();
    }

    // Verify all were saved and can be retrieved
    for id in ids {
        let retrieved = repo.get(id).await.unwrap();
        assert!(retrieved.is_some());
    }

    let all = repo.list_all().await.unwrap();
    assert_eq!(all.len(), 6);
}

#[tokio::test]
async fn test_with_pool_constructor() {
    let pool = setup_test_db().await;

    // Create repository using with_pool
    let repo = HighlightSqlite::with_pool(&pool);

    let datasource = DataSource::new_other();
    let highlight = Highlight::new("Test with_pool".to_string(), datasource, None);

    let result = repo.create(highlight).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_unicode_and_special_characters() {
    let pool = setup_test_db().await;
    let repo = HighlightSqlite::new(pool);

    let datasource = DataSource::new_book(
        "Unicode Book 📚".to_string(),
        "Author 日本語".to_string(),
        None,
    );
    let highlight = Highlight::new(
        "Content with emoji 🚀 and special chars: @#$%^&*()".to_string(),
        datasource,
        None,
    );

    let id = highlight.id();
    repo.create(highlight).await.unwrap();

    let retrieved = repo.get(id).await.unwrap().unwrap();
    assert_eq!(
        retrieved.content(),
        "Content with emoji 🚀 and special chars: @#$%^&*()"
    );
}

#[tokio::test]
async fn test_highlight_ids_are_unique() {
    let pool = setup_test_db().await;
    let repo = HighlightSqlite::new(pool);

    let datasource = DataSource::new_book("Book".to_string(), "Author".to_string(), None);

    let highlight1 = Highlight::new("Content 1".to_string(), datasource.clone(), None);
    let highlight2 = Highlight::new("Content 2".to_string(), datasource, None);

    // Even with identical datasource and similar content, IDs should be different
    assert_ne!(highlight1.id(), highlight2.id());

    repo.create(highlight1).await.unwrap();
    repo.create(highlight2).await.unwrap();

    let all = repo.list_all().await.unwrap();
    assert_eq!(all.len(), 2);
}

#[cfg(test)]
mod tests {
    use bookmarks::repository::{create_in_memory_database, BookmarkSqlite};
    use bookmarks::{Bookmark, BookmarkRepository, FetchStatus};

    #[tokio::test]
    async fn test_insert_and_get_bookmark() {
        let pool = create_in_memory_database().await.unwrap();
        let repo = BookmarkSqlite::with_pool(&pool);

        let bookmark = Bookmark::new(
            "test-id".to_string(),
            "https://example.com".to_string(),
            "example.com".to_string(),
        );

        repo.insert(&bookmark).await.unwrap();

        let found = repo.get_by_url("https://example.com").await.unwrap();
        assert!(found.is_some());
        
        let found = found.unwrap();
        assert_eq!(found.url, "https://example.com");
        assert_eq!(found.source_domain, "example.com");
        assert_eq!(found.fetch_status, FetchStatus::Pending);
    }

    #[tokio::test]
    async fn test_list_bookmarks() {
        let pool = create_in_memory_database().await.unwrap();
        let repo = BookmarkSqlite::with_pool(&pool);

        let bookmark1 = Bookmark::new(
            "id-1".to_string(),
            "https://one.com".to_string(),
            "one.com".to_string(),
        );
        let bookmark2 = Bookmark::new(
            "id-2".to_string(),
            "https://two.com".to_string(),
            "two.com".to_string(),
        );

        repo.insert(&bookmark1).await.unwrap();
        repo.insert(&bookmark2).await.unwrap();

        let all = repo.list_all().await.unwrap();
        assert_eq!(all.len(), 2);
    }

    #[tokio::test]
    async fn test_mark_read_unread() {
        let pool = create_in_memory_database().await.unwrap();
        let repo = BookmarkSqlite::with_pool(&pool);

        let bookmark = Bookmark::new(
            "test-id".to_string(),
            "https://example.com".to_string(),
            "example.com".to_string(),
        );

        repo.insert(&bookmark).await.unwrap();
        let slug = bookmark.slug.clone();

        repo.mark_read(&slug).await.unwrap();
        
        let found = repo.get_by_slug(&slug).await.unwrap().unwrap();
        assert!(found.read_at.is_some());

        repo.mark_unread(&slug).await.unwrap();
        
        let found = repo.get_by_slug(&slug).await.unwrap().unwrap();
        assert!(found.read_at.is_none());
    }

    #[tokio::test]
    async fn test_update_tags() {
        let pool = create_in_memory_database().await.unwrap();
        let repo = BookmarkSqlite::with_pool(&pool);

        let bookmark = Bookmark::new(
            "test-id".to_string(),
            "https://example.com".to_string(),
            "example.com".to_string(),
        );

        repo.insert(&bookmark).await.unwrap();
        let slug = bookmark.slug.clone();

        repo.update_tags(&slug, vec!["rust".to_string(), "programming".to_string()]).await.unwrap();

        let found = repo.get_by_slug(&slug).await.unwrap().unwrap();
        assert_eq!(found.tags, vec!["rust", "programming"]);
    }

    #[tokio::test]
    async fn test_update_note() {
        let pool = create_in_memory_database().await.unwrap();
        let repo = BookmarkSqlite::with_pool(&pool);

        let bookmark = Bookmark::new(
            "test-id".to_string(),
            "https://example.com".to_string(),
            "example.com".to_string(),
        );

        repo.insert(&bookmark).await.unwrap();
        let slug = bookmark.slug.clone();

        repo.update_note(&slug, Some("My note")).await.unwrap();

        let found = repo.get_by_slug(&slug).await.unwrap().unwrap();
        assert_eq!(found.note, Some("My note".to_string()));
    }

    #[tokio::test]
    async fn test_delete_bookmark() {
        let pool = create_in_memory_database().await.unwrap();
        let repo = BookmarkSqlite::with_pool(&pool);

        let bookmark = Bookmark::new(
            "test-id".to_string(),
            "https://example.com".to_string(),
            "example.com".to_string(),
        );

        repo.insert(&bookmark).await.unwrap();
        let slug = bookmark.slug.clone();

        repo.delete(&slug).await.unwrap();

        let found = repo.get_by_slug(&slug).await.unwrap();
        assert!(found.is_none());
    }

    #[tokio::test]
    async fn test_fetch_status_updates() {
        let pool = create_in_memory_database().await.unwrap();
        let repo = BookmarkSqlite::with_pool(&pool);

        let bookmark = Bookmark::new(
            "test-id".to_string(),
            "https://example.com".to_string(),
            "example.com".to_string(),
        );

        repo.insert(&bookmark).await.unwrap();
        let slug = bookmark.slug.clone();

        repo.update_status(&slug, FetchStatus::Failed).await.unwrap();
        
        let found = repo.get_by_slug(&slug).await.unwrap().unwrap();
        assert_eq!(found.fetch_status, FetchStatus::Failed);

        let failed_list = repo.list_by_status(FetchStatus::Failed).await.unwrap();
        assert_eq!(failed_list.len(), 1);
    }

    #[tokio::test]
    async fn test_duplicate_url_rejected() {
        let pool = create_in_memory_database().await.unwrap();
        let repo = BookmarkSqlite::with_pool(&pool);

        let bookmark = Bookmark::new(
            "test-id".to_string(),
            "https://example.com".to_string(),
            "example.com".to_string(),
        );

        repo.insert(&bookmark).await.unwrap();

        let bookmark2 = Bookmark::new(
            "test-id-2".to_string(),
            "https://example.com".to_string(),
            "example.com".to_string(),
        );

        let result = repo.insert(&bookmark2).await;
        assert!(result.is_err());
    }
}

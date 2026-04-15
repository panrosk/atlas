use books::domain::book::{Book, BookFormat, BookMetadata, ReadStatus, SourceType};
use books::domain::collection::Collection;
use books::repository::{
    BookRepository, BookSqlite, CollectionRepository, CollectionSqlite, create_in_memory_database,
};
use chrono::Utc;
use std::collections::HashMap;
use uuid::Uuid;

/// Helper function to create a test collection
fn create_test_collection(name: &str) -> Collection {
    Collection {
        id: Uuid::new_v4(),
        name: name.to_string(),
        description: Some(format!("Description for {}", name)),
        parent_id: None,
        sort_order: 0,
        color: Some("#FF5733".to_string()),
        icon: Some("book".to_string()),
        created_date: Utc::now(),
        modified_date: Utc::now(),
    }
}

/// Helper function to create a test book
fn create_test_book(title: &str) -> Book {
    Book {
        id: Uuid::new_v4(),
        title: title.to_string(),
        author: Some("Test Author".to_string()),
        isbn: None,
        source_type: SourceType::Manual,
        format: BookFormat::EPUB,
        metadata: BookMetadata {
            publisher: None,
            publication_date: None,
            edition: None,
            language: Some("en".to_string()),
            page_count: None,
            word_count: None,
            description: None,
            genre: vec![],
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
            custom_fields: HashMap::new(),
        },
        collections: vec![],
        tags: vec![],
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
async fn test_create_and_get_collection() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = CollectionSqlite::new(pool);

    let collection = create_test_collection("My Bookshelf");
    let collection_id = collection.id;

    // Create collection
    repo.create(collection.clone()).await.unwrap();

    // Get collection
    let retrieved = repo.get(collection_id).await.unwrap();
    assert!(retrieved.is_some());

    let retrieved_collection = retrieved.unwrap();
    assert_eq!(retrieved_collection.id, collection_id);
    assert_eq!(retrieved_collection.name, "My Bookshelf");
    assert_eq!(
        retrieved_collection.description,
        Some("Description for My Bookshelf".to_string())
    );
}

#[tokio::test]
async fn test_update_collection() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = CollectionSqlite::new(pool);

    let mut collection = create_test_collection("Original Name");
    let collection_id = collection.id;

    // Create
    repo.create(collection.clone()).await.unwrap();

    // Update
    collection.name = "Updated Name".to_string();
    collection.color = Some("#00FF00".to_string());
    repo.update(collection_id, collection.clone())
        .await
        .unwrap();

    // Verify
    let retrieved = repo.get(collection_id).await.unwrap().unwrap();
    assert_eq!(retrieved.name, "Updated Name");
    assert_eq!(retrieved.color, Some("#00FF00".to_string()));
}

#[tokio::test]
async fn test_delete_collection() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = CollectionSqlite::new(pool);

    let collection = create_test_collection("To Delete");
    let collection_id = collection.id;

    // Create and verify
    repo.create(collection).await.unwrap();
    assert!(repo.get(collection_id).await.unwrap().is_some());

    // Delete
    repo.delete(collection_id).await.unwrap();

    // Verify deletion
    assert!(repo.get(collection_id).await.unwrap().is_none());
}

#[tokio::test]
async fn test_list_all_collections() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = CollectionSqlite::new(pool);

    // Create multiple collections
    for i in 1..=5 {
        let collection = create_test_collection(&format!("Collection {}", i));
        repo.create(collection).await.unwrap();
    }

    // List all
    let collections = repo.list_all().await.unwrap();
    assert_eq!(collections.len(), 5);
}

#[tokio::test]
async fn test_collection_hierarchy() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = CollectionSqlite::new(pool);

    // Create root collection
    let root = create_test_collection("Root Collection");
    let root_id = root.id;
    repo.create(root).await.unwrap();

    // Create child collections
    let mut child1 = create_test_collection("Child 1");
    child1.parent_id = Some(root_id);
    let child1_id = child1.id;
    repo.create(child1).await.unwrap();

    let mut child2 = create_test_collection("Child 2");
    child2.parent_id = Some(root_id);
    repo.create(child2).await.unwrap();

    // Create grandchild
    let mut grandchild = create_test_collection("Grandchild");
    grandchild.parent_id = Some(child1_id);
    let grandchild_id = grandchild.id;
    repo.create(grandchild).await.unwrap();

    // Test list_by_parent
    let children = repo.list_by_parent(root_id).await.unwrap();
    assert_eq!(children.len(), 2);

    let grandchildren = repo.list_by_parent(child1_id).await.unwrap();
    assert_eq!(grandchildren.len(), 1);
    assert_eq!(grandchildren[0].name, "Grandchild");

    // Test get_hierarchy_path
    let path = repo.get_hierarchy_path(grandchild_id).await.unwrap();
    assert_eq!(path.len(), 3); // Root -> Child1 -> Grandchild
    assert_eq!(path[0].name, "Root Collection");
    assert_eq!(path[1].name, "Child 1");
    assert_eq!(path[2].name, "Grandchild");
}

#[tokio::test]
async fn test_list_root_collections() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = CollectionSqlite::new(pool);

    // Create root collections
    let root1 = create_test_collection("Root 1");
    let root2 = create_test_collection("Root 2");
    repo.create(root1.clone()).await.unwrap();
    repo.create(root2.clone()).await.unwrap();

    // Create child collection
    let mut child = create_test_collection("Child");
    child.parent_id = Some(root1.id);
    repo.create(child).await.unwrap();

    // Get root collections
    let roots = repo.list_root_collections().await.unwrap();
    assert_eq!(roots.len(), 2);

    // All should have no parent
    for root in &roots {
        assert!(root.parent_id.is_none());
    }
}

#[tokio::test]
async fn test_add_and_remove_book_from_collection() {
    let pool = create_in_memory_database().await.unwrap();
    let collection_repo = CollectionSqlite::with_pool(&pool);
    let book_repo = BookSqlite::with_pool(&pool);

    // Create collection and book
    let collection = create_test_collection("My Collection");
    let collection_id = collection.id;
    collection_repo.create(collection).await.unwrap();

    let book = create_test_book("Test Book");
    let book_id = book.id;
    book_repo.create(book).await.unwrap();

    // Add book to collection
    collection_repo
        .add_book(collection_id, book_id)
        .await
        .unwrap();

    // Verify book is in collection
    let has_book = collection_repo
        .has_book(collection_id, book_id)
        .await
        .unwrap();
    assert!(has_book);

    // Get book-collection relationship
    let relationship = collection_repo
        .get_book_collection(collection_id, book_id)
        .await
        .unwrap();
    assert!(relationship.is_some());

    // Remove book from collection
    collection_repo
        .remove_book(collection_id, book_id)
        .await
        .unwrap();

    // Verify removal
    let has_book = collection_repo
        .has_book(collection_id, book_id)
        .await
        .unwrap();
    assert!(!has_book);
}

#[tokio::test]
async fn test_add_book_with_order() {
    let pool = create_in_memory_database().await.unwrap();
    let collection_repo = CollectionSqlite::with_pool(&pool);
    let book_repo = BookSqlite::with_pool(&pool);

    let collection = create_test_collection("Ordered Collection");
    let collection_id = collection.id;
    collection_repo.create(collection).await.unwrap();

    let book = create_test_book("Test Book");
    let book_id = book.id;
    book_repo.create(book).await.unwrap();

    // Add book with specific order
    collection_repo
        .add_book_with_order(collection_id, book_id, 42)
        .await
        .unwrap();

    // Verify order
    let relationship = collection_repo
        .get_book_collection(collection_id, book_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(relationship.sort_order, Some(42));
}

#[tokio::test]
async fn test_list_by_book() {
    let pool = create_in_memory_database().await.unwrap();
    let collection_repo = CollectionSqlite::with_pool(&pool);
    let book_repo = BookSqlite::with_pool(&pool);

    // Create book
    let book = create_test_book("Shared Book");
    let book_id = book.id;
    book_repo.create(book).await.unwrap();

    // Create collections
    let collection1 = create_test_collection("Collection 1");
    let collection1_id = collection1.id;
    collection_repo.create(collection1).await.unwrap();

    let collection2 = create_test_collection("Collection 2");
    let collection2_id = collection2.id;
    collection_repo.create(collection2).await.unwrap();

    let collection3 = create_test_collection("Collection 3");
    collection_repo.create(collection3).await.unwrap();

    // Add book to two collections
    collection_repo
        .add_book(collection1_id, book_id)
        .await
        .unwrap();
    collection_repo
        .add_book(collection2_id, book_id)
        .await
        .unwrap();

    // Get collections for book
    let collections = collection_repo.list_by_book(book_id).await.unwrap();
    assert_eq!(collections.len(), 2);

    let names: Vec<String> = collections.iter().map(|c| c.name.clone()).collect();
    assert!(names.contains(&"Collection 1".to_string()));
    assert!(names.contains(&"Collection 2".to_string()));
}

#[tokio::test]
async fn test_update_book_sort_order() {
    let pool = create_in_memory_database().await.unwrap();
    let collection_repo = CollectionSqlite::with_pool(&pool);
    let book_repo = BookSqlite::with_pool(&pool);

    let collection = create_test_collection("My Collection");
    let collection_id = collection.id;
    collection_repo.create(collection).await.unwrap();

    let book = create_test_book("Test Book");
    let book_id = book.id;
    book_repo.create(book).await.unwrap();

    // Add book
    collection_repo
        .add_book_with_order(collection_id, book_id, 10)
        .await
        .unwrap();

    // Update sort order
    collection_repo
        .update_book_sort_order(collection_id, book_id, 99)
        .await
        .unwrap();

    // Verify
    let relationship = collection_repo
        .get_book_collection(collection_id, book_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(relationship.sort_order, Some(99));
}

#[tokio::test]
async fn test_reorder_books() {
    let pool = create_in_memory_database().await.unwrap();
    let collection_repo = CollectionSqlite::with_pool(&pool);
    let book_repo = BookSqlite::with_pool(&pool);

    let collection = create_test_collection("Reorder Test");
    let collection_id = collection.id;
    collection_repo.create(collection).await.unwrap();

    // Create and add multiple books
    let mut book_ids = Vec::new();
    for i in 1..=5 {
        let book = create_test_book(&format!("Book {}", i));
        let book_id = book.id;
        book_repo.create(book).await.unwrap();
        collection_repo
            .add_book(collection_id, book_id)
            .await
            .unwrap();
        book_ids.push(book_id);
    }

    // Reorder all books
    let new_orders = vec![
        (book_ids[0], 5),
        (book_ids[1], 4),
        (book_ids[2], 3),
        (book_ids[3], 2),
        (book_ids[4], 1),
    ];

    collection_repo
        .reorder_books(collection_id, new_orders)
        .await
        .unwrap();

    // Verify orders
    for (i, book_id) in book_ids.iter().enumerate() {
        let relationship = collection_repo
            .get_book_collection(collection_id, *book_id)
            .await
            .unwrap()
            .unwrap();
        let expected_order = 5 - i as i32; // 5, 4, 3, 2, 1
        assert_eq!(relationship.sort_order, Some(expected_order));
    }
}

#[tokio::test]
async fn test_search_collections() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = CollectionSqlite::new(pool);

    // Create collections with different names
    let mut collection1 = create_test_collection("Science Fiction");
    collection1.description = Some("Sci-fi books".to_string());

    let mut collection2 = create_test_collection("Fantasy World");
    collection2.description = Some("Fantasy novels".to_string());

    let mut collection3 = create_test_collection("Historical Fiction");
    collection3.description = Some("Historical books".to_string());

    repo.create(collection1).await.unwrap();
    repo.create(collection2).await.unwrap();
    repo.create(collection3).await.unwrap();

    // Search by name
    let results = repo.search("Fiction").await.unwrap();
    assert_eq!(results.len(), 2); // Science Fiction and Historical Fiction

    // Search by description
    let results = repo.search("Fantasy").await.unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].name, "Fantasy World");
}

#[tokio::test]
async fn test_count_total_collections() {
    let pool = create_in_memory_database().await.unwrap();
    let repo = CollectionSqlite::new(pool);

    // Initially empty
    let count = repo.count_total().await.unwrap();
    assert_eq!(count, 0);

    // Create collections
    for i in 1..=7 {
        let collection = create_test_collection(&format!("Collection {}", i));
        repo.create(collection).await.unwrap();
    }

    // Count again
    let count = repo.count_total().await.unwrap();
    assert_eq!(count, 7);
}

#[tokio::test]
async fn test_count_books_in_collection() {
    let pool = create_in_memory_database().await.unwrap();
    let collection_repo = CollectionSqlite::with_pool(&pool);
    let book_repo = BookSqlite::with_pool(&pool);

    let collection = create_test_collection("Book Counter");
    let collection_id = collection.id;
    collection_repo.create(collection).await.unwrap();

    // Initially empty
    let count = collection_repo.count_books(collection_id).await.unwrap();
    assert_eq!(count, 0);

    // Add books
    for i in 1..=10 {
        let book = create_test_book(&format!("Book {}", i));
        let book_id = book.id;
        book_repo.create(book).await.unwrap();
        collection_repo
            .add_book(collection_id, book_id)
            .await
            .unwrap();
    }

    // Count again
    let count = collection_repo.count_books(collection_id).await.unwrap();
    assert_eq!(count, 10);
}

#[tokio::test]
async fn test_cascade_delete_collection() {
    let pool = create_in_memory_database().await.unwrap();
    let collection_repo = CollectionSqlite::with_pool(&pool);
    let book_repo = BookSqlite::with_pool(&pool);

    let collection = create_test_collection("To Delete");
    let collection_id = collection.id;
    collection_repo.create(collection).await.unwrap();

    // Add a book
    let book = create_test_book("Test Book");
    let book_id = book.id;
    book_repo.create(book).await.unwrap();
    collection_repo
        .add_book(collection_id, book_id)
        .await
        .unwrap();

    // Verify relationship exists
    assert!(
        collection_repo
            .has_book(collection_id, book_id)
            .await
            .unwrap()
    );

    // Delete collection
    collection_repo.delete(collection_id).await.unwrap();

    // Collection should be gone
    assert!(collection_repo.get(collection_id).await.unwrap().is_none());

    // Book should still exist (cascade only affects relationship)
    assert!(book_repo.get(book_id).await.unwrap().is_some());

    // Relationship should be gone
    let relationship = collection_repo
        .get_book_collection(collection_id, book_id)
        .await
        .unwrap();
    assert!(relationship.is_none());
}

#[tokio::test]
async fn test_list_by_collection_respects_sort_order() {
    let pool = create_in_memory_database().await.unwrap();
    let collection_repo = CollectionSqlite::with_pool(&pool);
    let book_repo = BookSqlite::with_pool(&pool);

    let collection = create_test_collection("Sorted Collection");
    let collection_id = collection.id;
    collection_repo.create(collection).await.unwrap();

    // Create and add books with specific order
    let book1 = create_test_book("Should be third");
    let book1_id = book1.id;
    book_repo.create(book1).await.unwrap();
    collection_repo
        .add_book_with_order(collection_id, book1_id, 3)
        .await
        .unwrap();

    let book2 = create_test_book("Should be first");
    let book2_id = book2.id;
    book_repo.create(book2).await.unwrap();
    collection_repo
        .add_book_with_order(collection_id, book2_id, 1)
        .await
        .unwrap();

    let book3 = create_test_book("Should be second");
    let book3_id = book3.id;
    book_repo.create(book3).await.unwrap();
    collection_repo
        .add_book_with_order(collection_id, book3_id, 2)
        .await
        .unwrap();

    // Get books from collection
    let books = book_repo.list_by_collection(collection_id).await.unwrap();

    // Verify order
    assert_eq!(books.len(), 3);
    assert_eq!(books[0].title, "Should be first");
    assert_eq!(books[1].title, "Should be second");
    assert_eq!(books[2].title, "Should be third");
}

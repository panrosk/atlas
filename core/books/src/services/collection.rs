use anyhow::{Result, anyhow};
use chrono::Utc;
use uuid::Uuid;

use crate::domain::book::BookId;
use crate::domain::collection::{Collection, CollectionId};
use crate::repository::CollectionRepository;

/// Input for creating a new collection
#[derive(Debug, Clone)]
pub struct CreateCollectionInput {
    pub name: String,
    pub description: Option<String>,
    pub parent_id: Option<CollectionId>,
    pub color: Option<String>,
    pub icon: Option<String>,
}

/// Input for updating a collection
#[derive(Debug, Clone, Default)]
pub struct UpdateCollectionInput {
    pub name: Option<String>,
    pub description: Option<String>,
    pub parent_id: Option<CollectionId>,
    pub color: Option<String>,
    pub icon: Option<String>,
    pub sort_order: Option<i32>,
}

/// Service for managing collections
///
/// Provides high-level business logic for collection operations,
/// including hierarchy management, book relationships, and validation
pub struct CollectionService<R: CollectionRepository> {
    repository: R,
}

impl<R: CollectionRepository> CollectionService<R> {
    /// Create a new CollectionService with the given repository
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    // ========================================================================
    // CRUD Operations
    // ========================================================================

    /// Create a new collection
    ///
    /// # Arguments
    /// * `input` - Collection creation data
    ///
    /// # Returns
    /// * `Result<Collection>` - The created collection with generated ID and timestamps
    pub async fn create_collection(&self, input: CreateCollectionInput) -> Result<Collection> {
        // Validate input
        self.validate_create_input(&input).await?;

        // Get next sort order
        let sort_order = if let Some(parent_id) = input.parent_id {
            let siblings = self.repository.list_by_parent(parent_id).await?;
            siblings.len() as i32
        } else {
            let roots = self.repository.list_root_collections().await?;
            roots.len() as i32
        };

        // Create collection entity
        let now = Utc::now();
        let collection = Collection {
            id: Uuid::new_v4(),
            name: input.name,
            description: input.description,
            parent_id: input.parent_id,
            sort_order,
            color: input.color,
            icon: input.icon,
            created_date: now,
            modified_date: now,
        };

        // Persist to repository
        self.repository.create(collection.clone()).await?;

        // TODO: Emit CollectionCreated event

        Ok(collection)
    }

    /// Get a collection by ID
    pub async fn get_collection(&self, id: CollectionId) -> Result<Option<Collection>> {
        self.repository.get(id).await
    }

    /// Get a collection by ID or return an error if not found
    pub async fn get_collection_or_fail(&self, id: CollectionId) -> Result<Collection> {
        self.repository
            .get(id)
            .await?
            .ok_or_else(|| anyhow!("Collection not found: {}", id))
    }

    /// Update a collection
    ///
    /// # Arguments
    /// * `id` - Collection ID
    /// * `input` - Fields to update (only non-None fields are updated)
    ///
    /// # Returns
    /// * `Result<Collection>` - The updated collection
    pub async fn update_collection(
        &self,
        id: CollectionId,
        input: UpdateCollectionInput,
    ) -> Result<Collection> {
        // Get existing collection
        let mut collection = self.get_collection_or_fail(id).await?;

        // Apply updates
        if let Some(name) = input.name {
            if name.trim().is_empty() {
                return Err(anyhow!("Collection name cannot be empty"));
            }
            collection.name = name;
        }
        if let Some(description) = input.description {
            collection.description = Some(description);
        }
        if let Some(parent_id) = input.parent_id {
            // Prevent circular hierarchy
            self.validate_parent_change(id, parent_id).await?;
            collection.parent_id = Some(parent_id);
        }
        if let Some(color) = input.color {
            collection.color = Some(color);
        }
        if let Some(icon) = input.icon {
            collection.icon = Some(icon);
        }
        if let Some(sort_order) = input.sort_order {
            collection.sort_order = sort_order;
        }

        // Update modified timestamp
        collection.modified_date = Utc::now();

        // Persist changes
        self.repository.update(id, collection.clone()).await?;

        // TODO: Emit CollectionUpdated event

        Ok(collection)
    }

    /// Delete a collection
    ///
    /// # Arguments
    /// * `id` - Collection ID
    ///
    /// # Returns
    /// * `Result<()>`
    ///
    /// # Note
    /// This removes the collection and all book-collection relationships.
    /// Books themselves are NOT deleted, only their membership in this collection.
    pub async fn delete_collection(&self, id: CollectionId) -> Result<()> {
        // Verify collection exists
        self.get_collection_or_fail(id).await?;

        // Delete from repository (cascades to book relationships and child collections)
        self.repository.delete(id).await?;

        // TODO: Emit CollectionDeleted event

        Ok(())
    }

    // ========================================================================
    // Hierarchy Operations
    // ========================================================================

    /// List all collections
    pub async fn list_all_collections(&self) -> Result<Vec<Collection>> {
        self.repository.list_all().await
    }

    /// List root-level collections (no parent)
    pub async fn list_root_collections(&self) -> Result<Vec<Collection>> {
        self.repository.list_root_collections().await
    }

    /// List child collections of a parent
    pub async fn list_child_collections(&self, parent_id: CollectionId) -> Result<Vec<Collection>> {
        // Verify parent exists
        self.get_collection_or_fail(parent_id).await?;

        self.repository.list_by_parent(parent_id).await
    }

    /// Get the full hierarchy path for a collection (breadcrumb trail)
    ///
    /// Returns collections from root to the specified collection
    pub async fn get_collection_path(&self, id: CollectionId) -> Result<Vec<Collection>> {
        self.repository.get_hierarchy_path(id).await
    }

    /// Move a collection to a new parent (or to root if parent_id is None)
    pub async fn move_collection(
        &self,
        id: CollectionId,
        new_parent_id: Option<CollectionId>,
    ) -> Result<Collection> {
        // Verify collection exists
        let mut collection = self.get_collection_or_fail(id).await?;

        // Validate new parent if provided
        if let Some(parent_id) = new_parent_id {
            self.validate_parent_change(id, parent_id).await?;
        }

        // Update parent
        collection.parent_id = new_parent_id;
        collection.modified_date = Utc::now();

        // Persist changes
        self.repository.update(id, collection.clone()).await?;

        // TODO: Emit CollectionMoved event

        Ok(collection)
    }

    // ========================================================================
    // Book-Collection Relationships
    // ========================================================================

    /// Add a book to a collection
    pub async fn add_book_to_collection(
        &self,
        collection_id: CollectionId,
        book_id: BookId,
    ) -> Result<()> {
        // Verify collection exists
        self.get_collection_or_fail(collection_id).await?;

        // Add book (repository handles if already exists)
        self.repository.add_book(collection_id, book_id).await?;

        // TODO: Emit BookAddedToCollection event

        Ok(())
    }

    /// Add a book to a collection with specific sort order
    pub async fn add_book_to_collection_with_order(
        &self,
        collection_id: CollectionId,
        book_id: BookId,
        sort_order: i32,
    ) -> Result<()> {
        // Verify collection exists
        self.get_collection_or_fail(collection_id).await?;

        self.repository
            .add_book_with_order(collection_id, book_id, sort_order)
            .await?;

        // TODO: Emit BookAddedToCollection event

        Ok(())
    }

    /// Remove a book from a collection
    pub async fn remove_book_from_collection(
        &self,
        collection_id: CollectionId,
        book_id: BookId,
    ) -> Result<()> {
        // Verify collection exists
        self.get_collection_or_fail(collection_id).await?;

        self.repository.remove_book(collection_id, book_id).await?;

        // TODO: Emit BookRemovedFromCollection event

        Ok(())
    }

    /// Check if a book is in a collection
    pub async fn has_book(&self, collection_id: CollectionId, book_id: BookId) -> Result<bool> {
        self.repository.has_book(collection_id, book_id).await
    }

    /// Get all collections containing a specific book
    pub async fn get_book_collections(&self, book_id: BookId) -> Result<Vec<Collection>> {
        self.repository.list_by_book(book_id).await
    }

    /// Reorder books in a collection
    ///
    /// # Arguments
    /// * `collection_id` - The collection ID
    /// * `book_orders` - Vector of (BookId, sort_order) pairs
    pub async fn reorder_books(
        &self,
        collection_id: CollectionId,
        book_orders: Vec<(BookId, i32)>,
    ) -> Result<()> {
        // Verify collection exists
        self.get_collection_or_fail(collection_id).await?;

        self.repository
            .reorder_books(collection_id, book_orders)
            .await?;

        // TODO: Emit BooksReordered event

        Ok(())
    }

    // ========================================================================
    // Query Operations
    // ========================================================================

    /// Search collections by name or description
    pub async fn search_collections(&self, query: &str) -> Result<Vec<Collection>> {
        if query.trim().is_empty() {
            return Err(anyhow!("Search query cannot be empty"));
        }

        self.repository.search(query).await
    }

    /// Count total number of collections
    pub async fn count_collections(&self) -> Result<i64> {
        self.repository.count_total().await
    }

    /// Count books in a collection
    pub async fn count_books_in_collection(&self, collection_id: CollectionId) -> Result<i64> {
        // Verify collection exists
        self.get_collection_or_fail(collection_id).await?;

        self.repository.count_books(collection_id).await
    }

    // ========================================================================
    // Validation Helpers
    // ========================================================================

    async fn validate_create_input(&self, input: &CreateCollectionInput) -> Result<()> {
        if input.name.trim().is_empty() {
            return Err(anyhow!("Collection name cannot be empty"));
        }

        // Validate parent exists if specified
        if let Some(parent_id) = input.parent_id {
            self.get_collection_or_fail(parent_id).await?;
        }

        Ok(())
    }

    /// Validate that changing parent won't create a circular hierarchy
    async fn validate_parent_change(
        &self,
        collection_id: CollectionId,
        new_parent_id: CollectionId,
    ) -> Result<()> {
        // Cannot be your own parent
        if collection_id == new_parent_id {
            return Err(anyhow!("Collection cannot be its own parent"));
        }

        // Check if new_parent_id is a descendant of collection_id
        // (which would create a cycle)
        let mut current_id = Some(new_parent_id);
        while let Some(id) = current_id {
            if id == collection_id {
                return Err(anyhow!("Cannot create circular hierarchy"));
            }

            let collection = self.repository.get(id).await?;
            current_id = collection.and_then(|c| c.parent_id);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repository::create_in_memory_database;
    use crate::repository::{BookRepository, BookSqlite, CollectionSqlite};
    use sqlx::SqlitePool;

    async fn setup_service() -> CollectionService<CollectionSqlite> {
        let pool = create_in_memory_database()
            .await
            .expect("Failed to create in-memory database");
        let repo = CollectionSqlite::new(pool);
        CollectionService::new(repo)
    }

    async fn setup_service_with_pool() -> (CollectionService<CollectionSqlite>, SqlitePool) {
        let pool = create_in_memory_database()
            .await
            .expect("Failed to create in-memory database");
        let repo = CollectionSqlite::new(pool.clone());
        (CollectionService::new(repo), pool)
    }

    fn create_test_input(name: &str) -> CreateCollectionInput {
        CreateCollectionInput {
            name: name.to_string(),
            description: Some("Test collection".to_string()),
            parent_id: None,
            color: Some("#FF5733".to_string()),
            icon: Some("book".to_string()),
        }
    }

    #[tokio::test]
    async fn test_create_collection() {
        let service = setup_service().await;
        let input = create_test_input("My Collection");

        let collection = service
            .create_collection(input)
            .await
            .expect("Failed to create collection");

        assert_eq!(collection.name, "My Collection");
        assert_eq!(collection.sort_order, 0); // First collection
        assert!(collection.parent_id.is_none());
    }

    #[tokio::test]
    async fn test_create_nested_collection() {
        let service = setup_service().await;

        // Create parent
        let parent_input = create_test_input("Parent");
        let parent = service
            .create_collection(parent_input)
            .await
            .expect("Failed to create parent");

        // Create child
        let mut child_input = create_test_input("Child");
        child_input.parent_id = Some(parent.id);

        let child = service
            .create_collection(child_input)
            .await
            .expect("Failed to create child");

        assert_eq!(child.parent_id, Some(parent.id));
    }

    #[tokio::test]
    async fn test_update_collection() {
        let service = setup_service().await;
        let input = create_test_input("Original Name");

        let collection = service
            .create_collection(input)
            .await
            .expect("Failed to create collection");

        let update = UpdateCollectionInput {
            name: Some("Updated Name".to_string()),
            description: Some("Updated description".to_string()),
            ..Default::default()
        };

        let updated = service
            .update_collection(collection.id, update)
            .await
            .expect("Failed to update collection");

        assert_eq!(updated.name, "Updated Name");
        assert_eq!(updated.description, Some("Updated description".to_string()));
    }

    #[tokio::test]
    async fn test_prevent_circular_hierarchy() {
        let service = setup_service().await;

        // Create parent and child
        let parent_input = create_test_input("Parent");
        let parent = service
            .create_collection(parent_input)
            .await
            .expect("Failed to create parent");

        let mut child_input = create_test_input("Child");
        child_input.parent_id = Some(parent.id);
        let child = service
            .create_collection(child_input)
            .await
            .expect("Failed to create child");

        // Try to make parent a child of child (circular!)
        let result = service.move_collection(parent.id, Some(child.id)).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("circular"));
    }

    #[tokio::test]
    async fn test_list_root_collections() {
        let service = setup_service().await;

        // Create root collections
        service
            .create_collection(create_test_input("Root 1"))
            .await
            .expect("Failed to create root 1");
        service
            .create_collection(create_test_input("Root 2"))
            .await
            .expect("Failed to create root 2");

        let roots = service
            .list_root_collections()
            .await
            .expect("Failed to list root collections");

        assert_eq!(roots.len(), 2);
    }

    #[tokio::test]
    async fn test_list_child_collections() {
        let service = setup_service().await;

        // Create parent
        let parent = service
            .create_collection(create_test_input("Parent"))
            .await
            .expect("Failed to create parent");

        // Create children
        let mut child1_input = create_test_input("Child 1");
        child1_input.parent_id = Some(parent.id);
        service
            .create_collection(child1_input)
            .await
            .expect("Failed to create child 1");

        let mut child2_input = create_test_input("Child 2");
        child2_input.parent_id = Some(parent.id);
        service
            .create_collection(child2_input)
            .await
            .expect("Failed to create child 2");

        let children = service
            .list_child_collections(parent.id)
            .await
            .expect("Failed to list children");

        assert_eq!(children.len(), 2);
    }

    #[tokio::test]
    async fn test_get_hierarchy_path() {
        let service = setup_service().await;

        // Create hierarchy: Grandparent -> Parent -> Child
        let grandparent = service
            .create_collection(create_test_input("Grandparent"))
            .await
            .expect("Failed to create grandparent");

        let mut parent_input = create_test_input("Parent");
        parent_input.parent_id = Some(grandparent.id);
        let parent = service
            .create_collection(parent_input)
            .await
            .expect("Failed to create parent");

        let mut child_input = create_test_input("Child");
        child_input.parent_id = Some(parent.id);
        let child = service
            .create_collection(child_input)
            .await
            .expect("Failed to create child");

        let path = service
            .get_collection_path(child.id)
            .await
            .expect("Failed to get path");

        assert_eq!(path.len(), 3);
        assert_eq!(path[0].name, "Grandparent");
        assert_eq!(path[1].name, "Parent");
        assert_eq!(path[2].name, "Child");
    }

    #[tokio::test]
    async fn test_add_remove_book() {
        use crate::domain::book::{Book, BookFormat, BookMetadata, ReadStatus, SourceType};
        use chrono::Utc;
        use std::collections::HashMap;

        let (service, pool) = setup_service_with_pool().await;
        let book_repo = BookSqlite::new(pool);

        let collection = service
            .create_collection(create_test_input("Test Collection"))
            .await
            .expect("Failed to create collection");

        // Create an actual book in the database
        let book = Book {
            id: Uuid::new_v4(),
            title: "Test Book".to_string(),
            author: Some("Test Author".to_string()),
            isbn: None,
            source_type: SourceType::Manual,
            format: BookFormat::EPUB,
            metadata: BookMetadata {
                publisher: None,
                publication_date: None,
                edition: None,
                language: None,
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
        };
        let book_id = book.id;
        book_repo.create(book).await.expect("Failed to create book");

        // Add book
        service
            .add_book_to_collection(collection.id, book_id)
            .await
            .expect("Failed to add book");

        let has_book = service
            .has_book(collection.id, book_id)
            .await
            .expect("Failed to check book");
        assert!(has_book);

        // Remove book
        service
            .remove_book_from_collection(collection.id, book_id)
            .await
            .expect("Failed to remove book");

        let has_book = service
            .has_book(collection.id, book_id)
            .await
            .expect("Failed to check book");
        assert!(!has_book);
    }
}

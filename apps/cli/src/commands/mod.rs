use ::books::{BookService, BookSqlite, CollectionService, CollectionSqlite, LocalFileStorage};
use ::bookmarks::{BookmarkService, BookmarkSqlite, BookmarkStore};
use ::bookmarks::init_database as init_bookmarks_database;
use ::devices::{DeviceSqlite};
use ::devices::repository::init_database as init_devices_database;
use ::feeds::{FeedService, FeedSqlite, FeedStore};
use ::highlights::{HighlightService, HighlightSqlite};
use anyhow::Result;
use clap::{ArgMatches, Command};
use datasources::repository::local_db::SqliteDataSourceRepository;
use shared::config::domain::Config;
use sqlx::SqlitePool;
use std::sync::Arc;

// Import domain init functions
use ::books::init_database as init_books_database;
use ::feeds::init_database as init_feeds_database;
use ::highlights::repository::init::init_database as init_highlights_database;
use datasources::repository::init::init_database as init_datasources_database;

pub mod ai;
pub mod annotations;
pub mod bookmarks;
pub mod books;
pub mod collections;
pub mod devices;
pub mod feeds;
pub mod highlights;
pub mod markdown;
pub mod plugin;
pub mod providers;
pub mod read;
pub mod setup;

/// Application context that holds shared resources across commands.
pub struct AppContext {
    /// SQLite connection pool for database operations
    pub _pool: SqlitePool,
    /// Application configuration loaded from config file
    pub _config: Config,
    /// Service for managing highlights with datasource deduplication
    pub highlight_service: Arc<HighlightService>,
    /// Service for managing books with file storage
    pub book_service: Arc<BookService<BookSqlite, LocalFileStorage>>,
    /// Service for managing collections
    pub collection_service: Arc<CollectionService<CollectionSqlite>>,
    /// Service for managing feed subscriptions
    pub feed_service: Arc<FeedService<FeedSqlite>>,
    /// Service for managing bookmarks
    pub bookmark_service: Arc<BookmarkService<BookmarkSqlite>>,
    /// Repository for managing devices
    pub device_repo: Arc<DeviceSqlite>,
}

impl AppContext {
    pub async fn new(config: Config) -> Result<Self> {
        let db_path = config
            .storage
            .db_path
            .to_str()
            .ok_or_else(|| anyhow::anyhow!("Invalid database path"))?;

        // Get database pool
        let pool = shared::db::get_pool(db_path).await?;

        // Initialize domain schemas
        init_books_database(&pool).await?;
        init_highlights_database(&pool).await?;
        init_datasources_database(&pool).await?;
        init_feeds_database(&pool).await?;
        init_bookmarks_database(&pool).await?;
        init_devices_database(&pool).await?;

        // Setup repositories
        let highlight_repo = Arc::new(HighlightSqlite::with_pool(&pool));
        let datasource_repo = Arc::new(SqliteDataSourceRepository::with_pool(&pool));

        // Setup book repositories and service
        let book_repo = BookSqlite::with_pool(&pool);
        let file_repo = LocalFileStorage::new(config.storage.books_path.clone());
        let book_service = Arc::new(BookService::new(book_repo, file_repo));

        // Setup collection repository and service
        let collection_repo = CollectionSqlite::with_pool(&pool);
        let collection_service = Arc::new(CollectionService::new(collection_repo));

        // Setup feed repository and service
        let feed_repo = FeedSqlite::with_pool(&pool);
        let feed_store = FeedStore::new(config.storage.feeds_path.clone());
        let feed_service = Arc::new(FeedService::new(feed_repo, feed_store));

        // Setup services
        let highlight_service = Arc::new(HighlightService::new(highlight_repo, datasource_repo));

        // Setup bookmark repository and service
        let bookmark_repo = BookmarkSqlite::with_pool(&pool);
        let bookmark_store = BookmarkStore::new(config.storage.bookmarks_dir.clone());
        let bookmark_service = Arc::new(BookmarkService::new(bookmark_repo, bookmark_store));

        // Setup device repository
        let device_repo = Arc::new(DeviceSqlite::with_pool(&pool));

        Ok(Self {
            _pool: pool,
            _config: config,
            highlight_service,
            book_service,
            collection_service,
            feed_service,
            bookmark_service,
            device_repo,
        })
    }
}

/// Trait for implementing CLI commands with access to application context.
#[async_trait::async_trait]
pub trait AppCommand {
    fn command() -> Command;
    async fn handle(ctx: AppContext, matches: &ArgMatches);
}

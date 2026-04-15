use anyhow::{Result, anyhow};
use books::{
    BookService, BookSqlite, CollectionService, CollectionSqlite, LocalFileStorage,
    repository::create_file_database,
};
use feeds::{FeedService, FeedSqlite, FeedStore, init_database as init_feeds_database};
use shared::config::{
    domain::Config,
    setup::{is_configuration_setup, load_configuration},
};
use std::path::{Path, PathBuf};

pub struct Setup;

impl Setup {
    pub async fn setup_config(path: Option<PathBuf>) -> Result<Config> {
        if is_configuration_setup() {
            return Ok(load_configuration(None::<&Path>).await);
        }

        if let Some(p) = path {
            return Ok(load_configuration(Some(p)).await);
        }

        Err(anyhow!(
            "configuration is not set up and no path was provided"
        ))
    }

    pub async fn setup_services(
        config: &Config,
    ) -> Result<(
        BookService<BookSqlite, LocalFileStorage>,
        CollectionService<CollectionSqlite>,
        FeedService<FeedSqlite>,
    )> {
        let db_path = config.storage.db_path.to_string_lossy().to_string();
        let pool = create_file_database(&db_path).await?;

        init_feeds_database(&pool).await?;

        let book_repo = BookSqlite::new(pool.clone());
        let collection_repo = CollectionSqlite::new(pool.clone());
        let file_repo = LocalFileStorage::new(PathBuf::from(&config.books.books_dir));

        let feed_repo = FeedSqlite::with_pool(&pool);
        let feed_store = FeedStore::new(config.storage.feeds_path.clone());

        Ok((
            BookService::new(book_repo, file_repo),
            CollectionService::new(collection_repo),
            FeedService::new(feed_repo, feed_store),
        ))
    }
}

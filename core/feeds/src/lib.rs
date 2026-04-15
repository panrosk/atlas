pub mod converter;
pub mod domain;
pub mod extractor;
pub mod fetcher;
pub mod formats;
pub mod repository;
pub mod services;
pub mod store;

pub use domain::{ArticleSummary, FeedMetadata};
pub use repository::{FeedRepository, FeedSqlite, init_database};
pub use services::FeedService;
pub use store::{FeedStore, FetchResult, derive_article_slug, open_article};

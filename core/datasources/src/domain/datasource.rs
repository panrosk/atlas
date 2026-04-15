use serde::{Deserialize, Serialize};
use std::fmt;
use std::fmt::Debug;
use std::str::FromStr;
use strum_macros::EnumIter;

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, EnumIter)]
pub enum DataSourceType {
    Book,
    Website,
    RSSFeed,
    Other,
    SocialMedia,
    Podcast,
}

impl fmt::Display for DataSourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            DataSourceType::Book => "Book",
            DataSourceType::Website => "Website",
            DataSourceType::RSSFeed => "RSSFeed",
            DataSourceType::Other => "Other",
            DataSourceType::SocialMedia => "SocialMedia",
            DataSourceType::Podcast => "Podcast",
        };
        write!(f, "{}", s)
    }
}

impl FromStr for DataSourceType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "book" => Ok(DataSourceType::Book),
            "website" => Ok(DataSourceType::Website),
            "rssfeed" | "rss" => Ok(DataSourceType::RSSFeed),
            "other" => Ok(DataSourceType::Other),
            "socialmedia" | "social" => Ok(DataSourceType::SocialMedia),
            "podcast" => Ok(DataSourceType::Podcast),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DataSource {
    Book {
        id: uuid::Uuid,
        title: String,
        author: String,
        cover: Option<String>,
    },
    Website {
        id: uuid::Uuid,
        url: String,
        title: Option<String>,
    },
    RSSFeed {
        id: uuid::Uuid,
        feed_url: String,
        episode_title: Option<String>,
    },
    SocialMedia {
        id: uuid::Uuid,
        platform: String,
        username: Option<String>,
    },
    Podcast {
        id: uuid::Uuid,
        episode_title: String,
        show_name: String,
    },
    Other {
        id: uuid::Uuid,
    },
}

impl DataSource {
    pub fn new_book(title: String, author: String, cover: Option<String>) -> Self {
        Self::Book {
            id: uuid::Uuid::new_v4(),
            title,
            author,
            cover,
        }
    }

    pub fn new_website(url: String, title: Option<String>) -> Self {
        Self::Website {
            id: uuid::Uuid::new_v4(),
            url,
            title,
        }
    }

    pub fn new_rss_feed(feed_url: String, episode_title: Option<String>) -> Self {
        Self::RSSFeed {
            id: uuid::Uuid::new_v4(),
            feed_url,
            episode_title,
        }
    }

    pub fn new_social_media(platform: String, username: Option<String>) -> Self {
        Self::SocialMedia {
            id: uuid::Uuid::new_v4(),
            platform,
            username,
        }
    }

    pub fn new_podcast(episode_title: String, show_name: String) -> Self {
        Self::Podcast {
            id: uuid::Uuid::new_v4(),
            episode_title,
            show_name,
        }
    }

    pub fn new_other() -> Self {
        Self::Other {
            id: uuid::Uuid::new_v4(),
        }
    }

    pub fn get_data_source_type(&self) -> DataSourceType {
        match self {
            DataSource::Book { .. } => DataSourceType::Book,
            DataSource::Website { .. } => DataSourceType::Website,
            DataSource::RSSFeed { .. } => DataSourceType::RSSFeed,
            DataSource::SocialMedia { .. } => DataSourceType::SocialMedia,
            DataSource::Podcast { .. } => DataSourceType::Podcast,
            DataSource::Other { .. } => DataSourceType::Other,
        }
    }

    pub fn get_data_source_id(&self) -> uuid::Uuid {
        match self {
            DataSource::Book { id, .. }
            | DataSource::Website { id, .. }
            | DataSource::RSSFeed { id, .. }
            | DataSource::SocialMedia { id, .. }
            | DataSource::Podcast { id, .. }
            | DataSource::Other { id, .. } => *id,
        }
    }
}

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::book::BookId;

pub type CollectionId = Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Collection {
    pub id: CollectionId,
    pub name: String,
    pub description: Option<String>,
    pub parent_id: Option<CollectionId>,
    pub sort_order: i32,
    pub color: Option<String>, // Hex color code for UI
    pub icon: Option<String>,  // Icon identifier
    pub created_date: DateTime<Utc>,
    pub modified_date: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookCollection {
    pub book_id: BookId,
    pub collection_id: CollectionId,
    pub added_date: DateTime<Utc>,
    pub sort_order: Option<i32>, // Custom order within the collection
}

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::path::PathBuf;
use uuid::Uuid;

use super::collection::CollectionId;

pub type BookId = Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Book {
    pub id: BookId,
    pub title: String,
    pub author: Option<String>,
    pub isbn: Option<String>,
    pub source_type: SourceType,
    pub format: BookFormat,
    pub metadata: BookMetadata,
    pub collections: Vec<CollectionId>,
    pub tags: Vec<String>,
    pub read_status: ReadStatus,
    pub progress: Option<ReadingProgress>,
    pub device_ids: Vec<Uuid>,
    pub added_date: DateTime<Utc>,
    pub modified_date: DateTime<Utc>,
    pub started_date: Option<DateTime<Utc>>,
    pub finished_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookMetadata {
    pub publisher: Option<String>,
    pub publication_date: Option<NaiveDate>,
    pub edition: Option<String>,
    pub language: Option<String>,

    // Content info
    pub page_count: Option<u32>,
    pub word_count: Option<u64>,
    pub description: Option<String>,
    pub genre: Vec<String>,
    pub categories: Vec<String>,

    // Visual
    pub cover_url: Option<String>,
    pub cover_path: Option<PathBuf>,

    pub rating: Option<u8>, // 1-5 stars
    pub review: Option<String>,
    pub notes: Option<String>,

    pub series_name: Option<String>,
    pub series_position: Option<f32>, // e.g., 1.5 for novellas between books

    pub file_path: Option<PathBuf>,
    pub file_size: Option<u64>,
    pub file_hash: Option<String>,
    pub abf_package_path: Option<PathBuf>,
    pub custom_fields: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SourceType {
    Kindle,
    AppleBooks,
    Kobo,
    GooglePlay,
    PDF,
    Web,
    Manual,
    Import(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BookFormat {
    EPUB,
    MOBI,
    AZW3,
    PDF,
    HTML,
    Markdown,
    PlainText,
    DJVU,
    CBZ,
    CBR,
    ABF, // Atlas Book Format - canonical internal format
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ReadStatus {
    ToRead,
    Reading,
    Finished,
    Abandoned,
    Reference, // For reference books that aren't "read" linearly
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadingProgress {
    pub current_location: String, // Page, chapter, or position
    pub progress_percent: f32,    // 0.0 - 100.0
    pub last_read_date: DateTime<Utc>,
    pub time_spent_minutes: u64,
}

impl fmt::Display for BookFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            BookFormat::EPUB => "EPUB",
            BookFormat::MOBI => "MOBI",
            BookFormat::AZW3 => "AZW3",
            BookFormat::PDF => "PDF",
            BookFormat::HTML => "HTML",
            BookFormat::Markdown => "Markdown",
            BookFormat::PlainText => "Plain Text",
            BookFormat::DJVU => "DJVU",
            BookFormat::CBZ => "CBZ",
            BookFormat::CBR => "CBR",
            BookFormat::ABF => "ABF",
            BookFormat::Unknown => "Unknown",
        };
        write!(f, "{}", s)
    }
}

impl fmt::Display for ReadStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            ReadStatus::ToRead => "To Read",
            ReadStatus::Reading => "Reading",
            ReadStatus::Finished => "Finished",
            ReadStatus::Abandoned => "Abandoned",
            ReadStatus::Reference => "Reference",
        };
        write!(f, "{}", s)
    }
}

impl fmt::Display for SourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SourceType::Kindle => write!(f, "Kindle"),
            SourceType::AppleBooks => write!(f, "Apple Books"),
            SourceType::Kobo => write!(f, "Kobo"),
            SourceType::GooglePlay => write!(f, "Google Play"),
            SourceType::PDF => write!(f, "PDF"),
            SourceType::Web => write!(f, "Web"),
            SourceType::Manual => write!(f, "Manual"),
            SourceType::Import(src) => write!(f, "Import({})", src),
        }
    }
}

impl fmt::Display for ReadingProgress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:.1}% at {} ({} min read)",
            self.progress_percent, self.current_location, self.time_spent_minutes
        )
    }
}

impl fmt::Display for Book {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Title:   {}", self.title)?;
        if let Some(author) = &self.author {
            writeln!(f, "Author:  {}", author)?;
        }
        if let Some(isbn) = &self.isbn {
            writeln!(f, "ISBN:    {}", isbn)?;
        }
        writeln!(f, "Format:  {}", self.format)?;
        writeln!(f, "Source:  {}", self.source_type)?;
        writeln!(f, "Status:  {}", self.read_status)?;

        // Metadata
        let m = &self.metadata;
        if let Some(publisher) = &m.publisher {
            writeln!(f, "Publisher: {}", publisher)?;
        }
        if let Some(date) = &m.publication_date {
            writeln!(f, "Published: {}", date)?;
        }
        if let Some(edition) = &m.edition {
            writeln!(f, "Edition:   {}", edition)?;
        }
        if let Some(lang) = &m.language {
            writeln!(f, "Language:  {}", lang)?;
        }
        if let Some(pages) = m.page_count {
            writeln!(f, "Pages:     {}", pages)?;
        }
        if let Some(words) = m.word_count {
            writeln!(f, "Words:     {}", words)?;
        }
        if let Some(series) = &m.series_name {
            if let Some(pos) = m.series_position {
                writeln!(f, "Series:    {} #{}", series, pos)?;
            } else {
                writeln!(f, "Series:    {}", series)?;
            }
        }
        if !m.genre.is_empty() {
            writeln!(f, "Genre:     {}", m.genre.join(", "))?;
        }
        if !m.categories.is_empty() {
            writeln!(f, "Categories: {}", m.categories.join(", "))?;
        }
        if let Some(rating) = m.rating {
            writeln!(f, "Rating:    {}/5", rating)?;
        }
        if let Some(desc) = &m.description {
            writeln!(f, "Description: {}", desc)?;
        }
        if let Some(review) = &m.review {
            writeln!(f, "Review:    {}", review)?;
        }
        if let Some(notes) = &m.notes {
            writeln!(f, "Notes:     {}", notes)?;
        }
        if let Some(path) = &m.file_path {
            writeln!(f, "File:      {}", path.display())?;
        }
        if let Some(size) = m.file_size {
            writeln!(f, "Size:      {} bytes", size)?;
        }

        // Reading progress
        if let Some(progress) = &self.progress {
            writeln!(f, "Progress:  {}", progress)?;
        }
        if let Some(started) = self.started_date {
            writeln!(f, "Started:   {}", started.format("%Y-%m-%d"))?;
        }
        if let Some(finished) = self.finished_date {
            writeln!(f, "Finished:  {}", finished.format("%Y-%m-%d"))?;
        }
        if !self.tags.is_empty() {
            writeln!(f, "Tags:      {}", self.tags.join(", "))?;
        }
        write!(f, "Added:     {}", self.added_date.format("%Y-%m-%d"))
    }
}

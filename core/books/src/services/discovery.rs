use anyhow::{Context, Result};
use regex::Regex;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::domain::book::{BookFormat, BookMetadata};
use crate::utils::file::get_file_extension;

fn strip_html_tags(s: &str) -> String {
    let re = Regex::new(r"<[^>]+>").expect("valid regex");
    let stripped = re.replace_all(s, "");
    // Collapse whitespace left by removed tags
    stripped.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A book discovered in the file system
#[derive(Debug, Clone)]
pub struct DiscoveredBook {
    pub file_path: PathBuf,
    pub format: BookFormat,
    pub suggested_title: String,
    pub suggested_author: Option<String>,
    pub suggested_isbn: Option<String>,
    pub metadata: BookMetadata,
}

/// Service for discovering books in a directory
pub struct BookDiscovery {
    supported_formats: Vec<String>,
    covers_dir: Option<PathBuf>,
}

impl BookDiscovery {
    /// Create a new BookDiscovery instance
    pub fn new() -> Self {
        Self {
            supported_formats: vec![
                "epub".to_string(),
                "abf".to_string(),
                "pdf".to_string(),
                "mobi".to_string(),
                "azw3".to_string(),
                "txt".to_string(),
                "md".to_string(),
                "html".to_string(),
                "djvu".to_string(),
                "cbz".to_string(),
                "cbr".to_string(),
            ],
            covers_dir: None,
        }
    }

    /// Create a new BookDiscovery instance with a covers directory
    ///
    /// If provided, cover images will be extracted and saved to this directory
    pub fn with_covers_dir(covers_dir: PathBuf) -> Self {
        Self {
            supported_formats: vec![
                "epub".to_string(),
                "abf".to_string(),
                "pdf".to_string(),
                "mobi".to_string(),
                "azw3".to_string(),
                "txt".to_string(),
                "md".to_string(),
                "html".to_string(),
                "djvu".to_string(),
                "cbz".to_string(),
                "cbr".to_string(),
            ],
            covers_dir: Some(covers_dir),
        }
    }

    /// Scan a directory for book files
    ///
    /// # Arguments
    /// * `dir_path` - Directory to scan
    /// * `recursive` - Whether to scan subdirectories
    ///
    /// # Returns
    /// Vector of discovered books
    pub async fn scan_directory(
        &self,
        dir_path: &Path,
        recursive: bool,
    ) -> Result<Vec<DiscoveredBook>> {
        if !dir_path.exists() {
            return Ok(vec![]);
        }

        if !dir_path.is_dir() {
            return Err(anyhow::anyhow!("Path is not a directory: {:?}", dir_path));
        }

        let mut discovered_books = Vec::new();

        let walker = if recursive {
            WalkDir::new(dir_path).follow_links(true)
        } else {
            WalkDir::new(dir_path).max_depth(1).follow_links(true)
        };

        for entry in walker.into_iter().filter_map(|e| e.ok()) {
            let path = entry.path();

            // Skip directories and hidden files
            if path.is_dir()
                || path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| s.starts_with('.'))
                    .unwrap_or(false)
            {
                continue;
            }

            // Check if file has a supported extension
            if let Some(ext) = get_file_extension(path) {
                if self.supported_formats.contains(&ext) {
                    if let Ok(discovered) = self.process_file(path).await {
                        discovered_books.push(discovered);
                    }
                }
            }
        }

        Ok(discovered_books)
    }

    /// Process a single file and extract metadata
    pub async fn process_file(&self, file_path: &Path) -> Result<DiscoveredBook> {
        let format = self.detect_format(file_path)?;

        // Extract metadata based on format
        let (suggested_title, suggested_author, suggested_isbn, metadata) = match format {
            BookFormat::EPUB => self.extract_epub_metadata(file_path).await?,
            BookFormat::PDF => self.extract_pdf_metadata(file_path).await?,
            _ => self.extract_basic_metadata(file_path).await?,
        };

        Ok(DiscoveredBook {
            file_path: file_path.to_path_buf(),
            format,
            suggested_title,
            suggested_author,
            suggested_isbn,
            metadata,
        })
    }

    /// Detect book format from file extension
    fn detect_format(&self, file_path: &Path) -> Result<BookFormat> {
        let ext = get_file_extension(file_path)
            .ok_or_else(|| anyhow::anyhow!("File has no extension"))?;

        let format = match ext.as_str() {
            "epub" => BookFormat::EPUB,
            "abf" => BookFormat::ABF,
            "pdf" => BookFormat::PDF,
            "mobi" => BookFormat::MOBI,
            "azw3" => BookFormat::AZW3,
            "txt" => BookFormat::PlainText,
            "md" => BookFormat::Markdown,
            "html" | "htm" => BookFormat::HTML,
            "djvu" => BookFormat::DJVU,
            "cbz" => BookFormat::CBZ,
            "cbr" => BookFormat::CBR,
            _ => BookFormat::Unknown,
        };

        Ok(format)
    }

    /// Extract metadata from EPUB file
    async fn extract_epub_metadata(
        &self,
        file_path: &Path,
    ) -> Result<(String, Option<String>, Option<String>, BookMetadata)> {
        // Try to open and read EPUB metadata
        match epub::doc::EpubDoc::new(file_path) {
            Ok(mut doc) => {
                let title = doc
                    .mdata("title")
                    .map(|item| item.value.clone())
                    .unwrap_or_else(|| self.title_from_filename(file_path));

                let author = doc.mdata("creator").map(|item| item.value.clone());

                let publisher = doc.mdata("publisher").map(|item| item.value.clone());
                let language = doc.mdata("language").map(|item| item.value.clone());
                let description = doc.mdata("description").map(|item| item.value.clone());

                // Extract ISBN from metadata
                let isbn = doc
                    .mdata("identifier")
                    .map(|item| item.value.clone())
                    .and_then(|id| self.extract_isbn_from_string(&id));

                // Extract and save cover image if covers_dir is set
                let cover_path = if let Some(ref covers_dir) = self.covers_dir {
                    self.extract_epub_cover(&mut doc, covers_dir, &title)
                        .await
                        .ok()
                } else {
                    None
                };

                let mut metadata = BookMetadata {
                    publisher,
                    publication_date: None,
                    edition: None,
                    language,
                    page_count: None,
                    word_count: None,
                    description,
                    genre: vec![],
                    categories: vec![],
                    cover_url: None,
                    cover_path,
                    rating: None,
                    review: None,
                    notes: None,
                    series_name: None,
                    series_position: None,
                    file_path: Some(file_path.to_path_buf()),
                    file_size: None,
                    file_hash: None,
                    abf_package_path: None,
                    custom_fields: Default::default(),
                };

                // Get file size
                if let Ok(file_metadata) = std::fs::metadata(file_path) {
                    metadata.file_size = Some(file_metadata.len());
                }

                Ok((title, author.clone(), isbn, metadata))
            }
            Err(_) => {
                // If EPUB parsing fails, fall back to filename-based metadata
                self.extract_basic_metadata(file_path).await
            }
        }
    }

    /// Extract cover image from EPUB
    async fn extract_epub_cover(
        &self,
        doc: &mut epub::doc::EpubDoc<std::io::BufReader<std::fs::File>>,
        covers_dir: &Path,
        title: &str,
    ) -> Result<PathBuf> {
        // Create covers directory if it doesn't exist
        std::fs::create_dir_all(covers_dir).context("Failed to create covers directory")?;

        // Get cover data from EPUB
        let (cover_data, _) = doc.get_cover().context("No cover found in EPUB")?;

        // Generate cover filename from sanitized title
        let sanitized_title = crate::utils::file::sanitize_filename(title, "jpg");
        let cover_path = covers_dir.join(&sanitized_title);

        // Save cover image
        tokio::fs::write(&cover_path, &cover_data)
            .await
            .context("Failed to save cover image")?;

        Ok(cover_path)
    }

    /// Extract metadata from PDF file
    async fn extract_pdf_metadata(
        &self,
        file_path: &Path,
    ) -> Result<(String, Option<String>, Option<String>, BookMetadata)> {
        // Try to open and read PDF metadata
        match lopdf::Document::load(file_path) {
            Ok(doc) => {
                // Try to get the info dictionary
                let mut title: Option<String> = None;
                let mut author: Option<String> = None;

                // Try to extract title and author from trailer/info
                if let Ok(info_dict) = doc
                    .trailer
                    .get(b"Info")
                    .and_then(|info_ref| info_ref.as_reference())
                    .and_then(|r| doc.get_object(r))
                    .and_then(|obj| obj.as_dict())
                {
                    // Extract title
                    if let Ok(title_obj) = info_dict.get(b"Title") {
                        if let Ok(title_str) = title_obj.as_string() {
                            title = Some(title_str.to_string());
                        }
                    }

                    // Extract author
                    if let Ok(author_obj) = info_dict.get(b"Author") {
                        if let Ok(author_str) = author_obj.as_string() {
                            author = Some(author_str.to_string());
                        }
                    }
                }

                let title = title.unwrap_or_else(|| self.title_from_filename(file_path));

                // Get page count
                let page_count = doc.get_pages().len() as u32;

                let mut metadata = BookMetadata {
                    publisher: None,
                    publication_date: None,
                    edition: None,
                    language: None,
                    page_count: Some(page_count),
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
                    file_path: Some(file_path.to_path_buf()),
                    file_size: None,
                    file_hash: None,
                    abf_package_path: None,
                    custom_fields: Default::default(),
                };

                // Get file size
                if let Ok(file_metadata) = std::fs::metadata(file_path) {
                    metadata.file_size = Some(file_metadata.len());
                }

                Ok((title, author, None, metadata))
            }
            Err(_) => {
                // If PDF parsing fails, fall back to filename-based metadata
                self.extract_basic_metadata(file_path).await
            }
        }
    }

    /// Extract basic metadata from filename
    async fn extract_basic_metadata(
        &self,
        file_path: &Path,
    ) -> Result<(String, Option<String>, Option<String>, BookMetadata)> {
        // Try to parse filename for author and title
        let (title, author) = self.parse_filename_for_metadata(file_path);

        let mut metadata = BookMetadata {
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
            file_path: Some(file_path.to_path_buf()),
            file_size: None,
            file_hash: None,
            abf_package_path: None,
            custom_fields: Default::default(),
        };

        // Get file size
        if let Ok(file_metadata) = std::fs::metadata(file_path) {
            metadata.file_size = Some(file_metadata.len());
        }

        Ok((title, author, None, metadata))
    }

    /// Parse filename for author and title
    ///
    /// Supports common patterns:
    /// - "Author Name - Book Title.ext"
    /// - "Book Title by Author Name.ext"
    /// - "Title (Author).ext"
    fn parse_filename_for_metadata(&self, file_path: &Path) -> (String, Option<String>) {
        let filename = file_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Unknown Book");

        // Pattern 1: "Author - Title"
        if let Some(captures) = Regex::new(r"^(.+?)\s*-\s*(.+)$")
            .ok()
            .and_then(|re| re.captures(filename))
        {
            let author = captures.get(1).map(|m| m.as_str().trim().to_string());
            let title = captures
                .get(2)
                .map(|m| m.as_str().trim().to_string())
                .unwrap_or_else(|| filename.to_string());
            return (title, author);
        }

        // Pattern 2: "Title by Author"
        if let Some(captures) = Regex::new(r"^(.+?)\s+by\s+(.+)$")
            .ok()
            .and_then(|re| re.captures(filename))
        {
            let title = captures
                .get(1)
                .map(|m| m.as_str().trim().to_string())
                .unwrap_or_else(|| filename.to_string());
            let author = captures.get(2).map(|m| m.as_str().trim().to_string());
            return (title, author);
        }

        // Pattern 3: "Title (Author)"
        if let Some(captures) = Regex::new(r"^(.+?)\s*\((.+?)\)$")
            .ok()
            .and_then(|re| re.captures(filename))
        {
            let title = captures
                .get(1)
                .map(|m| m.as_str().trim().to_string())
                .unwrap_or_else(|| filename.to_string());
            let author = captures.get(2).map(|m| m.as_str().trim().to_string());
            return (title, author);
        }

        // Default: just use filename as title
        (filename.to_string(), None)
    }

    /// Extract ISBN from a string (handles ISBN-10 and ISBN-13)
    fn extract_isbn_from_string(&self, text: &str) -> Option<String> {
        // Remove common prefixes
        let cleaned = text
            .replace("urn:isbn:", "")
            .replace("ISBN:", "")
            .replace("isbn:", "");

        // Try ISBN-13 pattern
        if let Some(captures) =
            Regex::new(r"(?:ISBN[:\s]?)?(\d{3}[- ]?\d{1}[- ]?\d{3}[- ]?\d{5}[- ]?[\dX])")
                .ok()
                .and_then(|re| re.captures(&cleaned))
        {
            if let Some(isbn) = captures.get(1) {
                return Some(isbn.as_str().replace(['-', ' '], ""));
            }
        }

        // Try ISBN-10 pattern
        if let Some(captures) = Regex::new(r"(?:ISBN[:\s]?)?(\d{1}[- ]?\d{3}[- ]?\d{5}[- ]?[\dX])")
            .ok()
            .and_then(|re| re.captures(&cleaned))
        {
            if let Some(isbn) = captures.get(1) {
                return Some(isbn.as_str().replace(['-', ' '], ""));
            }
        }

        None
    }

    /// Extract title from filename (fallback)
    fn title_from_filename(&self, file_path: &Path) -> String {
        file_path
            .file_stem()
            .and_then(|s| s.to_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| "Unknown Book".to_string())
    }

    /// Check if a file is a supported book format
    pub fn is_supported_format(&self, file_path: &Path) -> bool {
        get_file_extension(file_path)
            .map(|ext| self.supported_formats.contains(&ext))
            .unwrap_or(false)
    }
}

impl Default for BookDiscovery {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_scan_empty_directory() {
        let temp_dir = TempDir::new().unwrap();
        let discovery = BookDiscovery::new();

        let books = discovery
            .scan_directory(temp_dir.path(), false)
            .await
            .unwrap();
        assert_eq!(books.len(), 0);
    }

    #[tokio::test]
    async fn test_scan_directory_with_books() {
        let temp_dir = TempDir::new().unwrap();

        // Create test files
        File::create(temp_dir.path().join("book1.epub")).unwrap();
        File::create(temp_dir.path().join("book2.pdf")).unwrap();
        File::create(temp_dir.path().join("not-a-book.txt")).unwrap();
        File::create(temp_dir.path().join("README.md")).unwrap();

        let discovery = BookDiscovery::new();
        let books = discovery
            .scan_directory(temp_dir.path(), false)
            .await
            .unwrap();

        // Should find epub, pdf, txt, and md files
        assert_eq!(books.len(), 4);
    }

    #[tokio::test]
    async fn test_detect_format() {
        let discovery = BookDiscovery::new();

        assert!(matches!(
            discovery.detect_format(Path::new("book.epub")).unwrap(),
            BookFormat::EPUB
        ));
        assert!(matches!(
            discovery.detect_format(Path::new("book.pdf")).unwrap(),
            BookFormat::PDF
        ));
        assert!(matches!(
            discovery.detect_format(Path::new("book.mobi")).unwrap(),
            BookFormat::MOBI
        ));
    }

    #[test]
    fn test_is_supported_format() {
        let discovery = BookDiscovery::new();

        assert!(discovery.is_supported_format(Path::new("book.epub")));
        assert!(discovery.is_supported_format(Path::new("book.pdf")));
        assert!(!discovery.is_supported_format(Path::new("image.jpg")));
        assert!(!discovery.is_supported_format(Path::new("document.docx")));
    }

    #[test]
    fn test_title_from_filename() {
        let discovery = BookDiscovery::new();

        assert_eq!(
            discovery.title_from_filename(Path::new("My Great Book.epub")),
            "My Great Book"
        );
        assert_eq!(
            discovery.title_from_filename(Path::new("/path/to/book.pdf")),
            "book"
        );
    }
}

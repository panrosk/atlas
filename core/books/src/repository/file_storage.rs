use anyhow::{Context, Result};
use async_trait::async_trait;
use std::fs;
use std::path::{Path, PathBuf};

use crate::domain::book::BookFormat;
use crate::repository::FileRepository;
use crate::utils::file::{calculate_file_hash, get_file_extension, sanitize_filename};

/// Local filesystem implementation of FileRepository
///
/// Stores book files in a flat directory structure using sanitized book titles as filenames
pub struct LocalFileStorage {
    books_dir: PathBuf,
}

impl LocalFileStorage {
    /// Create a new LocalFileStorage instance
    ///
    /// # Arguments
    ///
    /// * `books_dir` - Path to the directory where book files will be stored
    ///
    /// # Example
    ///
    /// ```no_run
    /// use books::repository::LocalFileStorage;
    /// use std::path::PathBuf;
    ///
    /// let storage = LocalFileStorage::new(PathBuf::from("/home/user/atlas/books"));
    /// ```
    pub fn new(books_dir: PathBuf) -> Self {
        Self { books_dir }
    }

    /// Alternative constructor that clones a PathBuf reference
    ///
    /// # Arguments
    ///
    /// * `books_dir` - Reference to the path where book files will be stored
    pub fn with_books_dir(books_dir: &PathBuf) -> Self {
        Self {
            books_dir: books_dir.clone(),
        }
    }

    /// Get extension string from BookFormat
    fn format_to_extension(format: &BookFormat) -> &str {
        match format {
            BookFormat::EPUB => "epub",
            BookFormat::MOBI => "mobi",
            BookFormat::AZW3 => "azw3",
            BookFormat::PDF => "pdf",
            BookFormat::HTML => "html",
            BookFormat::Markdown => "md",
            BookFormat::PlainText => "txt",
            BookFormat::DJVU => "djvu",
            BookFormat::CBZ => "cbz",
            BookFormat::CBR => "cbr",
            BookFormat::ABF => "abf",
            BookFormat::Unknown => "book",
        }
    }

    /// Generate a unique filename if the desired one already exists
    /// Appends -2, -3, etc. until a unique name is found
    fn generate_unique_filename(&self, base_filename: &str) -> PathBuf {
        let mut candidate = self.books_dir.join(base_filename);
        let mut counter = 2;

        while candidate.exists() {
            // Split filename and extension
            let path = Path::new(base_filename);
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("book");
            let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");

            let new_filename = if ext.is_empty() {
                format!("{}-{}", stem, counter)
            } else {
                format!("{}-{}.{}", stem, counter, ext)
            };

            candidate = self.books_dir.join(new_filename);
            counter += 1;
        }

        candidate
    }
}

#[async_trait]
impl FileRepository for LocalFileStorage {
    fn books_dir(&self) -> &PathBuf {
        &self.books_dir
    }

    async fn save_book_file(
        &self,
        source_path: &Path,
        book_title: &str,
        format: &BookFormat,
    ) -> Result<(PathBuf, String, u64)> {
        if !source_path.exists() {
            return Err(anyhow::anyhow!(
                "Source file does not exist: {}",
                source_path.display()
            ));
        }

        let hash =
            calculate_file_hash(source_path).context("Failed to calculate hash of source file")?;

        if !self.books_dir.exists() {
            fs::create_dir_all(&self.books_dir).context("Failed to create books directory")?;
        }

        let extension = get_file_extension(source_path)
            .unwrap_or_else(|| Self::format_to_extension(format).to_string());

        // Sanitize title to create filename
        let sanitized_filename = sanitize_filename(book_title, &extension);

        let dest_path = self.generate_unique_filename(&sanitized_filename);

        // Copy file to destination
        fs::copy(source_path, &dest_path).context("Failed to copy book file to Atlas directory")?;

        // Get file size
        let file_size = fs::metadata(&dest_path)
            .context("Failed to get file metadata")?
            .len();

        Ok((dest_path, hash, file_size))
    }

    async fn delete_file(&self, file_path: &Path) -> Result<()> {
        if file_path.exists() {
            fs::remove_file(file_path).context("Failed to delete book file")?;
        }
        Ok(())
    }

    async fn exists(&self, file_path: &Path) -> Result<bool> {
        Ok(file_path.exists())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::{NamedTempFile, TempDir};

    async fn setup_storage() -> (LocalFileStorage, TempDir) {
        let temp_dir = TempDir::new().unwrap();
        let storage = LocalFileStorage::new(temp_dir.path().to_path_buf());
        (storage, temp_dir)
    }

    #[tokio::test]
    async fn test_save_book_file() -> Result<()> {
        let (storage, _temp_dir) = setup_storage().await;

        // Create a test file
        let mut source_file = NamedTempFile::new()?;
        source_file.write_all(b"Test book content")?;

        let (dest_path, hash, size) = storage
            .save_book_file(source_file.path(), "Test Book", &BookFormat::EPUB)
            .await?;

        assert!(dest_path.exists());
        assert!(dest_path.to_str().unwrap().contains("test-book.epub"));
        assert!(!hash.is_empty());
        assert_eq!(size, 17); // "Test book content".len()

        Ok(())
    }

    // Note: Deduplication is now handled at the service layer via database lookup
    // This test was removed as FileRepository no longer handles deduplication

    #[tokio::test]
    async fn test_save_file_with_same_title_different_content() -> Result<()> {
        let (storage, _temp_dir) = setup_storage().await;

        // Create first file
        let mut source_file1 = NamedTempFile::new()?;
        source_file1.write_all(b"First book content")?;

        // Create second file with different content
        let mut source_file2 = NamedTempFile::new()?;
        source_file2.write_all(b"Second book content - different")?;

        // Save both files with same title
        let (path1, _, _) = storage
            .save_book_file(source_file1.path(), "Test Book", &BookFormat::EPUB)
            .await?;

        let (path2, _, _) = storage
            .save_book_file(source_file2.path(), "Test Book", &BookFormat::EPUB)
            .await?;

        // Should have different paths (filename conflict resolution)
        assert_ne!(path1, path2);
        assert!(path1.to_str().unwrap().contains("test-book.epub"));
        assert!(path2.to_str().unwrap().contains("test-book-2.epub"));

        Ok(())
    }

    // Note: find_by_hash was removed - deduplication now handled at service layer via database

    #[tokio::test]
    async fn test_delete_file() -> Result<()> {
        let (storage, _temp_dir) = setup_storage().await;

        // Create and save a test file
        let mut source_file = NamedTempFile::new()?;
        source_file.write_all(b"Test book content")?;

        let (dest_path, _, _) = storage
            .save_book_file(source_file.path(), "Test Book", &BookFormat::EPUB)
            .await?;

        assert!(dest_path.exists());

        // Delete the file
        storage.delete_file(&dest_path).await?;
        assert!(!dest_path.exists());

        Ok(())
    }

    #[tokio::test]
    async fn test_exists() -> Result<()> {
        let (storage, _temp_dir) = setup_storage().await;

        // Create and save a test file
        let mut source_file = NamedTempFile::new()?;
        source_file.write_all(b"Test book content")?;

        let (dest_path, _, _) = storage
            .save_book_file(source_file.path(), "Test Book", &BookFormat::EPUB)
            .await?;

        assert!(storage.exists(&dest_path).await?);

        storage.delete_file(&dest_path).await?;
        assert!(!storage.exists(&dest_path).await?);

        Ok(())
    }

    #[tokio::test]
    async fn test_unicode_filename() -> Result<()> {
        let (storage, _temp_dir) = setup_storage().await;

        let mut source_file = NamedTempFile::new()?;
        source_file.write_all(b"Test content")?;

        let (dest_path, _, _) = storage
            .save_book_file(
                source_file.path(),
                "El Señor de los Anillos",
                &BookFormat::EPUB,
            )
            .await?;

        assert!(dest_path.exists());
        assert!(
            dest_path
                .to_str()
                .unwrap()
                .contains("el-señor-de-los-anillos.epub")
        );

        Ok(())
    }
}

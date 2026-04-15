use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Sanitize a book title to create a valid filename
///
/// Converts the title to lowercase, replaces spaces and special characters
/// with hyphens, while preserving Unicode letters and numbers.
///
/// # Examples
///
/// ```
/// use books::utils::file::sanitize_filename;
///
/// let filename = sanitize_filename("My Book: A Story!", "epub");
/// assert_eq!(filename, "my-book-a-story.epub");
///
/// let filename = sanitize_filename("El Señor de los Anillos", "epub");
/// assert_eq!(filename, "el-señor-de-los-anillos.epub");
/// ```
pub fn sanitize_filename(title: &str, extension: &str) -> String {
    // Convert to lowercase and replace non-alphanumeric chars with hyphens
    // BUT preserve Unicode letters and numbers
    let sanitized: String = title
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() {
                // This includes Unicode alphanumeric characters like ñ, é, ü, etc.
                c
            } else if c.is_whitespace() {
                '-'
            } else {
                '-'
            }
        })
        .collect();

    // Remove consecutive hyphens
    let sanitized = sanitized
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");

    // Trim to reasonable length (max 100 chars for filename without extension)
    let sanitized = if sanitized.len() > 100 {
        &sanitized[..100]
    } else {
        &sanitized
    };

    // Trim trailing hyphens
    let sanitized = sanitized.trim_end_matches('-');

    // Add extension
    format!("{}.{}", sanitized, extension.trim_start_matches('.'))
}

/// Calculate SHA256 hash of a file
///
/// # Arguments
///
/// * `path` - Path to the file to hash
///
/// # Returns
///
/// Hexadecimal string representation of the SHA256 hash
///
/// # Example
///
/// ```no_run
/// use books::utils::file::calculate_file_hash;
/// use std::path::Path;
///
/// # fn main() -> anyhow::Result<()> {
/// let hash = calculate_file_hash(Path::new("book.epub"))?;
/// println!("Hash: {}", hash);
/// # Ok(())
/// # }
/// ```
pub fn calculate_file_hash<P: AsRef<Path>>(path: P) -> Result<String> {
    let mut file = File::open(path.as_ref()).context("Failed to open file for hashing")?;

    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 8192]; // 8KB buffer

    loop {
        let bytes_read = file
            .read(&mut buffer)
            .context("Failed to read file for hashing")?;

        if bytes_read == 0 {
            break;
        }

        hasher.update(&buffer[..bytes_read]);
    }

    let hash = hasher.finalize();
    Ok(format!("{:x}", hash))
}

/// Get file extension from a path
///
/// # Arguments
///
/// * `path` - Path to extract extension from
///
/// # Returns
///
/// The file extension as a lowercase string (without the dot),
/// or None if the file has no extension
///
/// # Example
///
/// ```
/// use books::utils::file::get_file_extension;
/// use std::path::Path;
///
/// let ext = get_file_extension(Path::new("book.epub"));
/// assert_eq!(ext, Some("epub".to_string()));
///
/// let ext = get_file_extension(Path::new("book.tar.gz"));
/// assert_eq!(ext, Some("gz".to_string()));
/// ```
pub fn get_file_extension<P: AsRef<Path>>(path: P) -> Option<String> {
    path.as_ref()
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|s| s.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_sanitize_filename_basic() {
        let result = sanitize_filename("My Book", "epub");
        assert_eq!(result, "my-book.epub");
    }

    #[test]
    fn test_sanitize_filename_special_chars() {
        let result = sanitize_filename("My Book: A Story!", "epub");
        assert_eq!(result, "my-book-a-story.epub");
    }

    #[test]
    fn test_sanitize_filename_multiple_spaces() {
        let result = sanitize_filename("My   Book   Title", "epub");
        assert_eq!(result, "my-book-title.epub");
    }

    #[test]
    fn test_sanitize_filename_unicode() {
        let result = sanitize_filename("El Señor de los Anillos", "epub");
        assert_eq!(result, "el-señor-de-los-anillos.epub");
    }

    #[test]
    fn test_sanitize_filename_unicode_accents() {
        let result = sanitize_filename("Café con Leche", "pdf");
        assert_eq!(result, "café-con-leche.pdf");
    }

    #[test]
    fn test_sanitize_filename_long_title() {
        let long_title = "A".repeat(150);
        let result = sanitize_filename(&long_title, "epub");
        assert!(result.len() <= 105); // 100 chars + ".epub"
    }

    #[test]
    fn test_sanitize_filename_with_dot_extension() {
        let result = sanitize_filename("Book", ".epub");
        assert_eq!(result, "book.epub");
    }

    #[test]
    fn test_get_file_extension() {
        assert_eq!(get_file_extension("book.epub"), Some("epub".to_string()));
        assert_eq!(get_file_extension("book.EPUB"), Some("epub".to_string()));
        assert_eq!(get_file_extension("book.tar.gz"), Some("gz".to_string()));
        assert_eq!(get_file_extension("book"), None);
    }

    #[test]
    fn test_calculate_file_hash() -> Result<()> {
        // Create a temporary file with known content
        let mut temp_file = NamedTempFile::new()?;
        temp_file.write_all(b"Hello, World!")?;

        let hash = calculate_file_hash(temp_file.path())?;

        // SHA256 of "Hello, World!"
        let expected = "dffd6021bb2bd5b0af676290809ec3a53191dd81c7f70a4b28688a362182986f";
        assert_eq!(hash, expected);

        Ok(())
    }

    #[test]
    fn test_calculate_file_hash_empty_file() -> Result<()> {
        let temp_file = NamedTempFile::new()?;
        let hash = calculate_file_hash(temp_file.path())?;

        // SHA256 of empty file
        let expected = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        assert_eq!(hash, expected);

        Ok(())
    }
}

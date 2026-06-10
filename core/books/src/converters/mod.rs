pub mod epub;
pub mod pdf;

pub use epub::convert_epub_to_book_content;
pub use pdf::convert_pdf_to_book_content;

/// Intermediate representation of a converted book before writing to disk.
pub struct BookContent {
    pub title: String,
    pub authors: Vec<String>,
    pub language: String,
    pub description: Option<String>,
    /// One markdown string per chapter/page.
    pub chapters: Vec<String>,
}

impl BookContent {
    /// Concatenate all chapters into a single markdown document.
    pub fn to_markdown(&self) -> String {
        self.chapters.join("\n\n---\n\n")
    }
}

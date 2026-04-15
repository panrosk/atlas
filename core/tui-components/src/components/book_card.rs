/// A card component for displaying book information (text-based)
///
/// Shows title, progress percentage, chapter info, tags, and rating
/// in a compact card layout suitable for grid displays.
use ratatui::text::Line;

#[derive(Clone)]
pub struct BookCardData {
    pub title: String,
    pub progress_percent: Option<u8>, // 0-100, None if completed
    pub progress_text: String,        // "Arc 1, Ch 1.1" or "Ch 5"
    pub tags: Vec<String>,
    pub rating: Option<f32>, // 0.0-10.0
}

impl std::fmt::Debug for BookCardData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BookCardData")
            .field("title", &self.title)
            .field("progress_percent", &self.progress_percent)
            .field("progress_text", &self.progress_text)
            .field("tags", &self.tags)
            .field("rating", &self.rating)
            .finish()
    }
}

impl BookCardData {
    pub fn new(title: String) -> Self {
        Self {
            title,
            progress_percent: None,
            progress_text: String::new(),
            tags: vec![],
            rating: None,
        }
    }

    pub fn with_progress(mut self, text: String, percent: u8) -> Self {
        self.progress_text = text;
        self.progress_percent = Some(percent.min(100));
        self
    }

    pub fn with_completed(mut self) -> Self {
        self.progress_text = "Completed".to_string();
        self.progress_percent = None;
        self
    }

    pub fn with_tags(mut self, tags: Vec<String>) -> Self {
        self.tags = tags;
        self
    }

    pub fn with_rating(mut self, rating: f32) -> Self {
        self.rating = Some(rating.clamp(0.0, 10.0));
        self
    }
}

pub struct BookCard {
    data: BookCardData,
}

impl BookCard {
    pub fn new(data: BookCardData) -> Self {
        Self { data }
    }

    /// Get book title
    pub fn title(&self) -> &str {
        &self.data.title
    }

    /// Render the text information of the card
    /// Layout:
    /// Title: Book Name
    /// Progress: 45%
    /// Chapter: Arc 1, Ch 1.1
    /// Tags: 🏷️  Web Serial
    /// Rating: ⭐ 9.2/10
    pub fn render_info(&self) -> Vec<Line<'static>> {
        let mut lines = Vec::new();

        // Title line
        let title = if self.data.title.len() > 17 {
            format!("{}…", &self.data.title[..16])
        } else {
            self.data.title.clone()
        };
        lines.push(Line::from(format!("Title: {}", title)));

        // Progress line
        let progress_str = if let Some(percent) = self.data.progress_percent {
            format!("Progress: {}%", percent)
        } else {
            "Progress: Completed ✓".to_string()
        };
        lines.push(Line::from(progress_str));

        // Chapter/Arc info
        if !self.data.progress_text.is_empty() {
            let chapter = if self.data.progress_text.len() > 17 {
                format!("{}…", &self.data.progress_text[..16])
            } else {
                self.data.progress_text.clone()
            };
            lines.push(Line::from(format!("Chapter: {}", chapter)));
        }

        // Tags line
        if !self.data.tags.is_empty() {
            let tags = self.data.tags.join(", ");
            let tags_display = if tags.len() > 17 {
                format!("{}…", &tags[..16])
            } else {
                tags
            };
            lines.push(Line::from(format!("🏷️  {}", tags_display)));
        }

        // Rating line
        if let Some(rating) = self.data.rating {
            lines.push(Line::from(format!("⭐ {:.1}/10", rating)));
        }

        lines
    }

    /// Render the entire card (no border)
    pub fn render(&self) -> Vec<Line<'static>> {
        self.render_info()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_book_card_builder() {
        let card = BookCardData::new("Worm".to_string())
            .with_progress("Arc 1, Ch 1.1".to_string(), 25)
            .with_tags(vec!["Web Serial".to_string()])
            .with_rating(9.2);

        assert_eq!(card.title, "Worm");
        assert_eq!(card.progress_text, "Arc 1, Ch 1.1");
        assert_eq!(card.progress_percent, Some(25));
        assert_eq!(card.rating, Some(9.2));
    }

    #[test]
    fn test_card_renders() {
        let data = BookCardData::new("Mistborn".to_string())
            .with_progress("Book 2, Ch 15".to_string(), 45)
            .with_tags(vec!["Fantasy".to_string()])
            .with_rating(8.5);

        let card = BookCard::new(data);
        let lines = card.render();

        assert!(!lines.is_empty());
        assert!(lines.len() >= 5); // At least some content
    }

    #[test]
    fn test_percentage_display() {
        let data = BookCardData::new("Test".to_string()).with_progress("Ch 5".to_string(), 60);

        let card = BookCard::new(data);
        let info = card.render_info();

        // Should contain "60%" not a progress bar
        let progress_line = info.iter().find(|l| l.to_string().contains("60%"));
        assert!(progress_line.is_some());
    }
}

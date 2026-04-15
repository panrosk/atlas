use datasources::domain::DataSource;
use std::fmt;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Highlight {
    id: Uuid,
    content: String,
    datasource: DataSource,
}

impl Highlight {
    /// Creates a new Highlight with an optional UUID
    /// If None is passed, a new UUID will be generated
    pub fn new(content: String, datasource: DataSource, id: Option<Uuid>) -> Self {
        Self {
            id: id.unwrap_or_else(|| Uuid::new_v4()),
            content,
            datasource,
        }
    }

    /// Get the highlight's ID
    pub fn id(&self) -> Uuid {
        self.id
    }

    /// Get the highlight's content
    pub fn content(&self) -> &str {
        &self.content
    }

    /// Get a reference to the highlight's datasource
    pub fn datasource(&self) -> &DataSource {
        &self.datasource
    }
}

impl fmt::Display for Highlight {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const MAX_WIDTH: usize = 75;
        const CARD_WIDTH: usize = 79;

        // Helper function to wrap text at word boundaries
        fn wrap_text(text: &str, max_width: usize) -> Vec<String> {
            let mut lines = Vec::new();
            let mut current_line = String::new();

            for word in text.split_whitespace() {
                if current_line.is_empty() {
                    current_line = word.to_string();
                } else if current_line.len() + 1 + word.len() <= max_width {
                    current_line.push(' ');
                    current_line.push_str(word);
                } else {
                    lines.push(current_line);
                    current_line = word.to_string();
                }
            }
            if !current_line.is_empty() {
                lines.push(current_line);
            }
            lines
        }

        // Top border with highlight icon
        writeln!(f, "┏{}┓", "━".repeat(CARD_WIDTH - 2))?;
        writeln!(f, "┃ 💡 INSIGHT{} ┃", " ".repeat(CARD_WIDTH - 13))?;
        writeln!(f, "┡{}┩", "━".repeat(CARD_WIDTH - 2))?;

        // Wrap and display content
        let wrapped_lines = wrap_text(&self.content, MAX_WIDTH);
        for line in wrapped_lines {
            let padding = MAX_WIDTH - line.len();
            writeln!(f, "│ {}{} │", line, " ".repeat(padding))?;
        }

        writeln!(f, "├{}┤", "─".repeat(CARD_WIDTH - 2))?;

        // Source information
        let source_text = match &self.datasource {
            DataSource::Book { title, author, .. } => {
                format!("📖 Source: {} by {}", title, author)
            }
            DataSource::Website { url, title, .. } => {
                if let Some(title) = title {
                    format!("🌐 Source: {} ({})", title, url)
                } else {
                    format!("🌐 Source: {}", url)
                }
            }
            DataSource::RSSFeed {
                feed_url,
                episode_title,
                ..
            } => {
                if let Some(episode_title) = episode_title {
                    format!("📡 Source: {} ({})", episode_title, feed_url)
                } else {
                    format!("📡 Source: RSS feed {}", feed_url)
                }
            }
            DataSource::SocialMedia {
                platform, username, ..
            } => {
                if let Some(username) = username {
                    format!("📱 Source: @{} on {}", username, platform)
                } else {
                    format!("📱 Source: {}", platform)
                }
            }
            DataSource::Podcast {
                episode_title,
                show_name,
                ..
            } => {
                format!("🎧 Source: \"{}\" - {}", episode_title, show_name)
            }
            DataSource::Other { .. } => "📝 Source: Other".to_string(),
        };

        // Wrap source text if it's too long
        let source_lines = wrap_text(&source_text, MAX_WIDTH);
        for line in source_lines {
            let padding = MAX_WIDTH - line.len();
            writeln!(f, "│ {}{} │", line, " ".repeat(padding))?;
        }

        writeln!(f, "└{}┘", "─".repeat(CARD_WIDTH - 2))
    }
}

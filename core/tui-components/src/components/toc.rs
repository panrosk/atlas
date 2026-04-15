/// Table of Contents component for displaying hierarchical book navigation
///
/// Shows chapters/sections in a collapsible tree with icons for:
/// - ▼/▶ Expanded/collapsed state
/// - ⭐ Favorited chapters
/// - 🔖 Bookmarked chapters
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

#[derive(Debug, Clone)]
pub struct TocItem {
    pub id: String,
    pub title: String,
    pub level: u8,
    pub children: Vec<TocItem>,
    pub is_expanded: bool,
    pub is_favorited: bool,
    pub is_bookmarked: bool,
}

impl TocItem {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            level: 0,
            children: vec![],
            is_expanded: false,
            is_favorited: false,
            is_bookmarked: false,
        }
    }

    pub fn with_level(mut self, level: u8) -> Self {
        self.level = level;
        self
    }

    pub fn with_children(mut self, children: Vec<TocItem>) -> Self {
        self.children = children;
        self
    }

    pub fn with_expanded(mut self, expanded: bool) -> Self {
        self.is_expanded = expanded;
        self
    }

    pub fn with_favorited(mut self, favorited: bool) -> Self {
        self.is_favorited = favorited;
        self
    }

    pub fn with_bookmarked(mut self, bookmarked: bool) -> Self {
        self.is_bookmarked = bookmarked;
        self
    }
}

#[derive(Debug, Clone)]
pub struct TocData {
    pub book_title: String,
    pub chapter_count: usize,
    pub items: Vec<TocItem>,
}

impl TocData {
    pub fn new(book_title: impl Into<String>, chapter_count: usize) -> Self {
        Self {
            book_title: book_title.into(),
            chapter_count,
            items: vec![],
        }
    }

    pub fn with_items(mut self, items: Vec<TocItem>) -> Self {
        self.items = items;
        self
    }
}

pub struct Toc {
    data: TocData,
    selected_index: usize,
    scroll_offset: usize,
}

impl Toc {
    pub fn new(data: TocData) -> Self {
        Self {
            data,
            selected_index: 0,
            scroll_offset: 0,
        }
    }

    pub fn select_next(&mut self) {
        let visible_count = self.get_visible_items().len();
        if visible_count > 0 && self.selected_index < visible_count - 1 {
            self.selected_index += 1;
        }
    }

    pub fn select_prev(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    pub fn toggle_expand(&mut self) {
        let visible = self.get_visible_items();
        if let Some((item_id, _)) = visible.get(self.selected_index) {
            self.toggle_item_expand(item_id.clone());
        }
    }

    fn toggle_item_expand(&mut self, target_id: String) {
        fn toggle_recursive(items: &mut [TocItem], target_id: &str) -> bool {
            for item in items.iter_mut() {
                if item.id == target_id {
                    item.is_expanded = !item.is_expanded;
                    return true;
                }
                if toggle_recursive(&mut item.children, target_id) {
                    return true;
                }
            }
            false
        }
        toggle_recursive(&mut self.data.items, &target_id);
    }

    pub fn selected_item(&self) -> Option<&TocItem> {
        let visible = self.get_visible_items();
        visible
            .get(self.selected_index)
            .and_then(|(id, _)| self.find_item_by_id(&self.data.items, id))
    }

    fn find_item_by_id<'a>(&self, items: &'a [TocItem], id: &str) -> Option<&'a TocItem> {
        for item in items {
            if item.id == id {
                return Some(item);
            }
            if let Some(found) = self.find_item_by_id(&item.children, id) {
                return Some(found);
            }
        }
        None
    }

    fn get_visible_items(&self) -> Vec<(String, u8)> {
        let mut visible = Vec::new();
        self.collect_visible(&self.data.items, &mut visible);
        visible
    }

    fn collect_visible(&self, items: &[TocItem], visible: &mut Vec<(String, u8)>) {
        for item in items {
            visible.push((item.id.clone(), item.level));
            if item.is_expanded {
                self.collect_visible(&item.children, visible);
            }
        }
    }

    fn update_scroll(&mut self, visible_height: usize) {
        if visible_height == 0 {
            return;
        }

        // Keep selected item visible by adjusting scroll
        if self.selected_index < self.scroll_offset {
            self.scroll_offset = self.selected_index;
        } else if self.selected_index >= self.scroll_offset + visible_height {
            self.scroll_offset = self.selected_index - visible_height + 1;
        }
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect) {
        // Clear the area first (for popup effect)
        frame.render_widget(Clear, area);

        // Outer block
        let outer_block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Gray));
        frame.render_widget(outer_block, area);

        // Inner area with padding
        let inner = Rect {
            x: area.x + 2,
            y: area.y + 1,
            width: area.width.saturating_sub(4),
            height: area.height.saturating_sub(2),
        };

        // Title block
        let title_block = Block::default()
            .title(" 📚 Table of Contents ")
            .title_alignment(ratatui::layout::Alignment::Center)
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan));

        let title_area = Rect {
            x: inner.x,
            y: inner.y,
            width: inner.width,
            height: 3,
        };
        frame.render_widget(title_block, title_area);

        // Book info line
        let book_title_display = if self.data.book_title.len() > 40 {
            format!("{}…", &self.data.book_title[..39])
        } else {
            self.data.book_title.clone()
        };
        let book_info = format!(
            "  {:<40} {:>6} ch",
            book_title_display, self.data.chapter_count
        );
        let book_line = Paragraph::new(book_info).style(
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        );
        let book_area = Rect {
            x: inner.x + 1,
            y: inner.y + 3,
            width: inner.width.saturating_sub(2),
            height: 1,
        };
        frame.render_widget(book_line, book_area);

        // TOC items area
        let items_start_y = inner.y + 5;
        let items_height = inner.height.saturating_sub(8) as usize;

        // Update scroll to keep selection visible
        self.update_scroll(items_height);

        let visible_items = self.get_visible_items();
        let total_items = visible_items.len();

        // Render visible items with scroll offset
        for display_idx in 0..items_height {
            let item_idx = self.scroll_offset + display_idx;
            if item_idx >= total_items {
                break;
            }

            let (item_id, level) = &visible_items[item_idx];
            if let Some(item) = self.find_item_by_id(&self.data.items, item_id) {
                let is_selected = item_idx == self.selected_index;
                let line =
                    self.render_item(item, *level, is_selected, inner.width.saturating_sub(4));

                let item_area = Rect {
                    x: inner.x + 2,
                    y: items_start_y + display_idx as u16,
                    width: inner.width.saturating_sub(4),
                    height: 1,
                };
                frame.render_widget(Paragraph::new(line), item_area);
            }
        }

        // Scroll indicator
        if total_items > items_height {
            let scroll_info = format!(
                " {}-{} of {} ",
                self.scroll_offset + 1,
                (self.scroll_offset + items_height).min(total_items),
                total_items
            );
            let scroll_area = Rect {
                x: inner.x + inner.width.saturating_sub(scroll_info.len() as u16 + 2),
                y: inner.y + inner.height.saturating_sub(3),
                width: scroll_info.len() as u16,
                height: 1,
            };
            let scroll_widget =
                Paragraph::new(scroll_info).style(Style::default().fg(Color::DarkGray));
            frame.render_widget(scroll_widget, scroll_area);
        }

        // Help bar at bottom
        let help_area = Rect {
            x: area.x,
            y: area.y + area.height - 2,
            width: area.width,
            height: 1,
        };
        let help_text = " Esc Close  ↑↓ Navigate  Enter Open  Space Toggle ";
        let help = Paragraph::new(help_text)
            .style(Style::default().fg(Color::DarkGray))
            .alignment(ratatui::layout::Alignment::Center);
        frame.render_widget(help, help_area);
    }

    fn render_item(
        &self,
        item: &TocItem,
        level: u8,
        is_selected: bool,
        width: u16,
    ) -> Line<'static> {
        let indent = "  ".repeat(level as usize);

        let expand_icon = if !item.children.is_empty() {
            if item.is_expanded {
                "▼ "
            } else {
                "▶ "
            }
        } else {
            "  "
        };

        let mut icons = String::new();
        if item.is_favorited {
            icons.push_str("⭐ ");
        }
        if item.is_bookmarked {
            icons.push_str("🔖");
        }

        let available_width = (width as usize)
            .saturating_sub(indent.len())
            .saturating_sub(expand_icon.len())
            .saturating_sub(icons.len())
            .saturating_sub(2);

        let title = if item.title.len() > available_width && available_width > 1 {
            format!("{}…", &item.title[..available_width.saturating_sub(1)])
        } else {
            item.title.clone()
        };

        let style = if is_selected {
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };

        let icon_style = Style::default().fg(Color::Yellow);

        Line::from(vec![
            Span::styled(indent, style),
            Span::styled(expand_icon.to_string(), style),
            Span::styled(title, style),
            Span::raw(" "),
            Span::styled(icons, icon_style),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_toc_item_builder() {
        let item = TocItem::new("ch1", "Chapter 1")
            .with_level(1)
            .with_favorited(true);

        assert_eq!(item.id, "ch1");
        assert_eq!(item.title, "Chapter 1");
        assert_eq!(item.level, 1);
        assert!(item.is_favorited);
    }

    #[test]
    fn test_toc_navigation() {
        let items = vec![
            TocItem::new("arc1", "Arc 1")
                .with_expanded(true)
                .with_children(vec![
                    TocItem::new("ch1", "Chapter 1").with_level(1),
                    TocItem::new("ch2", "Chapter 2").with_level(1),
                ]),
            TocItem::new("arc2", "Arc 2"),
        ];

        let data = TocData::new("Test Book", 10).with_items(items);
        let mut toc = Toc::new(data);

        assert_eq!(toc.selected_index, 0);
        toc.select_next();
        assert_eq!(toc.selected_index, 1);
        toc.select_prev();
        assert_eq!(toc.selected_index, 0);
    }

    #[test]
    fn test_visible_items() {
        let items = vec![
            TocItem::new("arc1", "Arc 1")
                .with_expanded(true)
                .with_children(vec![TocItem::new("ch1", "Chapter 1").with_level(1)]),
            TocItem::new("arc2", "Arc 2")
                .with_expanded(false)
                .with_children(vec![TocItem::new("ch2", "Chapter 2").with_level(1)]),
        ];

        let data = TocData::new("Test", 5).with_items(items);
        let toc = Toc::new(data);

        let visible = toc.get_visible_items();
        // arc1, ch1, arc2 (ch2 hidden because arc2 not expanded)
        assert_eq!(visible.len(), 3);
    }

    #[test]
    fn test_scroll_follows_selection() {
        let items: Vec<TocItem> = (0..20)
            .map(|i| TocItem::new(format!("ch{}", i), format!("Chapter {}", i + 1)))
            .collect();

        let data = TocData::new("Test", 20).with_items(items);
        let mut toc = Toc::new(data);

        // Simulate navigating down past visible area
        for _ in 0..15 {
            toc.select_next();
        }
        toc.update_scroll(10);

        // Scroll should have moved to keep selection visible
        assert!(toc.scroll_offset > 0);
        assert!(toc.selected_index >= toc.scroll_offset);
        assert!(toc.selected_index < toc.scroll_offset + 10);
    }
}

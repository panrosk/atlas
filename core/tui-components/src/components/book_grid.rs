use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

use super::book_card::{BookCard, BookCardData};

pub struct BookGrid {
    books: Vec<BookCardData>,
    selected_index: usize,
    scroll_offset: usize,
    card_width: u16,
    card_height: u16,
}

impl BookGrid {
    pub fn new(books: Vec<BookCardData>) -> Self {
        Self {
            books,
            selected_index: 0,
            scroll_offset: 0,
            card_width: 28,
            card_height: 8,
        }
    }

    pub fn with_card_size(mut self, width: u16, height: u16) -> Self {
        self.card_width = width;
        self.card_height = height;
        self
    }

    pub fn select_next(&mut self) {
        if !self.books.is_empty() {
            self.selected_index = (self.selected_index + 1) % self.books.len();
        }
    }

    pub fn select_prev(&mut self) {
        if !self.books.is_empty() {
            if self.selected_index == 0 {
                self.selected_index = self.books.len() - 1;
            } else {
                self.selected_index -= 1;
            }
        }
    }

    pub fn select_next_row(&mut self, cols: usize) {
        if !self.books.is_empty() {
            let new_index = self.selected_index + cols;
            if new_index < self.books.len() {
                self.selected_index = new_index;
            }
        }
    }

    pub fn select_prev_row(&mut self, cols: usize) {
        if !self.books.is_empty() && self.selected_index >= cols {
            self.selected_index -= cols;
        }
    }

    pub fn selected_index(&self) -> usize {
        self.selected_index
    }

    pub fn selected_book(&self) -> Option<&BookCardData> {
        self.books.get(self.selected_index)
    }

    pub fn books(&self) -> &[BookCardData] {
        &self.books
    }

    pub fn is_empty(&self) -> bool {
        self.books.is_empty()
    }

    pub fn len(&self) -> usize {
        self.books.len()
    }

    fn calculate_cols(&self, area_width: u16) -> usize {
        let cols = area_width / self.card_width;
        (cols as usize).max(1)
    }

    fn calculate_visible_rows(&self, area_height: u16) -> usize {
        let row_height = self.card_height + 1;
        (area_height / row_height) as usize
    }

    fn ensure_selected_visible(&mut self, cols: usize, visible_rows: usize) {
        let selected_row = self.selected_index / cols;

        if selected_row < self.scroll_offset {
            self.scroll_offset = selected_row;
        } else if selected_row >= self.scroll_offset + visible_rows {
            self.scroll_offset = selected_row - visible_rows + 1;
        }
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect) {
        if self.books.is_empty() {
            let empty_msg = Paragraph::new("No books in library")
                .style(Style::default().fg(Color::DarkGray))
                .block(Block::default().borders(Borders::ALL).title("Books"));
            frame.render_widget(empty_msg, area);
            return;
        }

        let cols = self.calculate_cols(area.width);
        let visible_rows = self.calculate_visible_rows(area.height);
        let gap_x: u16 = 1;
        let gap_y: u16 = 1;

        self.ensure_selected_visible(cols, visible_rows);

        let total_rows = (self.books.len() + cols - 1) / cols;
        let start_row = self.scroll_offset;
        let end_row = (start_row + visible_rows).min(total_rows);

        for row in start_row..end_row {
            for col in 0..cols {
                let i = row * cols + col;
                if i >= self.books.len() {
                    break;
                }

                let book_data = &self.books[i];
                let display_row = row - start_row;

                let x = area.x + (col as u16 * (self.card_width + gap_x));
                let y = area.y + (display_row as u16 * (self.card_height + gap_y));

                if x + self.card_width > area.x + area.width {
                    continue;
                }

                let card_area = Rect {
                    x,
                    y,
                    width: self.card_width,
                    height: self.card_height,
                };

                let is_selected = i == self.selected_index;
                self.render_card(frame, book_data, card_area, is_selected);
            }
        }

        if total_rows > visible_rows {
            self.render_scrollbar(frame, area, start_row, visible_rows, total_rows);
        }
    }

    fn render_scrollbar(
        &self,
        frame: &mut Frame,
        area: Rect,
        current_row: usize,
        visible_rows: usize,
        total_rows: usize,
    ) {
        let scrollbar_x = area.x + area.width - 1;
        let scrollbar_height = area.height.saturating_sub(2);

        if scrollbar_height == 0 || total_rows == 0 {
            return;
        }

        let thumb_height =
            ((visible_rows as f32 / total_rows as f32) * scrollbar_height as f32).max(1.0) as u16;
        let thumb_pos = ((current_row as f32 / total_rows as f32) * scrollbar_height as f32) as u16;

        for y in 0..scrollbar_height {
            let char = if y >= thumb_pos && y < thumb_pos + thumb_height {
                "█"
            } else {
                "░"
            };

            frame.render_widget(
                Paragraph::new(char).style(Style::default().fg(Color::DarkGray)),
                Rect {
                    x: scrollbar_x,
                    y: area.y + 1 + y,
                    width: 1,
                    height: 1,
                },
            );
        }
    }

    fn render_card(&self, frame: &mut Frame, data: &BookCardData, area: Rect, selected: bool) {
        let border_style = if selected {
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::DarkGray)
        };

        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(border_style)
            .title(if selected { "▶" } else { "" });

        frame.render_widget(Clear, area);
        frame.render_widget(block.clone(), area);

        let inner = block.inner(area);
        let card = BookCard::new(data.clone());
        let lines = card.render();

        let text_style = if selected {
            Style::default().fg(Color::White)
        } else {
            Style::default().fg(Color::Gray)
        };

        for (idx, line) in lines.iter().enumerate() {
            if idx as u16 >= inner.height {
                break;
            }

            let styled_line = Line::from(
                line.spans
                    .iter()
                    .map(|span| ratatui::text::Span::styled(span.content.clone(), text_style))
                    .collect::<Vec<_>>(),
            );

            frame.render_widget(
                Paragraph::new(styled_line),
                Rect {
                    x: inner.x,
                    y: inner.y + idx as u16,
                    width: inner.width,
                    height: 1,
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_book_grid_navigation() {
        let books = vec![
            BookCardData::new("Book 1".to_string()),
            BookCardData::new("Book 2".to_string()),
            BookCardData::new("Book 3".to_string()),
        ];

        let mut grid = BookGrid::new(books);
        assert_eq!(grid.selected_index(), 0);

        grid.select_next();
        assert_eq!(grid.selected_index(), 1);

        grid.select_next();
        assert_eq!(grid.selected_index(), 2);

        grid.select_next();
        assert_eq!(grid.selected_index(), 0);

        grid.select_prev();
        assert_eq!(grid.selected_index(), 2);
    }

    #[test]
    fn test_book_grid_row_navigation() {
        let books: Vec<BookCardData> = (0..6)
            .map(|i| BookCardData::new(format!("Book {}", i)))
            .collect();

        let mut grid = BookGrid::new(books);
        let cols = 3;

        grid.select_next_row(cols);
        assert_eq!(grid.selected_index(), 3);

        grid.select_prev_row(cols);
        assert_eq!(grid.selected_index(), 0);
    }

    #[test]
    fn test_empty_grid() {
        let grid = BookGrid::new(vec![]);
        assert!(grid.is_empty());
        assert_eq!(grid.len(), 0);
        assert!(grid.selected_book().is_none());
    }

    #[test]
    fn test_scroll_offset() {
        let books: Vec<BookCardData> = (0..20)
            .map(|i| BookCardData::new(format!("Book {}", i)))
            .collect();

        let mut grid = BookGrid::new(books);
        assert_eq!(grid.scroll_offset, 0);

        let cols = 3;
        let visible_rows = 2;

        for _ in 0..6 {
            grid.select_next_row(cols);
        }
        grid.ensure_selected_visible(cols, visible_rows);

        assert!(grid.scroll_offset > 0);
    }
}

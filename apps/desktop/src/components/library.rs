use books::domain::book::{Book, ReadStatus};
use books::domain::collection::Collection;
use iced::widget::image::Handle;
use iced::widget::{
    button, column, container, image, row, scrollable, text, text_input,
};
use iced::{Alignment, Border, Element, Length};

use crate::theme::{ThemeColors, ThemeMode};

// ── Messages ────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub enum LibraryMessage {
    OpenBook(Book),
    ViewModeChanged(ViewMode),
    StatusFilterChanged(StatusFilter),
    SearchQueryChanged(String),
    SortChanged(SortBy),
    BookSelected(Book),
    PanelClosed,
    AddBookPressed,
}

// ── Domain types ─────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq, Default)]
pub enum ViewMode {
    #[default]
    Grid,
    List,
    Collections,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum StatusFilter {
    #[default]
    All,
    Reading,
    ToRead,
    Finished,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum SortBy {
    #[default]
    Title,
    Author,
    DateAddedNewest,
    DateAddedOldest,
    Rating,
    Progress,
}

// ── Constants ────────────────────────────────────────────────────────────────

const CARD_WIDTH: u32 = 144;
const CARD_WIDTH_F: f32 = CARD_WIDTH as f32;

// ── Library (stateful) ───────────────────────────────────────────────────────

pub struct Library {
    pub books: Vec<(Book, Option<Handle>)>,
    pub view_mode: ViewMode,
    pub status_filter: StatusFilter,
    pub search_query: String,
    pub sort_by: SortBy,
    pub selected_book: Option<Book>,
    pub show_add_panel: bool,
    pub width: f32,
    pub theme_mode: ThemeMode,
}

impl Library {
    pub fn new(width: f32, theme_mode: ThemeMode) -> Self {
        Self {
            books: vec![],
            view_mode: ViewMode::default(),
            status_filter: StatusFilter::default(),
            search_query: String::new(),
            sort_by: SortBy::default(),
            selected_book: None,
            show_add_panel: false,
            width,
            theme_mode,
        }
    }

    pub fn set_books(&mut self, books: Vec<(Book, Option<Handle>)>) {
        self.books = books;
    }

    pub fn update(&mut self, message: LibraryMessage) -> Option<LibraryMessage> {
        match message {
            LibraryMessage::OpenBook(_) => Some(message),
            LibraryMessage::ViewModeChanged(mode) => {
                self.view_mode = mode;
                None
            }
            LibraryMessage::StatusFilterChanged(filter) => {
                self.status_filter = filter;
                None
            }
            LibraryMessage::SearchQueryChanged(q) => {
                self.search_query = q;
                None
            }
            LibraryMessage::SortChanged(sort) => {
                self.sort_by = sort;
                None
            }
            LibraryMessage::BookSelected(book) => {
                self.selected_book = Some(book);
                self.show_add_panel = false;
                None
            }
            LibraryMessage::PanelClosed => {
                self.selected_book = None;
                self.show_add_panel = false;
                None
            }
            LibraryMessage::AddBookPressed => {
                self.show_add_panel = true;
                self.selected_book = None;
                None
            }
        }
    }

    // Returns a filtered and sorted list of (book, cover) pairs
    fn apply_filters_and_sort(&self) -> Vec<&(Book, Option<Handle>)> {
        let query = self.search_query.to_lowercase();
        let mut filtered: Vec<&(Book, Option<Handle>)> = self
            .books
            .iter()
            .filter(|(book, _)| {
                // Status filter
                let status_ok = match &self.status_filter {
                    StatusFilter::All => true,
                    StatusFilter::Reading => book.read_status == ReadStatus::Reading,
                    StatusFilter::ToRead => book.read_status == ReadStatus::ToRead,
                    StatusFilter::Finished => book.read_status == ReadStatus::Finished,
                };
                // Text search
                let search_ok = if query.is_empty() {
                    true
                } else {
                    book.title.to_lowercase().contains(&query)
                        || book
                            .author
                            .as_deref()
                            .unwrap_or("")
                            .to_lowercase()
                            .contains(&query)
                };
                status_ok && search_ok
            })
            .collect();

        filtered.sort_by(|(a, _), (b, _)| match &self.sort_by {
            SortBy::Title => a.title.to_lowercase().cmp(&b.title.to_lowercase()),
            SortBy::Author => {
                let aa = a.author.as_deref().unwrap_or("").to_lowercase();
                let bb = b.author.as_deref().unwrap_or("").to_lowercase();
                aa.cmp(&bb)
            }
            SortBy::DateAddedNewest => b.added_date.cmp(&a.added_date),
            SortBy::DateAddedOldest => a.added_date.cmp(&b.added_date),
            SortBy::Rating => {
                let ra = a.metadata.rating.unwrap_or(0);
                let rb = b.metadata.rating.unwrap_or(0);
                rb.cmp(&ra)
            }
            SortBy::Progress => {
                let pa = a.progress.as_ref().map(|p| p.progress_percent).unwrap_or(0.0);
                let pb = b.progress.as_ref().map(|p| p.progress_percent).unwrap_or(0.0);
                pb.partial_cmp(&pa).unwrap_or(std::cmp::Ordering::Equal)
            }
        });

        filtered
    }

    pub fn view(&self) -> Element<'_, LibraryMessage> {
        let colors = ThemeColors::from_mode(self.theme_mode);
        let panel_open = self.selected_book.is_some() || self.show_add_panel;
        let content_width = if panel_open {
            (self.width - 340.0).max(200.0)
        } else {
            self.width
        };

        // Toolbar
        let toolbar = self.view_toolbar(&colors);

        // Currently Reading shelf
        let reading_books: Vec<&(Book, Option<Handle>)> = self
            .books
            .iter()
            .filter(|(b, _)| b.read_status == ReadStatus::Reading)
            .collect();
        let reading_shelf = if !reading_books.is_empty() {
            Some(self.view_reading_shelf(&reading_books, &colors))
        } else {
            None
        };

        // Main content
        let filtered = self.apply_filters_and_sort();
        let main_content: Element<_> = match self.view_mode {
            ViewMode::Grid => self.view_grid(&filtered, content_width, &colors),
            ViewMode::List => self.view_list(&filtered, &colors),
            ViewMode::Collections => {
                // Collections view needs collection data passed in; fallback to grid
                self.view_grid(&filtered, content_width, &colors)
            }
        };

        let mut library_col = column![toolbar].spacing(0);
        if let Some(shelf) = reading_shelf {
            library_col = library_col.push(shelf);
        }
        library_col = library_col.push(main_content);

        let library_area: Element<_> = container(library_col)
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

        // Side panel
        if let Some(book) = &self.selected_book {
            let panel = self.view_detail_panel(book, &colors);
            row![library_area, panel].into()
        } else if self.show_add_panel {
            let panel = self.view_add_panel(&colors);
            row![library_area, panel].into()
        } else {
            library_area
        }
    }

    // ── Toolbar ─────────────────────────────────────────────────────────────

    fn view_toolbar<'a>(&'a self, colors: &ThemeColors) -> Element<'a, LibraryMessage> {
        let c = *colors;

        // Large editorial heading — primary hierarchy element
        let heading = text("Library")
            .size(32)
            .color(c.on_surface);

        // View mode pills
        let modes = [
            (ViewMode::Grid, "Grid"),
            (ViewMode::List, "List"),
            (ViewMode::Collections, "Collections"),
        ];
        let mode_buttons: Vec<Element<_>> = modes
            .into_iter()
            .map(|(mode, label)| {
                let is_active = self.view_mode == mode;
                let msg = LibraryMessage::ViewModeChanged(mode);
                button(text(label).size(12))
                    .on_press(msg)
                    .style(move |_, status| {
                        if is_active {
                            crate::style::pill_active(&c, status)
                        } else {
                            crate::style::pill_inactive(&c, status)
                        }
                    })
                    .padding([5, 12])
                    .into()
            })
            .collect();

        // Status filter pills
        let filters = [
            (StatusFilter::All, "All"),
            (StatusFilter::Reading, "Reading"),
            (StatusFilter::ToRead, "To Read"),
            (StatusFilter::Finished, "Finished"),
        ];
        let filter_chips: Vec<Element<_>> = filters
            .into_iter()
            .map(|(filter, label)| {
                let is_active = self.status_filter == filter;
                let msg = LibraryMessage::StatusFilterChanged(filter);
                button(text(label).size(12))
                    .on_press(msg)
                    .style(move |_, status| {
                        if is_active {
                            crate::style::pill_active(&c, status)
                        } else {
                            crate::style::pill_inactive(&c, status)
                        }
                    })
                    .padding([5, 12])
                    .into()
            })
            .collect();

        // Search input
        let search = text_input("Search...", &self.search_query)
            .on_input(LibraryMessage::SearchQueryChanged)
            .size(13)
            .width(200)
            .padding([7, 12]);

        // Sort pills
        let sorts = [
            (SortBy::Title, "Title"),
            (SortBy::Author, "Author"),
            (SortBy::DateAddedNewest, "Newest"),
            (SortBy::Rating, "Rating"),
            (SortBy::Progress, "Progress"),
        ];
        let sort_buttons: Vec<Element<_>> = sorts
            .into_iter()
            .map(|(sort, label)| {
                let is_active = self.sort_by == sort;
                let msg = LibraryMessage::SortChanged(sort);
                button(text(label).size(12))
                    .on_press(msg)
                    .style(move |_, status| {
                        if is_active {
                            crate::style::pill_active(&c, status)
                        } else {
                            crate::style::pill_inactive(&c, status)
                        }
                    })
                    .padding([5, 12])
                    .into()
            })
            .collect();

        // Add book — chunky primary CTA
        let add_btn = button(text("+ Add").size(13))
            .on_press(LibraryMessage::AddBookPressed)
            .style(move |_, status| {
                use iced::widget::button::Status;
                let bg = if matches!(status, Status::Hovered) {
                    Some(c.primary_container.into())
                } else {
                    Some(c.primary.into())
                };
                iced::widget::button::Style {
                    background: bg,
                    text_color: c.on_primary,
                    border: Border {
                        radius: 10.0.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }
            })
            .padding([7, 16]);

        // Thin ruler divider
        let ruler: Element<_> = container("")
            .height(1)
            .width(Length::Fill)
            .style(move |_| container::Style {
                background: Some(c.outline_variant.into()),
                ..Default::default()
            })
            .into();

        let top_row: Element<_> = container(
            row![
                heading,
                container("").width(Length::Fill),
                row(mode_buttons).spacing(4),
                search,
                add_btn,
            ]
            .align_y(Alignment::Center)
            .spacing(10),
        )
        .padding([20u16, 28u16])
        .width(Length::Fill)
        .into();

        let filter_row: Element<_> = container(
            row![
                row(filter_chips).spacing(6),
                container("").width(Length::Fill),
                text("Sort").size(11).color(c.on_surface_variant),
                row(sort_buttons).spacing(4),
            ]
            .align_y(Alignment::Center)
            .spacing(8),
        )
        .padding([10u16, 28u16])
        .width(Length::Fill)
        .into();

        column![top_row, ruler, filter_row].into()
    }

    // ── Currently Reading shelf ──────────────────────────────────────────────

    fn view_reading_shelf<'a>(
        &'a self,
        books: &[&'a (Book, Option<Handle>)],
        colors: &ThemeColors,
    ) -> Element<'a, LibraryMessage> {
        let c = *colors;
        const SHELF_COVER: u32 = 64;

        let cards: Vec<Element<_>> = books
            .iter()
            .map(|(book, cover)| {
                let cover_el: Element<_> = if let Some(handle) = cover {
                    image(handle.clone())
                        .width(SHELF_COVER)
                        .height(SHELF_COVER as f32 * 1.5)
                        .content_fit(iced::ContentFit::Cover)
                        .into()
                } else {
                    container(text("").size(8))
                        .width(SHELF_COVER)
                        .height(SHELF_COVER as f32 * 1.5)
                        .style(move |_| container::Style {
                            background: Some(c.surface_container.into()),
                            border: Border { radius: 8.0.into(), ..Default::default() },
                            ..Default::default()
                        })
                        .into()
                };

                let b = book.clone();
                button(
                    column![
                        cover_el,
                        text(truncate(&book.title, 12)).size(11).color(c.on_surface_variant),
                    ]
                    .spacing(6)
                    .align_x(Alignment::Center),
                )
                .on_press(LibraryMessage::BookSelected(b))
                .style(|_, _| iced::widget::button::Style {
                    background: None,
                    ..Default::default()
                })
                .padding(4)
                .into()
            })
            .collect();

        // Thin ruler divider below shelf
        let ruler: Element<_> = container("")
            .height(1)
            .width(Length::Fill)
            .style(move |_| container::Style {
                background: Some(c.outline_variant.into()),
                ..Default::default()
            })
            .into();

        column![
            container(
                column![
                    text("Currently Reading")
                        .size(11)
                        .color(c.on_surface_variant),
                    scrollable(row(cards).spacing(12))
                        .direction(scrollable::Direction::Horizontal(
                            scrollable::Scrollbar::default(),
                        )),
                ]
                .spacing(10)
                .padding([16, 28]),
            )
            .width(Length::Fill),
            ruler,
        ]
        .into()
    }

    // ── Grid view ────────────────────────────────────────────────────────────

    fn view_grid<'a>(
        &'a self,
        filtered: &[&'a (Book, Option<Handle>)],
        content_width: f32,
        _colors: &ThemeColors,
    ) -> Element<'a, LibraryMessage> {
        const H_PADDING: u16 = 24;
        let available = content_width - (H_PADDING * 2) as f32;
        let cols = ((available / CARD_WIDTH_F) as usize).max(1);
        let spacing = if cols > 1 {
            ((available - cols as f32 * CARD_WIDTH_F) / (cols - 1) as f32).max(0.0)
        } else {
            0.0
        };

        let rows: Vec<Element<LibraryMessage>> = filtered
            .chunks(cols)
            .map(|chunk| {
                let cards: Vec<Element<LibraryMessage>> = chunk
                    .iter()
                    .map(|(book, cover)| {
                        BookCard::new(book.clone(), cover.clone(), self.theme_mode).view()
                    })
                    .collect();
                row(cards)
                    .spacing(spacing)
                    .align_y(iced::alignment::Vertical::Center)
                    .into()
            })
            .collect();

        scrollable(
            column(rows)
                .spacing(24)
                .padding([24u16, H_PADDING])
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center),
        )
        .into()
    }

    // ── List view ────────────────────────────────────────────────────────────

    fn view_list<'a>(
        &'a self,
        filtered: &[&'a (Book, Option<Handle>)],
        _colors: &ThemeColors,
    ) -> Element<'a, LibraryMessage> {
        let rows: Vec<Element<_>> = filtered
            .iter()
            .map(|(book, cover)| {
                BookListRow::new(book.clone(), cover.clone(), self.theme_mode).view()
            })
            .collect();

        scrollable(
            column(rows)
                .spacing(2)
                .padding([12, 20])
                .width(Length::Fill),
        )
        .into()
    }

    // ── Detail panel ─────────────────────────────────────────────────────────

    fn view_detail_panel<'a>(
        &'a self,
        book: &'a Book,
        colors: &ThemeColors,
    ) -> Element<'a, LibraryMessage> {
        let c = *colors;
        const COVER_SIZE: u32 = 140;

        let cover_el: Element<'static, LibraryMessage> = self
            .books
            .iter()
            .find(|(b, _)| b.id == book.id)
            .and_then(|(_, h)| h.clone())
            .map(|handle| -> Element<'static, LibraryMessage> {
                image(handle)
                    .width(COVER_SIZE)
                    .height(COVER_SIZE as f32 * 1.5)
                    .content_fit(iced::ContentFit::Cover)
                    .into()
            })
            .unwrap_or_else(|| {
                container(text("No cover").size(11).color(c.on_surface_variant))
                    .width(COVER_SIZE)
                    .height(COVER_SIZE as f32 * 1.5)
                    .center(Length::Fill)
                    .style(move |_| container::Style {
                        background: Some(c.surface_container_high.into()),
                        border: Border { radius: 6.0.into(), ..Default::default() },
                        ..Default::default()
                    })
                    .into()
            });

        let status_label = match &book.read_status {
            ReadStatus::Reading => "Reading",
            ReadStatus::ToRead => "To Read",
            ReadStatus::Finished => "Finished",
            ReadStatus::Abandoned => "Abandoned",
            ReadStatus::Reference => "Reference",
        };

        let rating_text: String = book
            .metadata
            .rating
            .map(|r| "★".repeat(r as usize))
            .unwrap_or_else(|| "—".to_string());

        let progress_text: String = book
            .progress
            .as_ref()
            .map(|p| format!("{:.0}%", p.progress_percent))
            .unwrap_or_else(|| "—".to_string());

        let format_text: String = book.format.to_string();
        let tags_text: String = if book.tags.is_empty() {
            String::new()
        } else {
            book.tags.join(", ")
        };

        let close_btn = button(text("✕").size(14).color(c.on_surface_variant))
            .on_press(LibraryMessage::PanelClosed)
            .style(|_, _| iced::widget::button::Style {
                background: None,
                ..Default::default()
            })
            .padding(4);

        let open_btn = button(text("Open").size(13))
            .on_press(LibraryMessage::OpenBook(book.clone()))
            .style(move |_, status| {
                use iced::widget::button::Status;
                iced::widget::button::Style {
                    background: Some(
                        if matches!(status, Status::Hovered) {
                            c.primary_container
                        } else {
                            c.primary
                        }
                        .into(),
                    ),
                    text_color: c.on_primary,
                    border: Border { radius: 6.0.into(), ..Default::default() },
                    ..Default::default()
                }
            })
            .padding([6u16, 16u16]);

        let title_text = truncate(&book.title, 28);
        let author_text = book.author.as_deref().unwrap_or("Unknown author").to_string();

        let mut rows: Vec<Element<'static, LibraryMessage>> = vec![
            cover_el,
            row![
                text(title_text).size(15).color(c.on_surface),
                container("").width(Length::Fill),
                close_btn,
            ]
            .align_y(Alignment::Start)
            .into(),
            text(author_text).size(13).color(c.on_surface_variant).into(),
            detail_row_owned("Status", status_label.to_string(), c),
            detail_row_owned("Progress", progress_text, c),
            detail_row_owned("Rating", rating_text, c),
            detail_row_owned("Format", format_text, c),
        ];

        if let Some(desc) = &book.metadata.description {
            let desc_short = truncate(desc, 200);
            rows.push(
                container(
                    column![
                        text("Description").size(12).color(c.on_surface_variant),
                        text(desc_short).size(12).color(c.on_surface),
                    ]
                    .spacing(4),
                )
                .padding([8u16, 0u16])
                .into(),
            );
        }

        rows.push(open_btn.into());

        if !tags_text.is_empty() {
            rows.push(detail_row_owned("Tags", tags_text, c));
        }

        let content = column(rows).spacing(12);

        container(scrollable(content.padding([16u16, 16u16])))
            .width(320)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(c.surface_container_low.into()),
                border: Border {
                    color: c.outline_variant,
                    width: 1.0,
                    ..Default::default()
                },
                ..Default::default()
            })
            .into()
    }

    // ── Add book panel ───────────────────────────────────────────────────────

    fn view_add_panel<'a>(&'a self, colors: &ThemeColors) -> Element<'a, LibraryMessage> {
        let c = *colors;

        let close_btn = button(text("✕").size(14).color(c.on_surface_variant))
            .on_press(LibraryMessage::PanelClosed)
            .style(|_, _| iced::widget::button::Style {
                background: None,
                ..Default::default()
            })
            .padding(4);

        let content = column![
            row![
                text("Add Book").size(15).color(c.on_surface),
                container("").width(Length::Fill),
                close_btn,
            ]
            .align_y(Alignment::Center),
            text("Use the CLI or drag & drop to import books.")
                .size(13)
                .color(c.on_surface_variant),
        ]
        .spacing(12)
        .padding([16, 16]);

        container(content)
            .width(320)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(c.surface_container_low.into()),
                border: Border {
                    color: c.outline_variant,
                    width: 1.0,
                    ..Default::default()
                },
                ..Default::default()
            })
            .into()
    }
}

// ── Collections view helper ───────────────────────────────────────────────────

pub fn view_collections<'a>(
    books: &'a [(Book, Option<Handle>)],
    collections: &'a [Collection],
    theme_mode: ThemeMode,
) -> Element<'a, LibraryMessage> {
    let colors = ThemeColors::from_mode(theme_mode);
    let c = colors;

    if collections.is_empty() {
        return container(
            text("No collections yet.").size(14).color(c.on_surface_variant),
        )
        .center(Length::Fill)
        .into();
    }

    let mut sections: Vec<Element<_>> = vec![];

    for collection in collections {
        let col_books: Vec<&(Book, Option<Handle>)> = books
            .iter()
            .filter(|(b, _)| b.collections.contains(&collection.id))
            .collect();

        if col_books.is_empty() {
            continue;
        }

        let cards: Vec<Element<_>> = col_books
            .iter()
            .map(|(book, cover)| {
                BookCard::new(book.clone(), cover.clone(), theme_mode).view()
            })
            .collect();

        let header = text(&collection.name).size(14).color(c.on_surface);
        let cards_row = row(cards).spacing(12).wrap();

        sections.push(
            column![header, cards_row]
                .spacing(8)
                .padding([0u16, 0u16])
                .into(),
        );
    }

    // Uncollected books
    let uncollected: Vec<&(Book, Option<Handle>)> = books
        .iter()
        .filter(|(b, _)| b.collections.is_empty())
        .collect();

    if !uncollected.is_empty() {
        let cards: Vec<Element<_>> = uncollected
            .iter()
            .map(|(book, cover)| {
                BookCard::new(book.clone(), cover.clone(), theme_mode).view()
            })
            .collect();

        sections.push(
            column![
                text("Uncollected").size(14).color(c.on_surface_variant),
                row(cards).spacing(12).wrap(),
            ]
            .spacing(8)
            .into(),
        );
    }

    scrollable(
        column(sections)
            .spacing(20)
            .padding([16, 20])
            .width(Length::Fill),
    )
    .into()
}

// ── BookCard ─────────────────────────────────────────────────────────────────

pub struct BookCard {
    book: Book,
    cover: Option<Handle>,
    colors: ThemeColors,
    mode: ThemeMode,
}

impl BookCard {
    pub fn new(book: Book, cover: Option<Handle>, mode: ThemeMode) -> Self {
        let colors = ThemeColors::from_mode(mode);
        Self { book, cover, colors, mode }
    }

    pub fn view(self) -> Element<'static, LibraryMessage> {
        const COVER_PADDING: u32 = 6;
        const COVER_WIDTH: u32 = CARD_WIDTH - COVER_PADDING * 2;
        let colors = self.colors;
        let mode = self.mode;

        let cover_el: Element<LibraryMessage> = if let Some(handle) = self.cover {
            image(handle)
                .width(COVER_WIDTH)
                .height(COVER_WIDTH as f32 * 1.5)
                .content_fit(iced::ContentFit::Cover)
                .into()
        } else {
            container(text("No cover").size(10).color(colors.on_surface_variant))
                .width(COVER_WIDTH)
                .height(COVER_WIDTH as f32 * 1.5)
                .center(iced::Length::Fill)
                .style(move |_| container::Style {
                    background: Some(colors.surface_container_high.into()),
                    border: Border {
                        radius: 4.0.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .into()
        };

        // Progress bar overlay (thin strip at bottom of cover)
        let cover_with_progress: Element<_> =
            if let Some(progress) = &self.book.progress {
                let pct = progress.progress_percent.clamp(0.0, 100.0) / 100.0;
                let bar_width = (COVER_WIDTH as f32 * pct) as u32;

                // Accent-colored progress strip at bottom of cover
                let filled: Element<_> = container("")
                    .width(bar_width)
                    .height(3u32)
                    .style(move |_| container::Style {
                        background: Some(colors.accent.into()),
                        ..Default::default()
                    })
                    .into();

                let bar_bg: Element<_> = container(filled)
                    .width(COVER_WIDTH)
                    .height(3u32)
                    .style(move |_| container::Style {
                        background: Some(colors.surface_container_highest.into()),
                        ..Default::default()
                    })
                    .into();

                column![cover_el, bar_bg].spacing(0).into()
            } else {
                cover_el
            };

        let card_colors = self.colors;
        let cover_container = container(cover_with_progress)
            .width(CARD_WIDTH)
            .padding(6)
            .style(move |_| container::Style {
                background: Some(card_colors.surface_container_high.into()),
                border: Border {
                    radius: 10.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            });

        let title = text(truncate(&self.book.title, 20))
            .size(13)
            .color(colors.on_surface)
            .width(iced::Length::Fill);
        let author = text(truncate(
            self.book.author.as_deref().unwrap_or("Unknown"),
            20,
        ))
        .size(11)
        .color(colors.on_surface_variant)
        .width(iced::Length::Fill);

        let meta = container(column![title, author].spacing(2)).padding([6, 8]);
        let on_press = LibraryMessage::BookSelected(self.book);

        let card_inner = container(column![cover_container, meta])
            .width(CARD_WIDTH)
            .clip(true)
            .style(|_| container::Style {
                border: Border {
                    radius: 12.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            });

        button(card_inner)
            .on_press(on_press)
            .style(move |_theme, status| {
                use iced::{Color, Shadow, Vector};
                let base = iced::widget::button::Style {
                    background: Some(colors.surface_container_lowest.into()),
                    border: Border {
                        radius: 12.0.into(),
                        ..Default::default()
                    },
                    text_color: colors.on_surface,
                    shadow: Shadow::default(),
                    snap: false,
                };
                match status {
                    iced::widget::button::Status::Hovered => {
                        let shadow_color = match mode {
                            ThemeMode::Light => Color { a: 0.07, r: 0.0, g: 0.0, b: 0.0 },
                            ThemeMode::Dark => Color { a: 0.10, r: 1.0, g: 1.0, b: 1.0 },
                        };
                        iced::widget::button::Style {
                            shadow: Shadow {
                                color: shadow_color,
                                offset: Vector::new(0.0, 8.0),
                                blur_radius: 32.0,
                            },
                            ..base
                        }
                    }
                    _ => base,
                }
            })
            .width(CARD_WIDTH)
            .padding(0)
            .into()
    }
}

// ── BookListRow ───────────────────────────────────────────────────────────────

pub struct BookListRow {
    book: Book,
    cover: Option<Handle>,
    colors: ThemeColors,
}

impl BookListRow {
    pub fn new(book: Book, cover: Option<Handle>, mode: ThemeMode) -> Self {
        let colors = ThemeColors::from_mode(mode);
        Self { book, cover, colors }
    }

    pub fn view(self) -> Element<'static, LibraryMessage> {
        let c = self.colors;
        const ROW_COVER: u32 = 40;

        let cover_el: Element<_> = if let Some(handle) = self.cover {
            image(handle)
                .width(ROW_COVER)
                .height(ROW_COVER as f32 * 1.5)
                .content_fit(iced::ContentFit::Cover)
                .into()
        } else {
            container(text("").size(8))
                .width(ROW_COVER)
                .height(ROW_COVER as f32 * 1.5)
                .style(move |_| container::Style {
                    background: Some(c.surface_container_high.into()),
                    border: Border { radius: 3.0.into(), ..Default::default() },
                    ..Default::default()
                })
                .into()
        };

        let status_label = match &self.book.read_status {
            ReadStatus::Reading => "Reading",
            ReadStatus::ToRead => "To Read",
            ReadStatus::Finished => "Finished",
            ReadStatus::Abandoned => "Abandoned",
            ReadStatus::Reference => "Reference",
        };
        let status_color = match &self.book.read_status {
            ReadStatus::Reading => c.primary,
            ReadStatus::Finished => c.on_surface_variant,
            _ => c.on_surface_variant,
        };

        let progress_bar: Element<_> = if let Some(prog) = &self.book.progress {
            let pct = prog.progress_percent.clamp(0.0, 100.0) / 100.0;
            let filled_w = (80.0 * pct) as u32;
            row![
                container("").width(filled_w).height(3u32).style(move |_| container::Style {
                    background: Some(c.accent.into()),
                    border: Border { radius: 2.0.into(), ..Default::default() },
                    ..Default::default()
                }),
                text(format!(" {:.0}%", prog.progress_percent))
                    .size(11)
                    .color(c.on_surface_variant),
            ]
            .align_y(Alignment::Center)
            .into()
        } else {
            container("").width(Length::Fill).into()
        };

        let title_str = truncate(&self.book.title, 50);
        let author_str = self.book.author.as_deref().unwrap_or("Unknown").to_string();
        let on_press = LibraryMessage::BookSelected(self.book);

        let meta = column![
            text(title_str).size(14).color(c.on_surface),
            text(author_str).size(12).color(c.on_surface_variant),
        ]
        .spacing(2)
        .width(Length::Fill);

        button(
            row![
                cover_el,
                meta,
                text(status_label).size(12).color(status_color).width(80),
                progress_bar,
            ]
            .spacing(12)
            .align_y(Alignment::Center)
            .padding([6, 0]),
        )
        .on_press(on_press)
        .style(move |_, status| {
            use iced::widget::button::Status;
            iced::widget::button::Style {
                background: if matches!(status, Status::Hovered) {
                    Some(c.surface_container_low.into())
                } else {
                    None
                },
                text_color: c.on_surface,
                border: Border { radius: 6.0.into(), ..Default::default() },
                ..Default::default()
            }
        })
        .width(Length::Fill)
        .padding([2, 8])
        .into()
    }
}

// ── Helpers ──────────────────────────────────────────────────────────────────

fn detail_row_owned(
    label: &'static str,
    value: String,
    colors: ThemeColors,
) -> Element<'static, LibraryMessage> {
    let c = colors;
    row![
        text(label).size(12).color(c.on_surface_variant).width(80),
        text(value).size(12).color(c.on_surface),
    ]
    .spacing(8)
    .into()
}

fn truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let truncated: String = s.chars().take(max_chars - 1).collect();
        format!("{}…", truncated)
    }
}

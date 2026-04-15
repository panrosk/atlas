use abf::container::{create_abf_from_content, open_abf};
use abf::AbfReader;
use books::converters::epub::convert_epub_to_abf_content;
use books::domain::book::{Book, BookFormat};
use iced::widget::markdown;
use iced::widget::{button, column, container, row, scrollable, text, Space};
use iced::{Element, Length, Task};

use crate::style;
use crate::theme::ThemeColors;

#[derive(Debug, Clone, PartialEq)]
pub enum ReaderMode {
    Paged,
    Continuous,
}

#[derive(Debug, Clone)]
pub enum ReaderMessage {
    NextPage,
    PrevPage,
    LinkClicked(markdown::Uri),
    Close,
    IncreaseFontSize,
    DecreaseFontSize,
    ToggleToc,
    GoToTocEntry(usize),
    ToggleMode,
}

const FONT_SIZE_MIN: u16 = 14;
const FONT_SIZE_MAX: u16 = 28;
const FONT_SIZE_STEP: u16 = 2;
const FONT_SIZE_DEFAULT: u16 = 18;

pub enum Reader {
    Active {
        book: Option<Book>,
        title: String,
        reader: AbfReader,
        items: Vec<markdown::Item>,
        chapter_index: usize,
        chapter_total: usize,
        chapter_title: String,
        page: usize,
        total_pages: usize,
        font_size: u16,
        toc_open: bool,
        mode: ReaderMode,
    },
    Error(String),
}

impl Reader {
    pub fn open(book: Book) -> Result<Self, String> {
        if let Some(abf_path) = book.metadata.abf_package_path.clone() {
            return Self::open_abf(abf_path, book.title.clone(), Some(book));
        }

        if book.format == BookFormat::EPUB {
            let epub_path = book
                .metadata
                .file_path
                .clone()
                .ok_or_else(|| "EPUB book has no file path".to_string())?;

            tracing::info!("converting epub to abf: {}", epub_path.display());

            let stem = epub_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("book");
            let cache_dir = epub_path
                .parent()
                .unwrap_or(std::path::Path::new("."))
                .join(".abf-cache");
            std::fs::create_dir_all(&cache_dir)
                .map_err(|e| format!("failed to create abf cache dir: {e}"))?;
            let abf_dest = cache_dir.join(format!("{}.abf", stem));

            let content = convert_epub_to_abf_content(&epub_path)
                .map_err(|e| format!("epub conversion failed: {e}"))?;
            let abf_path = create_abf_from_content(content, &abf_dest)
                .map_err(|e| format!("failed to write abf: {e}"))?;

            tracing::info!("epub converted to abf: {}", abf_path.display());
            return Self::open_abf(abf_path, book.title.clone(), Some(book));
        }

        Err(format!("cannot open book format: {}", book.format))
    }

    /// Open any ABF file as a reader. `title` is shown in the toolbar/window.
    /// `book` is optional — only books carry it, feed articles pass `None`.
    pub fn open_abf(
        abf_path: std::path::PathBuf,
        title: String,
        book: Option<Book>,
    ) -> Result<Self, String> {
        tracing::info!("opening abf file: {:?}", abf_path);
        let handle = open_abf(&abf_path).map_err(|e| e.to_string())?;
        let manifest = handle.read_manifest();
        tracing::info!("abf handle opened, title: {:?}", manifest.book.title);
        let mut reader = AbfReader::open(handle).map_err(|e| e.to_string())?;

        reader.set_viewport(80, 40);

        let chapter_content = reader.chapter_content().map_err(|e| e.to_string())?;
        tracing::info!("full chapter content length: {}", chapter_content.len());

        let info = reader.chapter_info();
        tracing::info!(
            "chapter info: index={}, total={}, title={:?}",
            info.index,
            info.total,
            info.title
        );
        let content = reader.current_page_content().unwrap_or_default();
        let items: Vec<_> = markdown::parse(&content).collect();
        let total_pages = reader.total_positions().max(1);

        Ok(Self::Active {
            book,
            title,
            chapter_index: info.index,
            chapter_total: info.total,
            chapter_title: info.title,
            page: reader.current_position() + 1,
            total_pages,
            items,
            reader,
            font_size: FONT_SIZE_DEFAULT,
            toc_open: false,
            mode: ReaderMode::Paged,
        })
    }

    pub fn set_viewport(&mut self, width: usize, height: usize) {
        if let Self::Active {
            reader,
            items,
            page,
            total_pages,
            chapter_index,
            chapter_total,
            chapter_title,
            mode,
            ..
        } = self
        {
            reader.set_viewport(width, height);
            let info = reader.chapter_info();
            *chapter_index = info.index;
            *chapter_total = info.total;
            *chapter_title = info.title;
            *page = reader.current_position() + 1;
            *total_pages = reader.total_positions().max(1);
            let content = match mode {
                ReaderMode::Paged => reader.current_page_content().unwrap_or_default(),
                ReaderMode::Continuous => reader.chapter_content().unwrap_or_default(),
            };
            tracing::info!("page content (set_viewport): {:?}", content);
            *items = markdown::parse(&content).collect();
        }
    }

    pub fn update(&mut self, message: ReaderMessage) -> Task<ReaderMessage> {
        match message {
            ReaderMessage::NextPage => self.turn_page(true),
            ReaderMessage::PrevPage => self.turn_page(false),
            ReaderMessage::LinkClicked(_) => {}
            ReaderMessage::Close => {}
            ReaderMessage::IncreaseFontSize => {
                if let Self::Active { font_size, .. } = self {
                    *font_size = (*font_size + FONT_SIZE_STEP).min(FONT_SIZE_MAX);
                }
            }
            ReaderMessage::DecreaseFontSize => {
                if let Self::Active { font_size, .. } = self {
                    *font_size = font_size.saturating_sub(FONT_SIZE_STEP).max(FONT_SIZE_MIN);
                }
            }
            ReaderMessage::ToggleToc => {
                if let Self::Active { toc_open, .. } = self {
                    *toc_open = !*toc_open;
                }
            }
            ReaderMessage::GoToTocEntry(chapter_index) => {
                if let Self::Active {
                    reader,
                    items,
                    page,
                    total_pages,
                    chapter_index: ci,
                    chapter_total,
                    chapter_title,
                    mode,
                    ..
                } = self
                {
                    let _ = reader.goto_chapter(chapter_index);
                    let info = reader.chapter_info();
                    *ci = info.index;
                    *chapter_total = info.total;
                    *chapter_title = info.title;
                    *page = reader.current_position() + 1;
                    *total_pages = reader.total_positions().max(1);
                    let content = match mode {
                        ReaderMode::Paged => reader.current_page_content().unwrap_or_default(),
                        ReaderMode::Continuous => reader.chapter_content().unwrap_or_default(),
                    };
                    *items = markdown::parse(&content).collect();
                }
            }
            ReaderMessage::ToggleMode => {
                if let Self::Active {
                    reader,
                    items,
                    page,
                    total_pages,
                    mode,
                    ..
                } = self
                {
                    *mode = match mode {
                        ReaderMode::Paged => ReaderMode::Continuous,
                        ReaderMode::Continuous => ReaderMode::Paged,
                    };
                    *page = reader.current_position() + 1;
                    *total_pages = reader.total_positions().max(1);
                    let content = match mode {
                        ReaderMode::Paged => reader.current_page_content().unwrap_or_default(),
                        ReaderMode::Continuous => reader.chapter_content().unwrap_or_default(),
                    };
                    *items = markdown::parse(&content).collect();
                }
            }
        }
        Task::none()
    }

    fn turn_page(&mut self, forward: bool) {
        if let Self::Active {
            reader,
            items,
            page,
            total_pages,
            chapter_index,
            chapter_total,
            chapter_title,
            mode,
            ..
        } = self
        {
            match mode {
                ReaderMode::Paged => {
                    if forward {
                        reader.next_page();
                    } else {
                        reader.prev_page();
                    }
                }
                ReaderMode::Continuous => {
                    if forward {
                        let _ = reader.next_chapter();
                    } else {
                        let _ = reader.prev_chapter();
                    }
                }
            }
            let info = reader.chapter_info();
            *chapter_index = info.index;
            *chapter_total = info.total;
            *chapter_title = info.title;
            *page = reader.current_position() + 1;
            *total_pages = reader.total_positions().max(1);
            let content = match mode {
                ReaderMode::Paged => reader.current_page_content().unwrap_or_default(),
                ReaderMode::Continuous => reader.chapter_content().unwrap_or_default(),
            };
            tracing::info!("page content (turn_page): {:?}", content);
            *items = markdown::parse(&content).collect();
        }
    }

    pub fn view(&self) -> Element<'_, ReaderMessage> {
        let colors = ThemeColors::light();

        match self {
            Self::Error(e) => container(
                text(format!("Error: {e}"))
                    .size(16)
                    .color(colors.on_surface_variant),
            )
            .padding(48)
            .style(move |_theme| iced::widget::container::Style {
                background: Some(colors.surface.into()),
                ..Default::default()
            })
            .into(),

            Self::Active {
                title,
                items,
                page,
                total_pages,
                chapter_index,
                chapter_total,
                chapter_title,
                reader,
                font_size,
                toc_open,
                mode,
                ..
            } => {
                // ── Toolbar ──────────────────────────────────────────────────
                let back_btn = button(text("←").size(14).color(colors.on_surface))
                    .on_press(ReaderMessage::Close)
                    .padding([6, 12])
                    .style(move |_theme, status| style::ghost_button(&colors, status));

                let pill_label = if *chapter_total > 1 {
                    format!("Chapter {}", chapter_index + 1)
                } else {
                    title.clone()
                };
                let chapter_pill: Element<_> = container(
                    text(pill_label)
                        .size(11)
                        .color(colors.on_surface_variant),
                )
                .padding([4, 10])
                .style(move |_| iced::widget::container::Style {
                    background: Some(colors.surface_container.into()),
                    border: iced::Border { radius: 20.0.into(), ..Default::default() },
                    ..Default::default()
                })
                .into();

                let toolbar_left = row![back_btn, chapter_pill]
                    .spacing(10)
                    .align_y(iced::alignment::Vertical::Center);

                let can_decrease = *font_size > FONT_SIZE_MIN;
                let can_increase = *font_size < FONT_SIZE_MAX;

                let btn_colors = colors;
                let decrease_btn = button(
                    text("A−").size(12).color(if can_decrease {
                        colors.on_surface
                    } else {
                        colors.on_surface_variant
                    }),
                )
                .on_press_maybe(can_decrease.then_some(ReaderMessage::DecreaseFontSize))
                .padding([6, 10])
                .style(move |_theme, status| style::ghost_button(&btn_colors, status));

                let increase_btn = button(
                    text("A+").size(12).color(if can_increase {
                        colors.on_surface
                    } else {
                        colors.on_surface_variant
                    }),
                )
                .on_press_maybe(can_increase.then_some(ReaderMessage::IncreaseFontSize))
                .padding([6, 10])
                .style(move |_theme, status| style::ghost_button(&btn_colors, status));

                let toc_btn = button(text("≡").size(14).color(colors.on_surface))
                    .on_press(ReaderMessage::ToggleToc)
                    .padding([6, 10])
                    .style(move |_theme, status| style::ghost_button(&colors, status));

                let mode_label = match mode {
                    ReaderMode::Paged => "Paged",
                    ReaderMode::Continuous => "Flow",
                };
                let mode_btn = button(text(mode_label).size(12).color(colors.on_surface))
                    .on_press(ReaderMessage::ToggleMode)
                    .padding([6, 10])
                    .style(move |_theme, status| style::ghost_button(&colors, status));

                let toolbar_right = row![decrease_btn, increase_btn, mode_btn, toc_btn]
                    .spacing(4)
                    .align_y(iced::alignment::Vertical::Center);

                let toolbar_colors = colors;
                let toolbar = container(
                    row![
                        toolbar_left,
                        Space::new().width(Length::Fill),
                        toolbar_right,
                    ]
                    .align_y(iced::alignment::Vertical::Center),
                )
                .padding([12, 24])
                .width(Length::Fill)
                .style(move |_theme| iced::widget::container::Style {
                    background: Some(toolbar_colors.surface_container_lowest.into()),
                    border: iced::Border {
                        color: toolbar_colors.outline_variant,
                        width: 1.0,
                        radius: 0.0.into(),
                    },
                    ..Default::default()
                });

                // ── Ruler-like progress bar ───────────────────────────────────
                let progress_pct = if *total_pages > 0 {
                    (*page as f32 / *total_pages as f32).clamp(0.0, 1.0)
                } else {
                    0.0
                };

                // Oversized focal progress value
                let progress_display = match mode {
                    ReaderMode::Paged => format!("{:.0}%", progress_pct * 100.0),
                    ReaderMode::Continuous => {
                        format!("Ch. {}/{}", chapter_index + 1, chapter_total)
                    }
                };

                let ruler_colors = colors;
                // Ruler: filled accent portion + muted track, proportional widths
                let ruler_el: Element<_> = container(
                    row![
                        container("")
                            .width(Length::FillPortion((progress_pct * 1000.0) as u16))
                            .height(3u32)
                            .style(move |_| iced::widget::container::Style {
                                background: Some(ruler_colors.accent.into()),
                                ..Default::default()
                            }),
                        container("")
                            .width(Length::FillPortion(
                                (1000.0 - progress_pct * 1000.0).max(1.0) as u16,
                            ))
                            .height(3u32)
                            .style(move |_| iced::widget::container::Style {
                                background: Some(ruler_colors.outline_variant.into()),
                                ..Default::default()
                            }),
                    ],
                )
                .width(Length::Fill)
                .into();

                let chapter_label = text(chapter_title.as_str())
                    .size(11)
                    .color(colors.on_surface_variant);

                let progress_header: Element<_> = container(
                    column![
                        ruler_el,
                        row![
                            chapter_label,
                            Space::new().width(Length::Fill),
                            text(progress_display.clone())
                                .size(11)
                                .color(colors.on_surface_variant),
                        ]
                        .padding([4, 0]),
                    ]
                    .spacing(0),
                )
                .padding([0, 24])
                .width(Length::Fill)
                .into();

                // ── Body ──────────────────────────────────────────────────────
                let md_style = markdown::Style::from_palette(iced::Theme::Light.palette());
                let md_settings = markdown::Settings::with_text_size(*font_size as u32, md_style);
                let md = markdown(items, md_settings).map(ReaderMessage::LinkClicked);

                let body_colors = colors;
                let body = scrollable(
                    container(container(md).max_width(720).padding([40, 0]))
                        .padding([0, 40])
                        .width(Length::Fill)
                        .style(move |_theme| iced::widget::container::Style {
                            background: Some(body_colors.surface.into()),
                            ..Default::default()
                        }),
                )
                .height(Length::Fill);

                // ── Footer nav ───────────────────────────────────────────────
                let (can_prev, can_next) = match mode {
                    ReaderMode::Paged => (reader.has_prev_page(), reader.has_next_page()),
                    ReaderMode::Continuous => {
                        (*chapter_index > 0, *chapter_index + 1 < *chapter_total)
                    }
                };

                let nav_btn_colors = colors;
                let prev_btn = button(
                    text("← Prev").size(13).color(if can_prev {
                        colors.on_surface
                    } else {
                        colors.on_surface_variant
                    }),
                )
                .on_press_maybe(can_prev.then_some(ReaderMessage::PrevPage))
                .padding([10, 20])
                .style(move |_theme, status| style::ghost_button(&nav_btn_colors, status));

                // Primary CTA — chunky dark button
                let continue_btn = button(
                    text(if can_next { "Continue →" } else { "Finished" })
                        .size(13)
                        .color(colors.on_primary),
                )
                .on_press_maybe(can_next.then_some(ReaderMessage::NextPage))
                .padding([10, 24])
                .style(move |_theme, status| {
                    let bg = match status {
                        iced::widget::button::Status::Hovered
                        | iced::widget::button::Status::Pressed => {
                            colors.primary_container
                        }
                        _ => colors.primary,
                    };
                    iced::widget::button::Style {
                        background: Some(bg.into()),
                        text_color: colors.on_primary,
                        border: iced::Border { radius: 10.0.into(), ..Default::default() },
                        ..Default::default()
                    }
                });

                let footer_colors = colors;
                let footer = container(
                    row![prev_btn, Space::new().width(Length::Fill), continue_btn]
                        .align_y(iced::alignment::Vertical::Center),
                )
                .padding([14, 24])
                .width(Length::Fill)
                .style(move |_theme| iced::widget::container::Style {
                    background: Some(footer_colors.surface_container_lowest.into()),
                    border: iced::Border {
                        color: footer_colors.outline_variant,
                        width: 1.0,
                        radius: 0.0.into(),
                    },
                    ..Default::default()
                });

                // ── TOC panel ────────────────────────────────────────────────
                let toc_data: Vec<(String, Option<usize>, usize)> = reader
                    .toc()
                    .into_iter()
                    .map(|e| (e.entry.title, e.chapter_index, e.entry.depth))
                    .collect();

                let toc_colors = colors;
                let toc_header: Element<_> = container(
                    text("Contents").size(11).color(toc_colors.on_surface_variant),
                )
                .padding([14u16, 16u16])
                .into();

                let toc_ruler: Element<_> = container("")
                    .height(1u32)
                    .width(Length::Fill)
                    .style(move |_| iced::widget::container::Style {
                        background: Some(toc_colors.outline_variant.into()),
                        ..Default::default()
                    })
                    .into();

                let toc_items: Vec<Element<_>> = toc_data
                    .into_iter()
                    .map(|(title, ch_idx, depth)| {
                        let is_current = ch_idx == Some(*chapter_index);
                        let indent = (depth * 12) as f32;
                        let item_colors = toc_colors;
                        let btn = button(
                            text(title).size(13).color(if is_current {
                                item_colors.accent
                            } else {
                                item_colors.on_surface
                            }),
                        )
                        .on_press_maybe(ch_idx.map(ReaderMessage::GoToTocEntry))
                        .padding([8, 16])
                        .width(Length::Fill)
                        .style(move |_theme, status| {
                            if is_current {
                                style::toc_item_active(&item_colors)
                            } else {
                                style::toc_item_inactive(&item_colors, status)
                            }
                        });

                        row![Space::new().width(indent), btn]
                            .width(Length::Fill)
                            .into()
                    })
                    .collect();

                let panel_colors = colors;
                let toc_panel = container(
                    column![
                        toc_header,
                        toc_ruler,
                        scrollable(column(toc_items).spacing(1).width(Length::Fill))
                            .height(Length::Fill),
                    ],
                )
                .width(260)
                .height(Length::Fill)
                .style(move |_theme| iced::widget::container::Style {
                    background: Some(panel_colors.surface_container_lowest.into()),
                    border: iced::Border {
                        width: 1.0,
                        color: panel_colors.outline_variant,
                        radius: 0.0.into(),
                    },
                    ..Default::default()
                });

                let content: Element<_> = if *toc_open {
                    row![toc_panel, body].spacing(0).into()
                } else {
                    body.into()
                };

                let main_colors = colors;
                container(
                    column![toolbar, progress_header, content, footer].spacing(0),
                )
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_theme| iced::widget::container::Style {
                    background: Some(main_colors.surface.into()),
                    ..Default::default()
                })
                .into()
            }
        }
    }
}

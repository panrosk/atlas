use books::converters::epub::convert_epub_to_book_content;
use books::domain::book::Book;
use iced::widget::markdown;
use iced::widget::{button, column, container, row, scrollable, text, Space};
use iced::{Element, Length, Task};

use crate::style;
use crate::theme::ThemeColors;

const FONT_SIZE_MIN: u16 = 14;
const FONT_SIZE_MAX: u16 = 28;
const FONT_SIZE_STEP: u16 = 2;
const FONT_SIZE_DEFAULT: u16 = 18;

#[derive(Debug, Clone)]
pub enum ReaderMessage {
    LinkClicked(markdown::Uri),
    Close,
    IncreaseFontSize,
    DecreaseFontSize,
}

pub enum Reader {
    Active {
        title: String,
        items: Vec<markdown::Item>,
        font_size: u16,
    },
    Error(String),
}

impl Reader {
    pub fn open(book: Book) -> Result<Self, String> {
        if let Some(md_path) = book.metadata.md_package_path.clone() {
            if md_path.exists() {
                return Self::open_markdown(md_path, book.title.clone());
            }
        }

        if let Some(epub_path) = book.metadata.file_path.clone() {
            let ext = epub_path.extension().and_then(|s| s.to_str()).unwrap_or("");
            if ext.eq_ignore_ascii_case("epub") {
                tracing::info!("converting epub to markdown: {}", epub_path.display());
                let book_content = convert_epub_to_book_content(&epub_path)
                    .map_err(|e| format!("epub conversion failed: {e}"))?;
                let title = if book_content.title.is_empty() {
                    book.title.clone()
                } else {
                    book_content.title.clone()
                };
                let content = book_content.to_markdown();
                let items: Vec<_> = markdown::parse(&content).collect();
                return Ok(Self::Active { title, items, font_size: FONT_SIZE_DEFAULT });
            }
        }

        Err(format!("cannot open book: no usable file found"))
    }

    pub fn open_markdown(path: std::path::PathBuf, title: String) -> Result<Self, String> {
        let content = std::fs::read_to_string(&path)
            .map_err(|e| format!("failed to read article: {e}"))?;
        let items: Vec<_> = markdown::parse(&content).collect();
        Ok(Self::Active { title, items, font_size: FONT_SIZE_DEFAULT })
    }

    pub fn update(&mut self, message: ReaderMessage) -> Task<ReaderMessage> {
        match message {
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
        }
        Task::none()
    }

    pub fn view(&self) -> Element<'_, ReaderMessage> {
        let colors = ThemeColors::light();

        match self {
            Self::Active { title, items, font_size } => {
                let colors = ThemeColors::light();
                let back_btn = button(text("←").size(14).color(colors.on_surface))
                    .on_press(ReaderMessage::Close)
                    .padding([6, 12])
                    .style(move |_theme, status| style::ghost_button(&colors, status));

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

                let toolbar_left = row![back_btn, text(title.as_str()).size(14).color(colors.on_surface)]
                    .spacing(10)
                    .align_y(iced::alignment::Vertical::Center);

                let toolbar_right = row![decrease_btn, increase_btn]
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

                let main_colors = colors;
                container(column![toolbar, body].spacing(0))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(move |_theme| iced::widget::container::Style {
                        background: Some(main_colors.surface.into()),
                        ..Default::default()
                    })
                    .into()
            }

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
        }
    }
}

use books::domain::book::Book;
use iced::widget::canvas::{self, Canvas, Frame, Path};
use iced::widget::image::Handle;
use iced::widget::{button, column, container, image, row, scrollable, stack, text, Space};
use iced::{Border, Color, Element, Length, Rectangle, Renderer, Theme};

use crate::theme::{ThemeColors, ThemeMode};

#[derive(Clone, Debug)]
pub enum InfiniteLibraryMessage {
    OpenBook(Book),
    ZoomIn,
    ZoomOut,
}

pub const ZOOM_MIN: f32 = 0.4;
pub const ZOOM_MAX: f32 = 2.0;
pub const ZOOM_STEP: f32 = 0.15;

const BASE_CARD_WIDTH: f32 = 160.0;
const BASE_STRIDE: f32 = BASE_CARD_WIDTH + 140.0;

struct GridBackground {
    stride: f32,
    offset_x: f32,
}

impl<Message> canvas::Program<Message> for GridBackground {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry<Renderer>> {
        let mut frame = Frame::new(renderer, bounds.size());

        let dot_color = Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.06,
        };
        let dot_r = 1.5_f32;

        let half = self.stride * 0.5;

        let x0 = -(self.stride + self.offset_x % self.stride);
        let y0 = -(self.stride);

        let mut row_y = y0;
        let mut row_idx = 0usize;
        while row_y < bounds.height + self.stride {
            let x_shift = if row_idx % 2 == 1 { half } else { 0.0 };
            let mut x = x0 + x_shift;
            while x < bounds.width + self.stride {
                let dot = Path::circle(iced::Point::new(x, row_y), dot_r);
                frame.fill(&dot, dot_color);
                x += self.stride;
            }
            row_y += half;
            row_idx += 1;
        }

        vec![frame.into_geometry()]
    }
}

fn book_card(
    book: Book,
    cover: Option<Handle>,
    card_w: f32,
    colors: ThemeColors,
    mode: ThemeMode,
) -> Element<'static, InfiniteLibraryMessage> {
    let card_wu = card_w as u32;
    let cover_h = card_w * 1.5;

    let cover_colors = colors;
    let cover_el: Element<InfiniteLibraryMessage> = if let Some(handle) = cover {
        image(handle)
            .width(card_wu)
            .height(cover_h)
            .content_fit(iced::ContentFit::Cover)
            .into()
    } else {
        container(text("No cover").size(11).color(colors.on_surface_variant))
            .width(card_wu)
            .height(cover_h)
            .center(Length::Fill)
            .style(move |_| container::Style {
                background: Some(cover_colors.surface_container_high.into()),
                border: Border {
                    radius: 6.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            })
            .into()
    };

    let container_colors = colors;
    let cover_container = container(cover_el)
        .padding(6)
        .style(move |_| container::Style {
            background: Some(container_colors.surface_container_high.into()),
            border: Border {
                radius: 8.0.into(),
                ..Default::default()
            },
            ..Default::default()
        });

    let title = text(truncate(&book.title, 24))
        .size(13)
        .color(colors.on_surface)
        .width(Length::Fill);

    let author = text(truncate(book.author.as_deref().unwrap_or("Unknown"), 24))
        .size(11)
        .color(colors.on_surface_variant)
        .width(Length::Fill);

    let meta = container(column![title, author].spacing(3)).padding([8, 10]);

    let card_inner = container(column![cover_container, meta])
        .width(card_wu)
        .clip(true)
        .style(|_| container::Style {
            border: Border {
                radius: 10.0.into(),
                ..Default::default()
            },
            ..Default::default()
        });

    let button_colors = colors;
    button(card_inner)
        .on_press(InfiniteLibraryMessage::OpenBook(book))
        .width(card_wu)
        .padding(0)
        .style(move |_theme, status| {
            use iced::{Shadow, Vector};
            let base = iced::widget::button::Style {
                background: Some(button_colors.surface_container_lowest.into()),
                border: Border {
                    radius: 10.0.into(),
                    ..Default::default()
                },
                text_color: button_colors.on_surface,
                shadow: Shadow::default(),
                snap: false,
            };
            match status {
                iced::widget::button::Status::Hovered => {
                    let shadow_color = match mode {
                        ThemeMode::Light => Color {
                            a: 0.14,
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                        },
                        ThemeMode::Dark => Color {
                            a: 0.18,
                            r: 1.0,
                            g: 1.0,
                            b: 1.0,
                        },
                    };
                    iced::widget::button::Style {
                        shadow: Shadow {
                            color: shadow_color,
                            offset: Vector::new(0.0, 8.0),
                            blur_radius: 24.0,
                        },
                        ..base
                    }
                }
                _ => base,
            }
        })
        .into()
}

pub struct InfiniteLibrary<'a> {
    books: &'a [(Book, Option<Handle>)],
    width: f32,
    pub zoom: f32,
    theme_mode: ThemeMode,
}

impl<'a> InfiniteLibrary<'a> {
    pub fn new(
        books: &'a [(Book, Option<Handle>)],
        width: f32,
        zoom: f32,
        theme_mode: ThemeMode,
    ) -> Self {
        Self {
            books,
            width,
            zoom,
            theme_mode,
        }
    }

    pub fn update(&self, message: InfiniteLibraryMessage) -> Option<InfiniteLibraryMessage> {
        match message {
            InfiniteLibraryMessage::OpenBook(_)
            | InfiniteLibraryMessage::ZoomIn
            | InfiniteLibraryMessage::ZoomOut => Some(message),
        }
    }

    pub fn view(&self) -> Element<'a, InfiniteLibraryMessage> {
        let colors = ThemeColors::from_mode(self.theme_mode);
        let mode = self.theme_mode;

        let zoom = self.zoom.clamp(ZOOM_MIN, ZOOM_MAX);
        let card_w = BASE_CARD_WIDTH * zoom;
        let stride = BASE_STRIDE * zoom;
        let gap = stride - card_w;

        let cols = ((self.width / stride) as usize).max(1);

        let half = stride * 0.5;

        let rows: Vec<Element<InfiniteLibraryMessage>> = self
            .books
            .chunks(cols)
            .enumerate()
            .map(|(row_idx, chunk)| {
                let mut cards: Vec<Element<InfiniteLibraryMessage>> = chunk
                    .iter()
                    .cloned()
                    .map(|(book, cover)| book_card(book, cover, card_w, colors, mode))
                    .collect();

                let remainder = cols - cards.len();
                for _ in 0..remainder {
                    cards.push(Space::new().width(card_w).into());
                }

                let card_row = row(cards).spacing(gap);

                if row_idx % 2 == 1 {
                    row![Space::new().width(half), card_row].into()
                } else {
                    card_row.into()
                }
            })
            .collect();

        let card_visual_h = card_w * 1.5 + 52.0 * zoom;
        let row_gap = (stride * 0.5 - card_visual_h).max(24.0);

        let grid_content = column(rows)
            .spacing(row_gap)
            .padding(40.0)
            .width(Length::Shrink);

        let zoom_pct = (zoom * 100.0).round() as u32;
        let zoom_btn_colors = colors;
        let zoom_in_btn = button(text("+").size(16))
            .on_press(InfiniteLibraryMessage::ZoomIn)
            .padding([4, 10])
            .style(move |_theme, status| zoom_btn_style(&zoom_btn_colors, status));
        let zoom_out_btn = button(text("−").size(16))
            .on_press(InfiniteLibraryMessage::ZoomOut)
            .padding([4, 10])
            .style(move |_theme, status| zoom_btn_style(&zoom_btn_colors, status));
        let zoom_label = text(format!("{zoom_pct}%"))
            .size(12)
            .color(colors.on_surface_variant);

        let zoom_controls = container(
            row![zoom_out_btn, zoom_label, zoom_in_btn]
                .spacing(6)
                .align_y(iced::Alignment::Center),
        )
        .padding([6, 10])
        .style(move |_| container::Style {
            background: Some(
                Color {
                    r: 1.0,
                    g: 1.0,
                    b: 1.0,
                    a: 0.85,
                }
                .into(),
            ),
            border: Border {
                radius: 8.0.into(),
                ..Default::default()
            },
            ..Default::default()
        });

        let zoom_bar = container(zoom_controls)
            .width(Length::Fill)
            .align_x(iced::alignment::Horizontal::Right)
            .padding(iced::Padding {
                top: 10.0,
                right: 16.0,
                bottom: 0.0,
                left: 0.0,
            });

        let books_scroll = scrollable(grid_content)
            .direction(scrollable::Direction::Both {
                horizontal: scrollable::Scrollbar::new().scroller_width(0).width(0),
                vertical: scrollable::Scrollbar::new().scroller_width(0).width(0),
            })
            .width(Length::Fill)
            .height(Length::Fill);

        let bg = Canvas::new(GridBackground {
            stride,
            offset_x: 40.0,
        })
        .width(Length::Fill)
        .height(Length::Fill);

        stack![bg, books_scroll, zoom_bar,].into()
    }
}

fn zoom_btn_style(
    colors: &ThemeColors,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style {
    use iced::widget::button::Style;
    let base = Style {
        background: Some(colors.surface_container.into()),
        border: Border {
            radius: 6.0.into(),
            ..Default::default()
        },
        text_color: colors.on_surface,
        shadow: iced::Shadow::default(),
        snap: false,
    };
    match status {
        iced::widget::button::Status::Hovered => Style {
            background: Some(colors.surface_container_high.into()),
            ..base
        },
        _ => base,
    }
}

fn truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let truncated: String = s.chars().take(max_chars - 1).collect();
        format!("{}…", truncated)
    }
}

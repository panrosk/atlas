use feeds::{ArticleSummary, FeedMetadata};
use iced::{
    widget::{button, column, container, row, scrollable, stack, text, Space},
    Alignment, Border, Element, Length, Padding,
};

use crate::{
    style,
    theme::{ThemeColors, ThemeMode},
};

// ── Message ───────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub enum FeedsMessage {
    SourceSelected(Option<String>),
    ArticleSelected(usize),
}

// ── Component ─────────────────────────────────────────────────────────────────

pub struct Feeds {
    pub active_source: Option<String>,
    pub sources: Vec<FeedMetadata>,
    pub articles: Vec<ArticleSummary>,
    pub read_ids: Vec<String>,
    pub theme_mode: ThemeMode,
}

impl Feeds {
    pub fn new(theme_mode: ThemeMode) -> Self {
        Self {
            active_source: None,
            sources: vec![],
            articles: vec![],
            read_ids: vec![],
            theme_mode,
        }
    }

    pub fn set_feeds(&mut self, feeds: Vec<FeedMetadata>) {
        self.sources = feeds;
        self.active_source = None;
        self.articles = vec![];
        self.read_ids = vec![];
    }

    pub fn set_articles(&mut self, articles: Vec<ArticleSummary>, read_ids: Vec<String>) {
        self.articles = articles;
        self.read_ids = read_ids;
    }

    pub fn update(&mut self, message: FeedsMessage) {
        match message {
            FeedsMessage::SourceSelected(source) => {
                self.active_source = source;
                // Articles are loaded async in main.rs
            }
            FeedsMessage::ArticleSelected(_) => {
                // Opening handled in main.rs
            }
        }
    }

    pub fn view(&self, theme_mode: ThemeMode) -> Element<'_, FeedsMessage> {
        let colors = ThemeColors::from_mode(theme_mode);

        let discovery = self.view_discovery_canvas(&colors);
        let ruler = self.view_ruler_divider(&colors);
        let feed_list = self.view_feed_list(&colors);
        let feed_cards = self.view_feed_cards(&colors);
        let editorial = self.view_editorial_block(&colors);

        let middle_row: Element<_> = row![feed_list, feed_cards]
            .height(Length::Fill)
            .into();

        column![discovery, ruler, middle_row, editorial]
            .height(Length::Fill)
            .into()
    }

    // ── Section 1: Discovery Canvas ──────────────────────────────────────────

    fn view_discovery_canvas<'a>(&'a self, colors: &ThemeColors) -> Element<'a, FeedsMessage> {
        let c = *colors;

        container(
            column![
                text("Feeds").size(28.0).color(c.on_surface),
            ],
        )
        .padding([20u16, 28u16])
        .width(Length::Fill)
        .into()
    }

    // ── Section 2: Ruler Divider ─────────────────────────────────────────────

    fn view_ruler_divider<'a>(&'a self, colors: &ThemeColors) -> Element<'a, FeedsMessage> {
        let c = *colors;
        const TICKS: usize = 24;

        let baseline: Element<_> = container(Space::new().width(Length::Fill))
            .width(Length::Fill)
            .height(1.0)
            .style(move |_| container::Style {
                background: Some(c.outline_variant.into()),
                ..Default::default()
            })
            .into();

        let tick_marks: Vec<Element<_>> = (0..TICKS)
            .flat_map(|i| {
                let h: f32 = if i % 6 == 0 { 9.0 } else { 5.0 };
                let tick: Element<_> = container(Space::new().width(1.0))
                    .width(1.0)
                    .height(h)
                    .style(move |_| container::Style {
                        background: Some(c.outline_variant.into()),
                        ..Default::default()
                    })
                    .into();
                let spacer: Element<_> = Space::new().width(Length::Fill).into();
                vec![tick, spacer]
            })
            .collect();

        let tick_row: Element<_> = row(tick_marks)
            .width(Length::Fill)
            .align_y(Alignment::End)
            .into();

        let accent_marker: Element<_> = container(Space::new().width(2.0))
            .width(2.0)
            .height(12.0)
            .style(move |_| container::Style {
                background: Some(c.accent.into()),
                ..Default::default()
            })
            .into();

        let tick_base: Element<_> = container(tick_row)
            .width(Length::Fill)
            .height(12.0)
            .into();

        let accent_overlay: Element<_> = container(accent_marker)
            .padding(Padding {
                top: 0.0,
                right: 0.0,
                bottom: 0.0,
                left: 210.0,
            })
            .width(Length::Fill)
            .height(12.0)
            .into();

        let ruler_ticks: Element<_> = stack![tick_base, accent_overlay].into();

        let ruler_body = column![
            baseline,
            Space::new().height(3.0),
            ruler_ticks,
        ];

        container(ruler_body)
            .padding([0u16, 28u16])
            .width(Length::Fill)
            .into()
    }

    // ── Section 3: Feed Source List ──────────────────────────────────────────

    fn view_feed_list<'a>(&'a self, colors: &ThemeColors) -> Element<'a, FeedsMessage> {
        let c = *colors;
        let total: u32 = self.sources.iter().map(|s| s.article_count).sum();

        let is_all_active = self.active_source.is_none();
        let all_btn: Element<_> = button(
            row![
                text("All Sources")
                    .size(13.0)
                    .color(if is_all_active { c.on_surface } else { c.on_surface_variant }),
                Space::new().width(Length::Fill),
                text(format!("({})", total))
                    .size(11.0)
                    .color(c.on_surface_variant),
            ]
            .align_y(Alignment::Center),
        )
        .on_press(FeedsMessage::SourceSelected(None))
        .style(move |_, status| {
            if is_all_active {
                style::feeds_source_active(&c, status)
            } else {
                style::sidebar_button(&c, status)
            }
        })
        .padding([9u16, 12u16])
        .width(Length::Fill)
        .into();

        let source_btns: Vec<Element<_>> = self
            .sources
            .iter()
            .map(|source| {
                let is_active = self.active_source.as_deref() == Some(&source.slug);
                let slug = source.slug.clone();
                let name = source.title.clone();
                let count = source.article_count;
                button(
                    row![
                        text(name)
                            .size(13.0)
                            .color(if is_active { c.on_surface } else { c.on_surface_variant }),
                        Space::new().width(Length::Fill),
                        text(format!("({})", count))
                            .size(11.0)
                            .color(c.on_surface_variant),
                    ]
                    .align_y(Alignment::Center),
                )
                .on_press(FeedsMessage::SourceSelected(Some(slug)))
                .style(move |_, status| {
                    if is_active {
                        style::feeds_source_active(&c, status)
                    } else {
                        style::sidebar_button(&c, status)
                    }
                })
                .padding([9u16, 12u16])
                .width(Length::Fill)
                .into()
            })
            .collect();

        let mut col_items: Vec<Element<_>> = vec![
            text("Sources").size(10.0).color(c.on_surface_variant).into(),
            Space::new().height(6.0).into(),
            all_btn,
        ];
        col_items.extend(source_btns);

        let inner = container(scrollable(
            column(col_items).spacing(2).padding([16u16, 10u16]),
        ))
        .width(Length::Fixed(220.0))
        .height(Length::Fill)
        .style(move |_| style::sidebar_container(&c));

        container(inner)
            .width(Length::Fixed(221.0))
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(c.outline_variant.into()),
                ..Default::default()
            })
            .into()
    }

    // ── Section 4: Feed Item Cards ───────────────────────────────────────────

    fn view_feed_cards<'a>(&'a self, colors: &ThemeColors) -> Element<'a, FeedsMessage> {
        let c = *colors;

        if self.active_source.is_none() {
            // No source selected — show a prompt
            return container(
                text("Select a feed source to read articles.")
                    .size(14.0)
                    .color(c.on_surface_variant),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center(Length::Fill)
            .into();
        }

        if self.articles.is_empty() {
            return container(
                text("No articles. Use the CLI to fetch: atlas feeds fetch")
                    .size(14.0)
                    .color(c.on_surface_variant),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center(Length::Fill)
            .into();
        }

        let cards: Vec<Element<_>> = self
            .articles
            .iter()
            .enumerate()
            .map(|(i, article)| {
                let is_read = self.read_ids.contains(&article.id);

                let dot: Element<_> = if !is_read {
                    container(Space::new().width(7.0))
                        .width(7.0)
                        .height(7.0)
                        .style(move |_| style::accent_dot(&c))
                        .into()
                } else {
                    Space::new().width(7.0).into()
                };

                let title_row: Element<_> = row![
                    dot,
                    text(article.title.clone()).size(14.0).color(c.on_surface),
                ]
                .spacing(8)
                .align_y(Alignment::Center)
                .into();

                let date_str = article
                    .published_at
                    .as_deref()
                    .map(|d| d[..d.len().min(10)].to_string())
                    .unwrap_or_default();

                let meta_row: Element<_> = row![
                    text(date_str).size(11.0).color(c.on_surface_variant),
                ]
                .align_y(Alignment::Center)
                .into();

                button(
                    container(column![title_row, meta_row].spacing(7))
                        .padding([14u16, 16u16])
                        .width(Length::Fill)
                        .style(move |_| container::Style {
                            background: Some(c.surface_container_lowest.into()),
                            border: Border {
                                radius: 8.0.into(),
                                ..Default::default()
                            },
                            ..Default::default()
                        }),
                )
                .on_press(FeedsMessage::ArticleSelected(i))
                .style(|_, _| button::Style::default())
                .width(Length::Fill)
                .into()
            })
            .collect();

        scrollable(
            column(cards)
                .spacing(8)
                .padding([16u16, 20u16])
                .width(Length::Fill),
        )
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
    }

    // ── Section 5: Editorial Block ───────────────────────────────────────────

    fn view_editorial_block<'a>(&'a self, colors: &ThemeColors) -> Element<'a, FeedsMessage> {
        let c = *colors;

        let accent_rule: Element<_> = container(Space::new().width(Length::Fill))
            .width(Length::Fixed(48.0))
            .height(2.0)
            .style(move |_| container::Style {
                background: Some(c.accent.into()),
                ..Default::default()
            })
            .into();

        let headline: Element<_> = column![
            text("Read Deeply.")
                .size(44.0)
                .color(c.on_surface),
        ]
        .spacing(0)
        .into();

        let subtitle: Element<_> = text("YOUR SUBSCRIBED FEEDS")
            .size(10.0)
            .color(c.on_surface_variant)
            .into();

        let left: Element<_> = column![
            accent_rule,
            Space::new().height(16.0),
            headline,
            Space::new().height(10.0),
            subtitle,
        ]
        .spacing(0)
        .into();

        let feed_count = self.sources.len();
        let article_count: u32 = self.sources.iter().map(|s| s.article_count).sum();

        let right: Element<_> = column![
            text("TOTAL").size(10.0).color(c.on_surface_variant),
            Space::new().height(6.0),
            text(format!("{} feeds", feed_count)).size(22.0).color(c.on_surface),
            Space::new().height(4.0),
            text(format!("{} articles", article_count)).size(11.0).color(c.accent),
        ]
        .spacing(0)
        .align_x(Alignment::End)
        .into();

        let inner: Element<_> = row![left, Space::new().width(Length::Fill), right]
            .align_y(Alignment::Center)
            .into();

        container(inner)
            .padding([28u16, 36u16])
            .width(Length::Fill)
            .height(Length::Fixed(160.0))
            .style(move |_| container::Style {
                background: Some(c.surface_container_low.into()),
                ..Default::default()
            })
            .into()
    }
}

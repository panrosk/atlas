use iced::{
    widget::{button, column, container, row, stack, text, Space},
    Alignment, Element, Font, Length,
};

use crate::icons::symbols;
use crate::style;
use crate::theme::{ThemeColors, ThemeMode};
use crate::Message;

#[derive(Clone, Debug, PartialEq)]
pub enum NavigationMessage {
    GoToLibrary,
    GoToFeeds,
    GoToBookmarks,
}

#[derive(Debug)]
pub struct Layout {}

impl Layout {
    pub fn view<'a>(
        content: Element<'a, Message>,
        active: NavigationMessage,
        theme_mode: ThemeMode,
    ) -> Element<'a, Message> {
        let colors = ThemeColors::from_mode(theme_mode);

        let bottom_bar = Self::bottom_nav_bar(active, theme_mode, &colors);

        let bottom_bar_overlay: Element<'_, Message> = container(
            container(bottom_bar).center_x(Length::Shrink),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Bottom)
        .padding(iced::Padding { top: 0.0, right: 0.0, bottom: 20.0, left: 0.0 })
        .into();

        let main = container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_theme| style::content_area(&colors));

        stack![main, bottom_bar_overlay].into()
    }

    fn bottom_nav_bar<'a>(
        active: NavigationMessage,
        theme_mode: ThemeMode,
        colors: &ThemeColors,
    ) -> Element<'a, Message> {
        let colors = *colors;

        let items: &[(&str, &str, NavigationMessage)] = &[
            (symbols::BOOK,     "Library",   NavigationMessage::GoToLibrary),
            (symbols::ANTENNA,  "Feeds",     NavigationMessage::GoToFeeds),
            (symbols::BOOKMARK, "Bookmarks", NavigationMessage::GoToBookmarks),
        ];

        let nav_items: Vec<Element<'_, Message>> = items
            .iter()
            .map(|(icon, label, dest)| {
                let is_active = active == *dest;
                Self::nav_item(icon, label, is_active, Message::Navigation(dest.clone()), colors)
            })
            .collect();

        let theme_icon = match theme_mode {
            ThemeMode::Light => symbols::MOON,
            ThemeMode::Dark => symbols::SUN,
        };

        let theme_btn: Element<'_, Message> =
            button(
                column![
                    text(theme_icon).font(Font::with_name("SF Pro")).size(14).color(colors.on_surface_variant),
                ]
                .align_x(Alignment::Center),
            )
            .style(move |_theme, status| style::nav_item_inactive(&colors, status))
            .on_press(Message::ToggleTheme)
            .padding([8, 14])
            .into();

        // Thin vertical divider before theme toggle
        let divider: Element<'_, Message> = container(Space::new())
            .width(1)
            .height(20)
            .style(move |_| style::nav_pill_divider(&colors))
            .into();

        let mut bar_row: Vec<Element<'_, Message>> = nav_items;
        bar_row.push(divider);
        bar_row.push(theme_btn);

        let bar_contents = row(bar_row)
            .spacing(2)
            .align_y(Alignment::Center);

        container(bar_contents)
            .padding([5, 5])
            .style(move |_| style::bottom_nav_pill(&colors))
            .into()
    }

    fn nav_item<'a>(
        icon: &'static str,
        label: &'static str,
        is_active: bool,
        on_press: Message,
        colors: ThemeColors,
    ) -> Element<'a, Message> {
        let icon_color = if is_active { colors.on_primary } else { colors.on_surface_variant };
        let label_color = if is_active { colors.on_primary } else { colors.on_surface_variant };

        let inner = row![
            text(icon).font(Font::with_name("SF Pro")).size(14).color(icon_color),
            text(label).size(12).color(label_color),
        ]
        .spacing(7)
        .align_y(Alignment::Center);

        button(inner)
            .style(move |_theme, status| {
                if is_active {
                    style::nav_item_active(&colors, status)
                } else {
                    style::nav_item_inactive(&colors, status)
                }
            })
            .on_press(on_press)
            .padding([8, 14])
            .into()
    }
}

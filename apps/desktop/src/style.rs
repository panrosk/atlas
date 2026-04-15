use iced::{
    widget::{button, container},
    Border, Color, Shadow, Vector,
};

use crate::theme::ThemeColors;

// ── Primary action button — chunky, dark-filled, rounded ─────────────────────
pub fn primary_button(colors: &ThemeColors, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => colors.primary_container,
        _ => colors.primary,
    };
    button::Style {
        background: Some(background.into()),
        text_color: colors.on_primary,
        border: Border {
            radius: 10.0.into(),
            ..Default::default()
        },
        shadow: Default::default(),
        snap: false,
    }
}

// ── Ghost / secondary button — outline, subtle hover ─────────────────────────
pub fn ghost_button(colors: &ThemeColors, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Some(colors.surface_container_high.into()),
        button::Status::Pressed => Some(colors.surface_container_highest.into()),
        _ => None,
    };
    button::Style {
        background: bg,
        text_color: colors.on_surface,
        border: Border {
            radius: 8.0.into(),
            width: 1.0,
            color: Color {
                a: 0.18,
                ..colors.outline_variant
            },
        },
        shadow: Default::default(),
        snap: false,
    }
}

// ── Sidebar nav item — text-weight based active state, no color fill ──────────
pub fn sidebar_button(colors: &ThemeColors, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Some(colors.surface_container.into()),
        button::Status::Pressed => Some(colors.surface_container_high.into()),
        _ => None,
    };
    button::Style {
        background: bg,
        text_color: colors.on_surface_variant,
        border: Border {
            radius: 6.0.into(),
            ..Default::default()
        },
        shadow: Default::default(),
        snap: false,
    }
}

// ── Sidebar active nav item — bold contrast, no color fill ───────────────────
pub fn sidebar_button_active(colors: &ThemeColors, _status: button::Status) -> button::Style {
    button::Style {
        background: None,
        text_color: colors.on_surface,
        border: Border {
            radius: 6.0.into(),
            ..Default::default()
        },
        shadow: Default::default(),
        snap: false,
    }
}

// ── Sidebar container ─────────────────────────────────────────────────────────
pub fn sidebar_container(colors: &ThemeColors) -> container::Style {
    container::Style {
        background: Some(colors.surface_container_lowest.into()),
        border: Border {
            color: colors.outline_variant,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    }
}

// ── Main content area ─────────────────────────────────────────────────────────
pub fn content_area(colors: &ThemeColors) -> container::Style {
    container::Style {
        background: Some(colors.surface.into()),
        ..Default::default()
    }
}

// ── Accent pill — filter chips, active mode tabs ──────────────────────────────
pub fn pill_active(colors: &ThemeColors, _status: button::Status) -> button::Style {
    button::Style {
        background: Some(colors.primary.into()),
        text_color: colors.on_primary,
        border: Border {
            radius: 20.0.into(),
            ..Default::default()
        },
        shadow: Default::default(),
        snap: false,
    }
}

pub fn pill_inactive(colors: &ThemeColors, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Some(colors.surface_container_high.into()),
        _ => Some(colors.surface_container_low.into()),
    };
    button::Style {
        background: bg,
        text_color: colors.on_surface_variant,
        border: Border {
            radius: 20.0.into(),
            ..Default::default()
        },
        shadow: Default::default(),
        snap: false,
    }
}

// ── Bottom nav pill container ─────────────────────────────────────────────────
pub fn bottom_nav_pill(colors: &ThemeColors) -> container::Style {
    container::Style {
        background: Some(colors.surface_container_lowest.into()),
        border: Border {
            color: Color {
                a: 0.25,
                ..colors.outline_variant
            },
            width: 1.0,
            radius: 28.0.into(),
        },
        shadow: Shadow {
            color: Color { r: 0.0, g: 0.0, b: 0.0, a: 0.08 },
            offset: Vector::new(0.0, 4.0),
            blur_radius: 20.0,
        },
        ..Default::default()
    }
}

// ── Nav item — active: filled pill highlight ──────────────────────────────────
pub fn nav_item_active(colors: &ThemeColors, _status: button::Status) -> button::Style {
    button::Style {
        background: Some(colors.primary.into()),
        text_color: colors.on_primary,
        border: Border {
            radius: 20.0.into(),
            ..Default::default()
        },
        shadow: Default::default(),
        snap: false,
    }
}

// ── Nav item — inactive: transparent, subtle hover ───────────────────────────
pub fn nav_item_inactive(colors: &ThemeColors, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Some(colors.surface_container.into()),
        button::Status::Pressed => Some(colors.surface_container_high.into()),
        _ => None,
    };
    button::Style {
        background: bg,
        text_color: colors.on_surface_variant,
        border: Border {
            radius: 20.0.into(),
            ..Default::default()
        },
        shadow: Default::default(),
        snap: false,
    }
}

// ── Accent dot — tiny colored circle ─────────────────────────────────────────
pub fn accent_dot(colors: &ThemeColors) -> container::Style {
    container::Style {
        background: Some(colors.accent.into()),
        border: Border {
            radius: 3.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

// ── Vertical divider inside pill ─────────────────────────────────────────────
pub fn nav_pill_divider(colors: &ThemeColors) -> container::Style {
    container::Style {
        background: Some(Color { a: 0.3, ..colors.outline_variant }.into()),
        ..Default::default()
    }
}

// ── Feeds source — active sidebar row (slight bg, full contrast text) ────────
pub fn feeds_source_active(colors: &ThemeColors, _status: button::Status) -> button::Style {
    button::Style {
        background: Some(colors.surface_container_low.into()),
        text_color: colors.on_surface,
        border: Border {
            radius: 4.0.into(),
            ..Default::default()
        },
        shadow: Default::default(),
        snap: false,
    }
}

// ── TOC item — active gets accent line ───────────────────────────────────────
pub fn toc_item_active(colors: &ThemeColors) -> button::Style {
    button::Style {
        background: Some(colors.surface_container_low.into()),
        text_color: colors.accent,
        border: Border {
            radius: 4.0.into(),
            color: colors.accent,
            width: 0.0,
        },
        shadow: Default::default(),
        snap: false,
    }
}

pub fn toc_item_inactive(colors: &ThemeColors, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Some(colors.surface_container.into()),
        _ => None,
    };
    button::Style {
        background: bg,
        text_color: colors.on_surface,
        border: Border {
            radius: 4.0.into(),
            ..Default::default()
        },
        shadow: Default::default(),
        snap: false,
    }
}

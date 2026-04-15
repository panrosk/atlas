use iced::Color;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ThemeMode {
    #[default]
    Light,
    Dark,
}

impl ThemeMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ThemeColors {
    pub surface: Color,
    pub surface_container_lowest: Color,
    pub surface_container_low: Color,
    pub surface_container: Color,
    pub surface_container_high: Color,
    pub surface_container_highest: Color,
    pub primary: Color,
    pub primary_container: Color,
    pub on_primary: Color,
    pub on_surface: Color,
    pub on_surface_variant: Color,
    pub outline_variant: Color,
    /// Restrained accent — muted red/coral for progress markers, dots, active states
    pub accent: Color,
}

impl ThemeColors {
    pub fn light() -> Self {
        Self {
            // Soft light grey — breathing room background
            surface: Color::from_rgb(0xF5 as f32 / 255.0, 0xF4 as f32 / 255.0, 0xF2 as f32 / 255.0),
            // Off-white card surface
            surface_container_lowest: Color::from_rgb(0xFF as f32 / 255.0, 0xFE as f32 / 255.0, 0xFC as f32 / 255.0),
            surface_container_low: Color::from_rgb(0xEF as f32 / 255.0, 0xEE as f32 / 255.0, 0xEB as f32 / 255.0),
            surface_container: Color::from_rgb(0xE8 as f32 / 255.0, 0xE7 as f32 / 255.0, 0xE4 as f32 / 255.0),
            surface_container_high: Color::from_rgb(0xDE as f32 / 255.0, 0xDD as f32 / 255.0, 0xDA as f32 / 255.0),
            surface_container_highest: Color::from_rgb(0xD4 as f32 / 255.0, 0xD3 as f32 / 255.0, 0xD0 as f32 / 255.0),
            // Near-black primary
            primary: Color::from_rgb(0x14 as f32 / 255.0, 0x13 as f32 / 255.0, 0x11 as f32 / 255.0),
            primary_container: Color::from_rgb(0x2A as f32 / 255.0, 0x29 as f32 / 255.0, 0x27 as f32 / 255.0),
            on_primary: Color::from_rgb(0xF5 as f32 / 255.0, 0xF4 as f32 / 255.0, 0xF2 as f32 / 255.0),
            // Strong text contrast
            on_surface: Color::from_rgb(0x1A as f32 / 255.0, 0x19 as f32 / 255.0, 0x17 as f32 / 255.0),
            on_surface_variant: Color::from_rgb(0x78 as f32 / 255.0, 0x76 as f32 / 255.0, 0x72 as f32 / 255.0),
            outline_variant: Color::from_rgb(0xCC as f32 / 255.0, 0xCB as f32 / 255.0, 0xC8 as f32 / 255.0),
            // Muted deep red accent
            accent: Color::from_rgb(0xC0 as f32 / 255.0, 0x39 as f32 / 255.0, 0x2B as f32 / 255.0),
        }
    }

    pub fn dark() -> Self {
        Self {
            surface: Color::from_rgb(0x0C as f32 / 255.0, 0x0B as f32 / 255.0, 0x09 as f32 / 255.0),
            surface_container_lowest: Color::from_rgb(0x16 as f32 / 255.0, 0x15 as f32 / 255.0, 0x13 as f32 / 255.0),
            surface_container_low: Color::from_rgb(0x1E as f32 / 255.0, 0x1D as f32 / 255.0, 0x1B as f32 / 255.0),
            surface_container: Color::from_rgb(0x26 as f32 / 255.0, 0x25 as f32 / 255.0, 0x23 as f32 / 255.0),
            surface_container_high: Color::from_rgb(0x30 as f32 / 255.0, 0x2F as f32 / 255.0, 0x2D as f32 / 255.0),
            surface_container_highest: Color::from_rgb(0x3C as f32 / 255.0, 0x3B as f32 / 255.0, 0x39 as f32 / 255.0),
            primary: Color::from_rgb(0xF0 as f32 / 255.0, 0xEF as f32 / 255.0, 0xEC as f32 / 255.0),
            primary_container: Color::from_rgb(0xC8 as f32 / 255.0, 0xC7 as f32 / 255.0, 0xC4 as f32 / 255.0),
            on_primary: Color::from_rgb(0x16 as f32 / 255.0, 0x15 as f32 / 255.0, 0x13 as f32 / 255.0),
            on_surface: Color::from_rgb(0xEC as f32 / 255.0, 0xEB as f32 / 255.0, 0xE8 as f32 / 255.0),
            on_surface_variant: Color::from_rgb(0x9A as f32 / 255.0, 0x98 as f32 / 255.0, 0x94 as f32 / 255.0),
            outline_variant: Color::from_rgb(0x3C as f32 / 255.0, 0x3B as f32 / 255.0, 0x38 as f32 / 255.0),
            // Slightly brighter coral in dark mode
            accent: Color::from_rgb(0xD9 as f32 / 255.0, 0x4F as f32 / 255.0, 0x3D as f32 / 255.0),
        }
    }

    pub fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::light(),
            ThemeMode::Dark => Self::dark(),
        }
    }
}


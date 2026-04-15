use iced::Font;

pub fn sf_symbols_font() -> Font {
    Font::with_name("SF Pro")
}

pub mod symbols {
    pub const BOOK: &str = "\u{10025A}";
    pub const SUN: &str = "\u{100179}";
    pub const MOON: &str = "\u{1001A2}";
    pub const SQUARES_GRID: &str = "\u{1003D8}";
    pub const ANTENNA: &str = "\u{1001B4}";
    pub const BOOKMARK: &str = "\u{10025D}";
}

use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Format {
    Html,
    #[cfg(feature = "docx")]
    Docx,
    #[cfg(feature = "pdf")]
    Pdf,
    #[cfg(feature = "xlsx")]
    Xlsx,
    #[cfg(feature = "rss")]
    Rss,
}

impl Format {
    pub fn extensions(&self) -> &'static [&'static str] {
        match self {
            Format::Html => &["html", "htm", "xhtml"],
            #[cfg(feature = "docx")]
            Format::Docx => &["docx"],
            #[cfg(feature = "pdf")]
            Format::Pdf => &["pdf"],
            #[cfg(feature = "xlsx")]
            Format::Xlsx => &["xlsx", "xls"],
            #[cfg(feature = "rss")]
            Format::Rss => &["rss", "atom", "xml"],
        }
    }
}

pub fn detect_format(path: &Path) -> Option<Format> {
    let ext = path.extension()?.to_str()?.to_lowercase();

    if Format::Html
        .extensions()
        .iter()
        .any(|e| e.eq_ignore_ascii_case(&ext))
    {
        return Some(Format::Html);
    }

    #[cfg(feature = "docx")]
    if Format::Docx
        .extensions()
        .iter()
        .any(|e| e.eq_ignore_ascii_case(&ext))
    {
        return Some(Format::Docx);
    }

    #[cfg(feature = "pdf")]
    if Format::Pdf
        .extensions()
        .iter()
        .any(|e| e.eq_ignore_ascii_case(&ext))
    {
        return Some(Format::Pdf);
    }

    #[cfg(feature = "xlsx")]
    if Format::Xlsx
        .extensions()
        .iter()
        .any(|e| e.eq_ignore_ascii_case(&ext))
    {
        return Some(Format::Xlsx);
    }

    #[cfg(feature = "rss")]
    if Format::Rss
        .extensions()
        .iter()
        .any(|e| e.eq_ignore_ascii_case(&ext))
    {
        return Some(Format::Rss);
    }

    None
}

pub fn detect_format_from_extension(ext: &str) -> Option<Format> {
    let ext = ext.to_lowercase();

    if Format::Html
        .extensions()
        .iter()
        .any(|e| e.eq_ignore_ascii_case(&ext))
    {
        return Some(Format::Html);
    }

    #[cfg(feature = "docx")]
    if Format::Docx
        .extensions()
        .iter()
        .any(|e| e.eq_ignore_ascii_case(&ext))
    {
        return Some(Format::Docx);
    }

    #[cfg(feature = "pdf")]
    if Format::Pdf
        .extensions()
        .iter()
        .any(|e| e.eq_ignore_ascii_case(&ext))
    {
        return Some(Format::Pdf);
    }

    #[cfg(feature = "xlsx")]
    if Format::Xlsx
        .extensions()
        .iter()
        .any(|e| e.eq_ignore_ascii_case(&ext))
    {
        return Some(Format::Xlsx);
    }

    #[cfg(feature = "rss")]
    if Format::Rss
        .extensions()
        .iter()
        .any(|e| e.eq_ignore_ascii_case(&ext))
    {
        return Some(Format::Rss);
    }

    None
}

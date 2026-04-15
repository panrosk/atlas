mod converters;
mod detect;
mod error;
mod options;
mod traits;

pub use detect::{Format, detect_format, detect_format_from_extension};
pub use error::ConversionError;
pub use options::{CodeFenceStyle, HeadingStyle, LinkStyle, ListMarker, MarkdownOptions};
pub use traits::ToMarkdown;

#[cfg(feature = "html")]
pub use converters::html::HtmlToMarkdown;

#[cfg(feature = "pdf")]
pub use converters::pdf::{PdfOptions, PdfToMarkdown};

use std::path::Path;

pub fn to_markdown(input: &str, format: Format) -> Result<String, ConversionError> {
    match format {
        Format::Html => {
            #[cfg(feature = "html")]
            {
                let converter = HtmlToMarkdown::new();
                converter.convert(input)
            }
            #[cfg(not(feature = "html"))]
            {
                Err(ConversionError::UnsupportedFormat(
                    "HTML converter not enabled. Enable 'html' feature.".to_string(),
                ))
            }
        }
        #[cfg(feature = "docx")]
        Format::Docx => Err(ConversionError::UnsupportedFormat(
            "DOCX converter not yet implemented".to_string(),
        )),
        #[cfg(feature = "pdf")]
        Format::Pdf => {
            let converter = PdfToMarkdown::new();
            converter.convert_bytes(input.as_bytes())
        }
        #[cfg(feature = "xlsx")]
        Format::Xlsx => Err(ConversionError::UnsupportedFormat(
            "XLSX converter not yet implemented".to_string(),
        )),
        #[cfg(feature = "rss")]
        Format::Rss => Err(ConversionError::UnsupportedFormat(
            "RSS converter not yet implemented".to_string(),
        )),
    }
}

pub fn to_markdown_with_options(
    input: &str,
    format: Format,
    options: &MarkdownOptions,
) -> Result<String, ConversionError> {
    match format {
        Format::Html => {
            #[cfg(feature = "html")]
            {
                let converter = HtmlToMarkdown::with_options(options.clone());
                converter.convert_with_options(input, options)
            }
            #[cfg(not(feature = "html"))]
            {
                Err(ConversionError::UnsupportedFormat(
                    "HTML converter not enabled. Enable 'html' feature.".to_string(),
                ))
            }
        }
        #[cfg(feature = "docx")]
        Format::Docx => Err(ConversionError::UnsupportedFormat(
            "DOCX converter not yet implemented".to_string(),
        )),
        #[cfg(feature = "pdf")]
        Format::Pdf => {
            let converter = PdfToMarkdown::with_options(options.clone());
            converter.convert_bytes_with_options(input.as_bytes(), options)
        }
        #[cfg(feature = "xlsx")]
        Format::Xlsx => Err(ConversionError::UnsupportedFormat(
            "XLSX converter not yet implemented".to_string(),
        )),
        #[cfg(feature = "rss")]
        Format::Rss => Err(ConversionError::UnsupportedFormat(
            "RSS converter not yet implemented".to_string(),
        )),
    }
}

pub fn to_markdown_from_file(path: &Path) -> Result<String, ConversionError> {
    let format = detect_format(path).ok_or_else(|| {
        ConversionError::UnsupportedFormat(format!(
            "Unknown file extension: {:?}",
            path.extension()
        ))
    })?;

    to_markdown_from_file_with_format(path, format)
}

pub fn to_markdown_from_file_with_format(
    path: &Path,
    format: Format,
) -> Result<String, ConversionError> {
    match format {
        Format::Html => {
            #[cfg(feature = "html")]
            {
                let converter = HtmlToMarkdown::new();
                converter.convert_file(path)
            }
            #[cfg(not(feature = "html"))]
            {
                Err(ConversionError::UnsupportedFormat(
                    "HTML converter not enabled. Enable 'html' feature.".to_string(),
                ))
            }
        }
        #[cfg(feature = "docx")]
        Format::Docx => Err(ConversionError::UnsupportedFormat(
            "DOCX converter not yet implemented".to_string(),
        )),
        #[cfg(feature = "pdf")]
        Format::Pdf => {
            let converter = PdfToMarkdown::new();
            converter.convert_file(path)
        }
        #[cfg(feature = "xlsx")]
        Format::Xlsx => Err(ConversionError::UnsupportedFormat(
            "XLSX converter not yet implemented".to_string(),
        )),
        #[cfg(feature = "rss")]
        Format::Rss => Err(ConversionError::UnsupportedFormat(
            "RSS converter not yet implemented".to_string(),
        )),
    }
}

pub fn to_markdown_from_bytes(input: &[u8], format: Format) -> Result<String, ConversionError> {
    to_markdown_from_bytes_with_options(input, format, &MarkdownOptions::default())
}

pub fn to_markdown_from_bytes_with_options(
    input: &[u8],
    format: Format,
    options: &MarkdownOptions,
) -> Result<String, ConversionError> {
    match format {
        Format::Html => {
            #[cfg(feature = "html")]
            {
                let converter = HtmlToMarkdown::with_options(options.clone());
                converter.convert_bytes_with_options(input, options)
            }
            #[cfg(not(feature = "html"))]
            {
                Err(ConversionError::UnsupportedFormat(
                    "HTML converter not enabled. Enable 'html' feature.".to_string(),
                ))
            }
        }
        #[cfg(feature = "docx")]
        Format::Docx => Err(ConversionError::UnsupportedFormat(
            "DOCX converter not yet implemented".to_string(),
        )),
        #[cfg(feature = "pdf")]
        Format::Pdf => {
            let converter = PdfToMarkdown::with_options(options.clone());
            converter.convert_bytes_with_options(input, options)
        }
        #[cfg(feature = "xlsx")]
        Format::Xlsx => Err(ConversionError::UnsupportedFormat(
            "XLSX converter not yet implemented".to_string(),
        )),
        #[cfg(feature = "rss")]
        Format::Rss => Err(ConversionError::UnsupportedFormat(
            "RSS converter not yet implemented".to_string(),
        )),
    }
}

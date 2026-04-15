use std::path::Path;

use crate::markdown::{ConversionError, MarkdownOptions};

pub trait ToMarkdown: Send + Sync {
    fn format_name(&self) -> &'static str;

    fn file_extensions(&self) -> &[&'static str];

    fn convert(&self, input: &str) -> Result<String, ConversionError> {
        self.convert_with_options(input, &MarkdownOptions::default())
    }

    fn convert_with_options(
        &self,
        input: &str,
        options: &MarkdownOptions,
    ) -> Result<String, ConversionError>;

    fn convert_bytes(&self, input: &[u8]) -> Result<String, ConversionError> {
        self.convert_bytes_with_options(input, &MarkdownOptions::default())
    }

    fn convert_bytes_with_options(
        &self,
        input: &[u8],
        options: &MarkdownOptions,
    ) -> Result<String, ConversionError>;

    fn supports_file(&self, path: &Path) -> bool {
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| {
                self.file_extensions()
                    .iter()
                    .any(|supported| supported.eq_ignore_ascii_case(ext))
            })
            .unwrap_or(false)
    }

    fn convert_file(&self, path: &Path) -> Result<String, ConversionError> {
        let bytes = std::fs::read(path)?;
        self.convert_bytes(&bytes)
    }

    fn convert_file_with_options(
        &self,
        path: &Path,
        options: &MarkdownOptions,
    ) -> Result<String, ConversionError> {
        let bytes = std::fs::read(path)?;
        self.convert_bytes_with_options(&bytes, options)
    }
}

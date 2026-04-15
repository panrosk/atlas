#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadingStyle {
    Atx,
    Setext,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListMarker {
    Dash,
    Asterisk,
    Plus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeFenceStyle {
    Backticks,
    Tildes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkStyle {
    Inline,
    Reference,
}

impl Default for MarkdownOptions {
    fn default() -> Self {
        Self {
            preserve_formatting: true,
            include_metadata: false,
            max_width: None,
            heading_style: HeadingStyle::Atx,
            list_marker: ListMarker::Dash,
            code_fence_style: CodeFenceStyle::Backticks,
            link_style: LinkStyle::Inline,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MarkdownOptions {
    pub preserve_formatting: bool,
    pub include_metadata: bool,
    pub max_width: Option<usize>,
    pub heading_style: HeadingStyle,
    pub list_marker: ListMarker,
    pub code_fence_style: CodeFenceStyle,
    pub link_style: LinkStyle,
}

impl MarkdownOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn preserve_formatting(mut self, value: bool) -> Self {
        self.preserve_formatting = value;
        self
    }

    pub fn include_metadata(mut self, value: bool) -> Self {
        self.include_metadata = value;
        self
    }

    pub fn max_width(mut self, width: usize) -> Self {
        self.max_width = Some(width);
        self
    }

    pub fn heading_style(mut self, style: HeadingStyle) -> Self {
        self.heading_style = style;
        self
    }

    pub fn list_marker(mut self, marker: ListMarker) -> Self {
        self.list_marker = marker;
        self
    }

    pub fn code_fence_style(mut self, style: CodeFenceStyle) -> Self {
        self.code_fence_style = style;
        self
    }

    pub fn link_style(mut self, style: LinkStyle) -> Self {
        self.link_style = style;
        self
    }
}

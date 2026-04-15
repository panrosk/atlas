use std::cell::RefCell;
use std::collections::HashMap;

use scraper::{ElementRef, Html, Selector};

use crate::markdown::{ConversionError, MarkdownOptions, ToMarkdown};

pub struct HtmlToMarkdown {
    options: MarkdownOptions,
}

impl Default for HtmlToMarkdown {
    fn default() -> Self {
        Self::new()
    }
}

impl HtmlToMarkdown {
    pub fn new() -> Self {
        Self {
            options: MarkdownOptions::default(),
        }
    }

    pub fn with_options(options: MarkdownOptions) -> Self {
        Self { options }
    }
}

impl ToMarkdown for HtmlToMarkdown {
    fn format_name(&self) -> &'static str {
        "HTML"
    }

    fn file_extensions(&self) -> &[&'static str] {
        &["html", "htm", "xhtml"]
    }

    fn convert_with_options(
        &self,
        input: &str,
        options: &MarkdownOptions,
    ) -> Result<String, ConversionError> {
        let document = Html::parse_document(input);
        let converter = HtmlConverter::new(options.clone());
        converter.convert_document(&document)
    }

    fn convert_bytes_with_options(
        &self,
        input: &[u8],
        options: &MarkdownOptions,
    ) -> Result<String, ConversionError> {
        let input = String::from_utf8(input.to_vec())?;
        self.convert_with_options(&input, options)
    }
}

struct HtmlConverter {
    options: MarkdownOptions,
    context: RefCell<ConversionContext>,
    handlers: HashMap<&'static str, Box<dyn TagHandler>>,
}

#[derive(Debug, Default, Clone)]
struct ConversionContext {
    list_stack: Vec<ListInfo>,
    in_pre: bool,
    in_code: bool,
    link_refs: Vec<(String, String)>,
    table_context: Option<TableContext>,
}

#[derive(Debug, Clone)]
struct ListInfo {
    is_ordered: bool,
    counter: usize,
}

#[derive(Debug, Clone)]
struct TableContext {
    current_row: usize,
    column_count: usize,
    alignments: Vec<TableAlign>,
    rows: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TableAlign {
    Left,
    Center,
    Right,
    None,
}

impl HtmlConverter {
    fn new(options: MarkdownOptions) -> Self {
        let mut converter = Self {
            options,
            context: RefCell::new(ConversionContext::default()),
            handlers: HashMap::new(),
        };
        converter.register_handlers();
        converter
    }

    fn register_handlers(&mut self) {
        self.handlers
            .insert("h1", Box::new(HeadingHandler { level: 1 }));
        self.handlers
            .insert("h2", Box::new(HeadingHandler { level: 2 }));
        self.handlers
            .insert("h3", Box::new(HeadingHandler { level: 3 }));
        self.handlers
            .insert("h4", Box::new(HeadingHandler { level: 4 }));
        self.handlers
            .insert("h5", Box::new(HeadingHandler { level: 5 }));
        self.handlers
            .insert("h6", Box::new(HeadingHandler { level: 6 }));
        self.handlers.insert("p", Box::new(ParagraphHandler));
        self.handlers.insert("br", Box::new(BreakHandler));
        self.handlers.insert("hr", Box::new(HorizontalRuleHandler));
        self.handlers
            .insert("blockquote", Box::new(BlockquoteHandler));
        self.handlers.insert("pre", Box::new(PreHandler));
        self.handlers.insert("code", Box::new(CodeHandler));
        self.handlers.insert("b", Box::new(BoldHandler));
        self.handlers.insert("strong", Box::new(BoldHandler));
        self.handlers.insert("i", Box::new(ItalicHandler));
        self.handlers.insert("em", Box::new(ItalicHandler));
        self.handlers.insert("del", Box::new(StrikethroughHandler));
        self.handlers.insert("s", Box::new(StrikethroughHandler));
        self.handlers.insert("mark", Box::new(MarkHandler));
        self.handlers.insert("sub", Box::new(SubscriptHandler));
        self.handlers.insert("sup", Box::new(SuperscriptHandler));
        self.handlers.insert("a", Box::new(LinkHandler));
        self.handlers.insert("img", Box::new(ImageHandler));
        self.handlers
            .insert("ul", Box::new(ListHandler { ordered: false }));
        self.handlers
            .insert("ol", Box::new(ListHandler { ordered: true }));
        self.handlers.insert("li", Box::new(ListItemHandler));
        self.handlers.insert("table", Box::new(TableHandler));
        self.handlers
            .insert("thead", Box::new(TableRowHandler { is_header: true }));
        self.handlers
            .insert("tbody", Box::new(TableRowHandler { is_header: false }));
        self.handlers
            .insert("tr", Box::new(TableRowHandler { is_header: false }));
        self.handlers
            .insert("th", Box::new(TableCellHandler { is_header: true }));
        self.handlers
            .insert("td", Box::new(TableCellHandler { is_header: false }));
    }

    fn convert_document(&self, document: &Html) -> Result<String, ConversionError> {
        let body_selector = Selector::parse("body").unwrap();
        let content = if let Some(body) = document.select(&body_selector).next() {
            self.convert_node(body)?
        } else {
            let root = document.root_element();
            self.convert_node(root)?
        };
        Ok(self.post_process(content))
    }

    fn convert_node(&self, element: ElementRef) -> Result<String, ConversionError> {
        let mut result = String::new();
        let in_pre = self.context.borrow().in_pre;

        for node in element.children() {
            match node.value() {
                scraper::Node::Text(text) => {
                    if !in_pre {
                        // Collapse internal whitespace but preserve a single leading/trailing
                        // space when present — needed to keep spacing between inline elements
                        // (e.g. "word <em>emphasis</em> word").
                        let has_leading = text.starts_with(char::is_whitespace);
                        let has_trailing = text.ends_with(char::is_whitespace);
                        let collapsed: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
                        if collapsed.is_empty() {
                            // Pure-whitespace text node between inline elements → single space
                            if has_leading || has_trailing {
                                result.push(' ');
                            }
                        } else {
                            if has_leading {
                                result.push(' ');
                            }
                            result.push_str(&escape_markdown(&collapsed));
                            if has_trailing {
                                result.push(' ');
                            }
                        }
                    } else {
                        result.push_str(text);
                    }
                }
                scraper::Node::Element(el) => {
                    let tag_name = el.name().to_lowercase();
                    let element_ref = ElementRef::wrap(node).unwrap();

                    if let Some(handler) = self.handlers.get(tag_name.as_str()) {
                        result.push_str(&handler.handle(element_ref, self)?);
                    } else {
                        result.push_str(&self.convert_node(element_ref)?);
                    }
                }
                _ => {}
            }
        }

        Ok(result)
    }

    fn post_process(&self, content: String) -> String {
        let mut result = content;

        result = normalize_whitespace(&result);
        result = fix_block_spacing(&result);

        let context = self.context.borrow();
        if self.options.link_style == crate::markdown::LinkStyle::Reference
            && !context.link_refs.is_empty()
        {
            result.push_str("\n\n");
            for (i, (url, text)) in context.link_refs.iter().enumerate() {
                result.push_str(&format!("[{}]: {} \"{}\"\n", i + 1, url, text));
            }
        }

        result
    }
}

fn escape_markdown(text: &str) -> String {
    text.to_string()
}

fn normalize_whitespace(text: &str) -> String {
    let mut result = String::new();
    let mut in_pre = false;

    for line in text.lines() {
        if line.starts_with("```") || line.starts_with("~~~") {
            in_pre = !in_pre;
            result.push_str(line);
            result.push('\n');
            continue;
        }

        if in_pre {
            result.push_str(line);
            result.push('\n');
            continue;
        }

        let trimmed = line.trim();
        if trimmed.is_empty() {
            result.push('\n');
        } else {
            let leading_ws = line.len() - line.trim_start().len();
            let trailing_ws = line.len() - line.trim_end().len();

            let preserved_leading = &line[..leading_ws];
            let preserved_trailing = &line[line.len() - trailing_ws..];
            let middle = line[leading_ws..line.len() - trailing_ws]
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");

            result.push_str(preserved_leading);
            result.push_str(&middle);
            result.push_str(preserved_trailing);
            result.push('\n');
        }
    }

    result.trim_end().to_string() + "\n"
}

fn fix_block_spacing(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut result = String::new();

    for (i, line) in lines.iter().enumerate() {
        result.push_str(line);
        result.push('\n');

        if i + 1 < lines.len() {
            let curr_is_block = is_block_element(line);
            let next_is_block = is_block_element(lines[i + 1]);

            if curr_is_block && !next_is_block && !lines[i + 1].is_empty() {
                result.push('\n');
            }
        }
    }

    result.trim_end().to_string() + "\n"
}

fn is_block_element(line: &str) -> bool {
    line.starts_with('#')
        || line.starts_with('-')
        || line.starts_with('*')
        || line.starts_with('>')
        || line.starts_with('|')
        || line.starts_with("```")
        || line.starts_with("~~~")
        || line.chars().all(|c| c.is_whitespace() || c == '=')
}

trait TagHandler: Send + Sync {
    fn handle(
        &self,
        element: ElementRef,
        converter: &HtmlConverter,
    ) -> Result<String, ConversionError>;
}

struct HeadingHandler {
    level: usize,
}

impl TagHandler for HeadingHandler {
    fn handle(
        &self,
        element: ElementRef,
        converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        let content = converter.convert_node(element)?;
        let content = content.trim();

        if content.is_empty() {
            return Ok(String::new());
        }

        match converter.options.heading_style {
            crate::markdown::HeadingStyle::Atx => {
                Ok(format!("{} {}\n\n", "#".repeat(self.level), content))
            }
            crate::markdown::HeadingStyle::Setext => {
                if self.level == 1 {
                    Ok(format!("{}\n{}\n\n", content, "=".repeat(content.len())))
                } else if self.level == 2 {
                    Ok(format!("{}\n{}\n\n", content, "-".repeat(content.len())))
                } else {
                    Ok(format!("{} {}\n\n", "#".repeat(self.level), content))
                }
            }
        }
    }
}

struct ParagraphHandler;

impl TagHandler for ParagraphHandler {
    fn handle(
        &self,
        element: ElementRef,
        converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        let content = converter.convert_node(element)?;
        let content = content.trim();

        if content.is_empty() {
            return Ok(String::new());
        }

        Ok(format!("{}\n\n", content))
    }
}

struct BreakHandler;

impl TagHandler for BreakHandler {
    fn handle(
        &self,
        _element: ElementRef,
        _converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        // Two trailing spaces + newline is the standard markdown hard line break
        Ok("  \n".to_string())
    }
}

struct HorizontalRuleHandler;

impl TagHandler for HorizontalRuleHandler {
    fn handle(
        &self,
        _element: ElementRef,
        _converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        Ok("\n---\n\n".to_string())
    }
}

struct BlockquoteHandler;

impl TagHandler for BlockquoteHandler {
    fn handle(
        &self,
        element: ElementRef,
        converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        let content = converter.convert_node(element)?;
        let lines: Vec<&str> = content.trim().lines().collect();

        let result = lines
            .iter()
            .map(|line| {
                if line.is_empty() {
                    "> ".to_string()
                } else {
                    format!("> {}", line)
                }
            })
            .collect::<Vec<_>>()
            .join("\n");

        Ok(format!("{}\n\n", result))
    }
}

struct PreHandler;

impl TagHandler for PreHandler {
    fn handle(
        &self,
        element: ElementRef,
        converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        converter.context.borrow_mut().in_pre = true;

        let code_selector = Selector::parse("code").unwrap();

        let language = if let Some(code) = element.select(&code_selector).next() {
            code.value()
                .attr("class")
                .and_then(|c| c.strip_prefix("language-"))
                .unwrap_or("")
                .to_string()
        } else {
            String::new()
        };

        let text = element.text().collect::<String>();
        let text = text.trim();

        converter.context.borrow_mut().in_pre = false;

        let fence = match converter.options.code_fence_style {
            crate::markdown::CodeFenceStyle::Backticks => "```",
            crate::markdown::CodeFenceStyle::Tildes => "~~~",
        };

        Ok(format!("{}{}\n{}\n{}\n\n", fence, language, text, fence))
    }
}

struct CodeHandler;

impl TagHandler for CodeHandler {
    fn handle(
        &self,
        element: ElementRef,
        converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        let in_pre = converter.context.borrow().in_pre;
        if in_pre {
            let content: String = element.text().collect();
            return Ok(content);
        }

        let content: String = element.text().collect();
        let content = content.trim();

        if content.is_empty() {
            return Ok(String::new());
        }

        let has_backticks = content.contains('`');
        if has_backticks {
            Ok(format!("`` {} ``", content))
        } else {
            Ok(format!("`{}`", content))
        }
    }
}

struct BoldHandler;

impl TagHandler for BoldHandler {
    fn handle(
        &self,
        element: ElementRef,
        converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        let content = converter.convert_node(element)?;
        let content = content.trim();

        if content.is_empty() {
            return Ok(String::new());
        }

        Ok(format!("**{}**", content))
    }
}

struct ItalicHandler;

impl TagHandler for ItalicHandler {
    fn handle(
        &self,
        element: ElementRef,
        converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        let content = converter.convert_node(element)?;
        let content = content.trim();

        if content.is_empty() {
            return Ok(String::new());
        }

        Ok(format!("_{}_", content))
    }
}

struct StrikethroughHandler;

impl TagHandler for StrikethroughHandler {
    fn handle(
        &self,
        element: ElementRef,
        converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        let content = converter.convert_node(element)?;
        let content = content.trim();

        if content.is_empty() {
            return Ok(String::new());
        }

        Ok(format!("~~{}~~", content))
    }
}

struct MarkHandler;

impl TagHandler for MarkHandler {
    fn handle(
        &self,
        element: ElementRef,
        converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        let content = converter.convert_node(element)?;
        let content = content.trim();

        if content.is_empty() {
            return Ok(String::new());
        }

        Ok(format!("=={}==", content))
    }
}

struct SubscriptHandler;

impl TagHandler for SubscriptHandler {
    fn handle(
        &self,
        element: ElementRef,
        converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        let content = converter.convert_node(element)?;
        let content = content.trim();

        if content.is_empty() {
            return Ok(String::new());
        }

        Ok(format!("~{}~", content))
    }
}

struct SuperscriptHandler;

impl TagHandler for SuperscriptHandler {
    fn handle(
        &self,
        element: ElementRef,
        converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        let content = converter.convert_node(element)?;
        let content = content.trim();

        if content.is_empty() {
            return Ok(String::new());
        }

        Ok(format!("^{}^", content))
    }
}

struct LinkHandler;

impl TagHandler for LinkHandler {
    fn handle(
        &self,
        element: ElementRef,
        converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        let content = converter.convert_node(element)?;
        let content = content.trim();

        if content.is_empty() {
            return Ok(String::new());
        }

        let href = element.value().attr("href").unwrap_or("").to_string();
        let title = element.value().attr("title").map(|t| t.to_string());

        match converter.options.link_style {
            crate::markdown::LinkStyle::Inline => {
                if let Some(t) = title {
                    Ok(format!("[{}]({} \"{}\")", content, href, t))
                } else {
                    Ok(format!("[{}]({})", content, href))
                }
            }
            crate::markdown::LinkStyle::Reference => {
                let ref_num = converter.context.borrow().link_refs.len() + 1;
                converter
                    .context
                    .borrow_mut()
                    .link_refs
                    .push((href.clone(), content.to_string()));
                Ok(format!("[{}][{}]", content, ref_num))
            }
        }
    }
}

struct ImageHandler;

impl TagHandler for ImageHandler {
    fn handle(
        &self,
        element: ElementRef,
        _converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        let alt = element.value().attr("alt").unwrap_or("").to_string();
        let src = element.value().attr("src").unwrap_or("").to_string();
        let title = element.value().attr("title");

        if let Some(t) = title {
            Ok(format!("![{}]({} \"{}\")", alt, src, t))
        } else {
            Ok(format!("![{}]({})", alt, src))
        }
    }
}

struct ListHandler {
    ordered: bool,
}

impl TagHandler for ListHandler {
    fn handle(
        &self,
        element: ElementRef,
        converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        converter.context.borrow_mut().list_stack.push(ListInfo {
            is_ordered: self.ordered,
            counter: 0,
        });

        let content = converter.convert_node(element)?;

        let is_top_level = converter.context.borrow().list_stack.len() == 1;
        converter.context.borrow_mut().list_stack.pop();

        if is_top_level {
            Ok(format!("{}\n", content.trim_end()))
        } else {
            Ok(content)
        }
    }
}

struct ListItemHandler;

impl TagHandler for ListItemHandler {
    fn handle(
        &self,
        element: ElementRef,
        converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        let (is_ordered, counter, depth) = {
            let mut ctx = converter.context.borrow_mut();
            if let Some(list_info) = ctx.list_stack.last_mut() {
                list_info.counter += 1;
                (
                    list_info.is_ordered,
                    list_info.counter,
                    ctx.list_stack.len(),
                )
            } else {
                let content = converter.convert_node(element)?;
                return Ok(format!("{}\n", content.trim()));
            }
        };

        let indent = "  ".repeat(depth - 1);
        let marker = match (is_ordered, converter.options.list_marker) {
            (true, _) => format!("{}. ", counter),
            (false, crate::markdown::ListMarker::Dash) => "- ".to_string(),
            (false, crate::markdown::ListMarker::Asterisk) => "* ".to_string(),
            (false, crate::markdown::ListMarker::Plus) => "+ ".to_string(),
        };

        let (inline_content, block_content) = self.extract_content(element, converter)?;

        let first_line = format!("{}{}{}", indent, marker, inline_content.trim());

        if block_content.is_empty() {
            Ok(format!("{}\n", first_line))
        } else {
            let indented_block = block_content
                .lines()
                .map(|line| {
                    if line.is_empty() {
                        format!("{}", indent)
                    } else {
                        format!("{}{}", indent, line)
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            Ok(format!("{}\n{}\n", first_line, indented_block))
        }
    }
}

impl ListItemHandler {
    fn extract_content(
        &self,
        element: ElementRef,
        converter: &HtmlConverter,
    ) -> Result<(String, String), ConversionError> {
        let mut inline_content = String::new();
        let mut block_content = String::new();

        let block_elements = ["ul", "ol", "blockquote", "pre", "div", "p"];

        for node in element.children() {
            match node.value() {
                scraper::Node::Text(text) => {
                    if block_content.is_empty() {
                        inline_content.push_str(text);
                    } else {
                        block_content.push_str(text);
                    }
                }
                scraper::Node::Element(el) => {
                    let tag_name = el.name().to_lowercase();
                    let element_ref = ElementRef::wrap(node).unwrap();

                    if let Some(handler) = converter.handlers.get(tag_name.as_str()) {
                        let result = handler.handle(element_ref, converter)?;

                        if block_elements.contains(&tag_name.as_str()) {
                            if !block_content.is_empty() {
                                block_content.push('\n');
                            }
                            block_content.push_str(&result);
                        } else if block_content.is_empty() {
                            inline_content.push_str(&result);
                        } else {
                            block_content.push_str(&result);
                        }
                    } else {
                        let result = converter.convert_node(element_ref)?;
                        if block_content.is_empty() {
                            inline_content.push_str(&result);
                        } else {
                            block_content.push_str(&result);
                        }
                    }
                }
                _ => {}
            }
        }

        inline_content = normalize_whitespace(&inline_content);
        Ok((inline_content, block_content.trim_end().to_string()))
    }
}

struct TableHandler;

impl TagHandler for TableHandler {
    fn handle(
        &self,
        element: ElementRef,
        converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        converter.context.borrow_mut().table_context = Some(TableContext {
            current_row: 0,
            column_count: 0,
            alignments: Vec::new(),
            rows: Vec::new(),
        });

        let _ = converter.convert_node(element)?;

        let table_ctx = converter.context.borrow().table_context.clone();
        converter.context.borrow_mut().table_context = None;

        if let Some(table_ctx) = table_ctx {
            let mut result = String::new();

            for (i, row) in table_ctx.rows.iter().enumerate() {
                result.push('|');
                for cell in row {
                    result.push_str(&format!(" {} |", cell.trim()));
                }
                result.push('\n');

                if i == 0 {
                    result.push('|');
                    for align in &table_ctx.alignments {
                        let sep = match align {
                            TableAlign::Left => ":---",
                            TableAlign::Center => ":---:",
                            TableAlign::Right => "---:",
                            TableAlign::None => "---",
                        };
                        result.push_str(&format!(" {} |", sep));
                    }
                    result.push('\n');
                }
            }

            Ok(format!("{}\n", result.trim_end()))
        } else {
            Ok(String::new())
        }
    }
}

struct TableRowHandler {
    is_header: bool,
}

impl TagHandler for TableRowHandler {
    fn handle(
        &self,
        element: ElementRef,
        converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        {
            let mut ctx = converter.context.borrow_mut();
            if let Some(table_ctx) = &mut ctx.table_context {
                table_ctx.rows.push(Vec::new());
            }
        }

        converter.convert_node(element)?;

        Ok(String::new())
    }
}

struct TableCellHandler {
    is_header: bool,
}

impl TagHandler for TableCellHandler {
    fn handle(
        &self,
        element: ElementRef,
        converter: &HtmlConverter,
    ) -> Result<String, ConversionError> {
        let content = converter.convert_node(element)?;
        let content = content.trim().to_string();

        {
            let mut ctx = converter.context.borrow_mut();
            if let Some(table_ctx) = &mut ctx.table_context {
                if let Some(row) = table_ctx.rows.last_mut() {
                    row.push(content.clone());
                }

                if self.is_header {
                    let align = element
                        .value()
                        .attr("align")
                        .map(|a| match a.to_lowercase().as_str() {
                            "left" => TableAlign::Left,
                            "center" => TableAlign::Center,
                            "right" => TableAlign::Right,
                            _ => TableAlign::None,
                        })
                        .unwrap_or(TableAlign::None);

                    table_ctx.alignments.push(align);
                    if table_ctx.column_count < table_ctx.alignments.len() {
                        table_ctx.column_count = table_ctx.alignments.len();
                    }
                }
            }
        }

        Ok(content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heading() {
        let html = "<h1>Hello World</h1>";
        let converter = HtmlToMarkdown::new();
        let result = converter.convert(html).unwrap();
        assert_eq!(result, "# Hello World\n");
    }

    #[test]
    fn test_paragraph() {
        let html = "<p>This is a paragraph.</p>";
        let converter = HtmlToMarkdown::new();
        let result = converter.convert(html).unwrap();
        assert_eq!(result, "This is a paragraph.\n");
    }

    #[test]
    fn test_bold_and_italic() {
        let html = "<p><strong>bold</strong> and <em>italic</em></p>";
        let converter = HtmlToMarkdown::new();
        let result = converter.convert(html).unwrap();
        assert!(result.contains("**bold**"));
        assert!(result.contains("_italic_"));
    }

    #[test]
    fn test_link() {
        let html = r#"<a href="https://example.com">Example</a>"#;
        let converter = HtmlToMarkdown::new();
        let result = converter.convert(html).unwrap();
        assert_eq!(result, "[Example](https://example.com)\n");
    }

    #[test]
    fn test_unordered_list() {
        let html = "<ul><li>Item 1</li><li>Item 2</li></ul>";
        let converter = HtmlToMarkdown::new();
        let result = converter.convert(html).unwrap();
        assert!(result.contains("- Item 1"));
        assert!(result.contains("- Item 2"));
    }

    #[test]
    fn test_ordered_list() {
        let html = "<ol><li>First</li><li>Second</li></ol>";
        let converter = HtmlToMarkdown::new();
        let result = converter.convert(html).unwrap();
        assert!(result.contains("1. First"));
        assert!(result.contains("2. Second"));
    }

    #[test]
    fn test_nested_list() {
        let html = "<ul><li>Item 1<ul><li>Nested</li></ul></li><li>Item 2</li></ul>";
        let converter = HtmlToMarkdown::new();
        let result = converter.convert(html).unwrap();
        assert!(result.contains("- Item 1"));
        assert!(result.contains("  - Nested"));
    }

    #[test]
    fn test_code_block() {
        let html = r#"<pre><code class="language-rust">fn main() {}</code></pre>"#;
        let converter = HtmlToMarkdown::new();
        let result = converter.convert(html).unwrap();
        assert!(result.contains("```rust"));
        assert!(result.contains("fn main() {}"));
    }

    #[test]
    fn test_inline_code() {
        let html = "<p>Use the <code>println!</code> function.</p>";
        let converter = HtmlToMarkdown::new();
        let result = converter.convert(html).unwrap();
        assert!(result.contains("`println!`"));
    }

    #[test]
    fn test_blockquote() {
        let html = "<blockquote><p>This is a quote.</p></blockquote>";
        let converter = HtmlToMarkdown::new();
        let result = converter.convert(html).unwrap();
        assert!(result.contains("> This is a quote"));
    }

    #[test]
    fn test_table() {
        let html = r#"<table><thead><tr><th>Name</th><th>Age</th></tr></thead><tbody><tr><td>Alice</td><td>30</td></tr></tbody></table>"#;
        let converter = HtmlToMarkdown::new();
        let result = converter.convert(html).unwrap();
        assert!(result.contains("| Name | Age |"));
        assert!(result.contains("| --- | --- |"));
        assert!(result.contains("| Alice | 30 |"));
    }

    #[test]
    fn test_image() {
        let html = r#"<img src="image.png" alt="An image">"#;
        let converter = HtmlToMarkdown::new();
        let result = converter.convert(html).unwrap();
        assert_eq!(result, "![An image](image.png)\n");
    }

    #[test]
    fn test_strikethrough() {
        let html = "<del>deleted</del>";
        let converter = HtmlToMarkdown::new();
        let result = converter.convert(html).unwrap();
        assert!(result.contains("~~deleted~~"));
    }

    #[test]
    fn test_horizontal_rule() {
        let html = "<hr>";
        let converter = HtmlToMarkdown::new();
        let result = converter.convert(html).unwrap();
        assert!(result.contains("---"));
    }

    #[test]
    fn test_complex_document() {
        let html = r#"
            <!DOCTYPE html>
            <html>
            <head><title>Test</title></head>
            <body>
                <h1>Title</h1>
                <p>This is <strong>bold</strong> and <em>italic</em>.</p>
                <ul>
                    <li>Item 1</li>
                    <li>Item 2</li>
                </ul>
                <p>Check out <a href="https://example.com">this link</a>.</p>
            </body>
            </html>
        "#;
        let converter = HtmlToMarkdown::new();
        let result = converter.convert(html).unwrap();
        assert!(result.contains("# Title"));
        assert!(result.contains("**bold**"));
        assert!(result.contains("_italic_"));
        assert!(result.contains("- Item 1"));
        assert!(result.contains("[this link]"));
    }
}

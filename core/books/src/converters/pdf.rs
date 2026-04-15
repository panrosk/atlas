use std::path::Path;

use anyhow::{Context, Result};
use lopdf::Document;

use abf::container::{AbfContent, sha256_hex};
use abf::manifest::{AbfManifest, BookInfo, PdfFormatData, SourceInfo, TocEntry};

pub fn convert_pdf_to_abf_content(pdf_path: &Path) -> Result<AbfContent> {
    let source_bytes = std::fs::read(pdf_path)
        .with_context(|| format!("failed to read PDF: {}", pdf_path.display()))?;
    let source_hash = sha256_hex(&source_bytes);
    let source_filename = pdf_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("original.pdf")
        .to_string();

    let doc = Document::load(pdf_path)
        .with_context(|| format!("failed to load PDF: {}", pdf_path.display()))?;

    if doc.is_encrypted() {
        anyhow::bail!("PDF is encrypted or password-protected. Cannot convert.");
    }

    let page_count = doc.get_pages().len();
    let book_info = extract_book_info(&doc, pdf_path);

    let mut chapters: Vec<(String, Vec<u8>)> = Vec::new();
    let mut toc_entries: Vec<TocEntry> = Vec::new();

    let pages = doc.get_pages();
    let pages_vec: Vec<_> = pages.iter().collect();
    for (order, (_page_num, obj_ref)) in pages_vec.iter().enumerate() {
        let text = extract_page_text(&doc, **obj_ref).unwrap_or_default();

        let filename = format!("content/ch-{:03}.md", order);
        let title = format!("Page {}", order + 1);

        toc_entries.push(TocEntry {
            id: format!("ch-{:03}", order),
            title,
            file: filename.clone(),
            spine_order: order,
            depth: 0,
        });

        chapters.push((filename, text.into_bytes()));
    }

    let pdf_data = PdfFormatData {
        page_count,
        toc: toc_entries,
    };

    let source_info = SourceInfo {
        format: "pdf".to_string(),
        filename: source_filename,
        hash: source_hash,
        size_bytes: source_bytes.len() as u64,
    };

    let manifest = AbfManifest::new_pdf(source_info, book_info, pdf_data);

    Ok(AbfContent {
        manifest,
        chapters,
        source_bytes: Some(source_bytes),
        assets: vec![],
    })
}

fn extract_book_info(doc: &Document, pdf_path: &Path) -> BookInfo {
    let mut title = None;
    let mut authors = Vec::new();

    if let Ok(trailer) = doc.trailer.get(b"Info") {
        if let Ok(info_id) = trailer.as_reference() {
            if let Some(info_dict) = doc.get_object(info_id).ok().and_then(|o| o.as_dict().ok()) {
                if let Ok(title_obj) = info_dict.get(b"Title") {
                    if let Ok(bytes) = title_obj.as_str() {
                        title = Some(String::from_utf8_lossy(bytes).to_string());
                    }
                }
                if let Ok(author_obj) = info_dict.get(b"Author") {
                    if let Ok(bytes) = author_obj.as_str() {
                        authors.push(String::from_utf8_lossy(bytes).to_string());
                    }
                }
            }
        }
    }

    let title = title.unwrap_or_else(|| {
        pdf_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Unknown")
            .to_string()
    });

    BookInfo {
        title,
        authors,
        language: "en".to_string(),
        description: None,
    }
}

fn extract_page_text(doc: &Document, obj_ref: (u32, u16)) -> Result<String> {
    let page = doc
        .get_object(obj_ref)
        .context("failed to get page object")?
        .as_dict()
        .context("page is not a dictionary")?;

    let mut text = String::new();

    if let Ok(contents) = page.get(b"Contents") {
        match contents {
            lopdf::Object::Array(arr) => {
                for obj in arr {
                    if let lopdf::Object::Reference(ref_id) = obj {
                        if let Ok(stream) = doc.get_object(*ref_id).and_then(|o| o.as_stream()) {
                            let content = stream.content.clone();
                            text.push_str(&extract_text_from_bytes(&content));
                        }
                    }
                }
            }
            lopdf::Object::Reference(ref_id) => {
                if let Ok(stream) = doc.get_object(*ref_id).and_then(|o| o.as_stream()) {
                    let content = stream.content.clone();
                    text.push_str(&extract_text_from_bytes(&content));
                }
            }
            _ => {}
        }
    }

    if !text.ends_with('\n') {
        text.push('\n');
    }

    Ok(text)
}

fn extract_text_from_bytes(content: &[u8]) -> String {
    let content_str = String::from_utf8_lossy(content);
    let mut result = String::new();
    let mut in_text = false;

    for line in content_str.lines() {
        let line = line.trim();
        if line == "BT" {
            in_text = true;
        } else if line == "ET" {
            in_text = false;
            if !result.is_empty() && !result.ends_with('\n') {
                result.push('\n');
            }
        } else if in_text {
            if line.starts_with('(') && line.ends_with(')') {
                let text = &line[1..line.len() - 1];
                result.push_str(&decode_pdf_string(text));
            } else if line.starts_with('<') && line.ends_with('>') {
                let hex = &line[1..line.len() - 1];
                if let Ok(decoded) = hex_decode(hex) {
                    result.push_str(&String::from_utf8_lossy(&decoded));
                }
            }
        }
    }

    result
}

fn decode_pdf_string(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(&next) = chars.peek() {
                match next {
                    'n' => { result.push('\n'); chars.next(); }
                    'r' => { result.push('\r'); chars.next(); }
                    't' => { result.push('\t'); chars.next(); }
                    '(' => { result.push('('); chars.next(); }
                    ')' => { result.push(')'); chars.next(); }
                    '\\' => { result.push('\\'); chars.next(); }
                    _ => { chars.next(); }
                }
            }
        } else {
            result.push(c);
        }
    }

    result
}

fn hex_decode(hex: &str) -> Result<Vec<u8>> {
    let hex = hex.replace(" ", "");
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).context("invalid hex"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_pdf_string() {
        assert_eq!(decode_pdf_string("Hello World"), "Hello World");
        assert_eq!(decode_pdf_string("Line1\\nLine2"), "Line1\nLine2");
        assert_eq!(decode_pdf_string("Tab\\tSeparated"), "Tab\tSeparated");
        assert_eq!(decode_pdf_string("\\(parens\\)"), "(parens)");
        assert_eq!(decode_pdf_string("back\\\\slash"), "back\\slash");
    }

    #[test]
    fn test_hex_decode() {
        assert_eq!(hex_decode("48656C6C6F").unwrap(), b"Hello");
        assert_eq!(hex_decode("48 65 6C 6C 6F").unwrap(), b"Hello");
    }

    #[test]
    fn test_extract_text_from_bytes() {
        let content = b"BT\n(Hello World)\nET";
        assert_eq!(extract_text_from_bytes(content), "Hello World\n");
    }

    #[test]
    fn test_filename_fallback_for_title() {
        use std::path::PathBuf;
        let path = PathBuf::from("/some/path/My Book Title.pdf");
        let doc = Document::new();
        let book_info = extract_book_info(&doc, &path);
        assert_eq!(book_info.title, "My Book Title");
        assert_eq!(book_info.authors, Vec::<String>::new());
        assert_eq!(book_info.language, "en");
    }
}

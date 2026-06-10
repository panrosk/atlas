/// Test that converts real EPUB files from ~/atlas/books to markdown and writes
/// the generated output to a reviewable output directory.
///
/// Run with:
///   cargo test -p books --test epub_markdown_quality -- --nocapture
///
/// By default it processes ALL .epub files it finds. To process specific books,
/// set the EPUB_FILES env var as a comma-separated list of filenames:
///   EPUB_FILES="abundance.epub,a-hacker-s-mind.epub" cargo test -p books --test epub_markdown_quality -- --nocapture
///
/// Output lands in: /tmp/atlas-epub-md-test/<book-stem>/book.md
use std::path::{Path, PathBuf};

use books::converters::epub::convert_epub_to_book_content;

const BOOKS_DIR: &str = concat!(env!("HOME"), "/atlas/books");
const OUTPUT_DIR: &str = "/tmp/atlas-epub-md-test";

fn epub_files_to_test() -> Vec<PathBuf> {
    let books_dir = Path::new(BOOKS_DIR);
    if !books_dir.exists() {
        eprintln!("Books directory not found: {}", BOOKS_DIR);
        return vec![];
    }

    if let Ok(specific) = std::env::var("EPUB_FILES") {
        return specific
            .split(',')
            .map(|name| books_dir.join(name.trim()))
            .filter(|p| p.exists())
            .collect();
    }

    std::fs::read_dir(books_dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("epub"))
        .collect()
}

#[test]
fn test_epub_to_markdown_conversion() {
    let epubs = epub_files_to_test();
    if epubs.is_empty() {
        eprintln!("No EPUB files to test. Set EPUB_FILES or ensure ~/atlas/books has .epub files.");
        return;
    }

    let output_base = Path::new(OUTPUT_DIR);
    let _ = std::fs::remove_dir_all(output_base);
    std::fs::create_dir_all(output_base).unwrap();

    let mut successes = 0usize;
    let mut failures: Vec<(String, String)> = vec![];

    for epub_path in &epubs {
        let stem = epub_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown");

        eprint!("Converting: {} ... ", stem);

        match convert_epub_to_book_content(epub_path) {
            Ok(content) => {
                let book_dir = output_base.join(stem);
                std::fs::create_dir_all(&book_dir).unwrap();

                let md = content.to_markdown();
                let total_chars = md.len();
                let chapter_count = content.chapters.len();

                std::fs::write(book_dir.join("book.md"), &md).unwrap();

                eprintln!("OK  ({} chapters, {} total chars)", chapter_count, total_chars);

                assert!(chapter_count > 0, "{}: produced 0 chapters", stem);
                assert!(
                    total_chars > 100,
                    "{}: suspiciously small output ({} chars)",
                    stem,
                    total_chars
                );

                successes += 1;
            }
            Err(err) => {
                eprintln!("FAIL  ({})", err);
                failures.push((stem.to_string(), format!("{:#}", err)));
            }
        }
    }

    eprintln!("\n========================================");
    eprintln!(
        "Results: {}/{} succeeded, {} failed",
        successes,
        epubs.len(),
        failures.len()
    );
    eprintln!("Output directory: {}", OUTPUT_DIR);

    if !failures.is_empty() {
        eprintln!("\nFailed books:");
        for (name, err) in &failures {
            eprintln!("  - {}: {}", name, err);
        }
    }
    eprintln!("========================================");
}

#[test]
fn test_chapter_structure() {
    let epubs = epub_files_to_test();
    if epubs.is_empty() {
        eprintln!("No EPUB files to test.");
        return;
    }

    let epub_path = &epubs[0];
    let stem = epub_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown");

    eprintln!("Analyzing chapter structure for: {}\n", stem);

    let content = convert_epub_to_book_content(epub_path)
        .unwrap_or_else(|e| panic!("Failed to convert {}: {}", stem, e));

    eprintln!("Title: {}", content.title);
    eprintln!("Authors: {:?}", content.authors);
    eprintln!("Language: {}", content.language);
    eprintln!(
        "Description: {}",
        content.description.as_deref().unwrap_or("(none)")
    );
    eprintln!("Chapters: {}\n", content.chapters.len());

    for (i, md) in content.chapters.iter().enumerate() {
        let lines: Vec<&str> = md.lines().collect();
        let total_lines = lines.len();
        let heading_count = lines.iter().filter(|l| l.starts_with('#')).count();
        let list_count = lines
            .iter()
            .filter(|l| l.trim_start().starts_with("- ") || l.trim_start().starts_with("1. "))
            .count();
        let code_block_count = lines.iter().filter(|l| l.starts_with("```")).count() / 2;
        let link_count = md.matches("](").count();
        let image_count = md.matches("![").count();
        let has_content = total_lines > 1 && md.trim().len() > 50;

        eprintln!(
            "  ch-{:03} | {:>5} lines | {:>2} headings | {:>3} list items | {:>2} code blocks | {:>2} links | {:>2} images | {}",
            i,
            total_lines,
            heading_count,
            list_count,
            code_block_count,
            link_count,
            image_count,
            if has_content { "OK  " } else { "THIN" },
        );

        if !has_content && total_lines > 0 {
            for line in lines.iter().take(5) {
                eprintln!("    | {}", line);
            }
        }
    }
}

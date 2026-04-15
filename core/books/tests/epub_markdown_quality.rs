/// Test that converts real EPUB files from ~/atlas/books to ABF and writes the
/// generated markdown chapters to a reviewable output directory.
///
/// Run with:
///   cargo test -p books --test epub_markdown_quality -- --nocapture
///
/// By default it processes ALL .epub files it finds. To process specific books,
/// set the EPUB_FILES env var as a comma-separated list of filenames:
///   EPUB_FILES="abundance.epub,a-hacker-s-mind.epub" cargo test -p books --test epub_markdown_quality -- --nocapture
///
/// Output lands in: /tmp/atlas-epub-md-test/<book-stem>/
///   ├── manifest.json        (ABF manifest for reference)
///   ├── ch-000.md
///   ├── ch-001.md
///   └── ...
use std::path::{Path, PathBuf};

use books::converters::epub::convert_epub_to_abf_content;

const BOOKS_DIR: &str = concat!(env!("HOME"), "/atlas/books");
const OUTPUT_DIR: &str = "/tmp/atlas-epub-md-test";

fn epub_files_to_test() -> Vec<PathBuf> {
    let books_dir = Path::new(BOOKS_DIR);
    if !books_dir.exists() {
        eprintln!("Books directory not found: {}", BOOKS_DIR);
        return vec![];
    }

    // If EPUB_FILES env var is set, use those specific files
    if let Ok(files) = std::env::var("EPUB_FILES") {
        return files
            .split(',')
            .map(|f| books_dir.join(f.trim()))
            .filter(|p| {
                if !p.exists() {
                    eprintln!("WARNING: {} not found, skipping", p.display());
                    false
                } else {
                    true
                }
            })
            .collect();
    }

    // Otherwise collect all .epub files
    let mut epubs: Vec<PathBuf> = std::fs::read_dir(books_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("epub"))
        .collect();
    epubs.sort();
    epubs
}

#[test]
fn test_epub_to_markdown_quality() {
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

        match convert_epub_to_abf_content(epub_path) {
            Ok(content) => {
                let book_dir = output_base.join(stem);
                std::fs::create_dir_all(&book_dir).unwrap();

                // Write manifest
                let manifest_json =
                    serde_json::to_string_pretty(&content.manifest).unwrap_or_default();
                std::fs::write(book_dir.join("manifest.json"), &manifest_json).unwrap();

                // Write each chapter markdown
                let mut total_chars = 0usize;
                let mut empty_chapters = 0usize;

                for (filename, bytes) in &content.chapters {
                    let md = String::from_utf8_lossy(bytes);
                    total_chars += md.len();

                    // Strip the "content/" prefix for the output filename
                    let out_name = filename.strip_prefix("content/").unwrap_or(filename);
                    std::fs::write(book_dir.join(out_name), md.as_ref()).unwrap();

                    // Check for suspiciously empty chapters
                    let trimmed = md.trim();
                    if trimmed.is_empty() || trimmed.lines().count() <= 1 {
                        empty_chapters += 1;
                    }
                }

                let chapter_count = content.chapters.len();
                let toc_count = content
                    .manifest
                    .format_data
                    .epub
                    .as_ref()
                    .map(|e| e.toc.len())
                    .unwrap_or(0);

                eprintln!(
                    "OK  ({} chapters, {} TOC entries, {} total chars, {} empty chapters)",
                    chapter_count, toc_count, total_chars, empty_chapters
                );

                // Basic quality assertions
                assert!(
                    chapter_count > 0,
                    "{}: produced 0 chapters",
                    stem
                );
                assert!(
                    total_chars > 100,
                    "{}: suspiciously small output ({} chars)",
                    stem,
                    total_chars
                );

                // Warn (but don't fail) if many chapters are empty
                if empty_chapters > chapter_count / 2 && chapter_count > 2 {
                    eprintln!(
                        "  WARNING: {}/{} chapters are empty or trivial for {}",
                        empty_chapters, chapter_count, stem
                    );
                }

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

    // Don't hard-fail the whole test if some books fail — you want to see the
    // report for all books. Uncomment the assert below if you want strict mode:
    // assert!(failures.is_empty(), "{} books failed to convert", failures.len());
}

/// Detailed per-chapter analysis: checks markdown structure quality for a
/// single book. Useful for debugging a specific book's conversion issues.
///
/// Run with:
///   EPUB_FILES="abundance.epub" cargo test -p books --test epub_markdown_quality test_chapter_structure -- --nocapture
#[test]
fn test_chapter_structure() {
    let epubs = epub_files_to_test();
    if epubs.is_empty() {
        eprintln!("No EPUB files to test.");
        return;
    }

    // Only analyze the first book (use EPUB_FILES to pick which one)
    let epub_path = &epubs[0];
    let stem = epub_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown");

    eprintln!("Analyzing chapter structure for: {}\n", stem);

    let content = convert_epub_to_abf_content(epub_path)
        .unwrap_or_else(|e| panic!("Failed to convert {}: {}", stem, e));

    eprintln!("Title: {}", content.manifest.book.title);
    eprintln!("Authors: {:?}", content.manifest.book.authors);
    eprintln!("Language: {}", content.manifest.book.language);
    eprintln!(
        "Description: {}",
        content.manifest.book.description.as_deref().unwrap_or("(none)")
    );
    eprintln!("Chapters: {}\n", content.chapters.len());

    for (i, (_filename, bytes)) in content.chapters.iter().enumerate() {
        let md = String::from_utf8_lossy(bytes);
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
        let _empty_line_count = lines.iter().filter(|l| l.trim().is_empty()).count();
        let has_content = total_lines > 1 && md.trim().len() > 50;

        // TOC title for this chapter
        let toc_title = content
            .manifest
            .format_data
            .epub
            .as_ref()
            .and_then(|e| e.toc.get(i))
            .map(|t| t.title.as_str())
            .unwrap_or("(no toc entry)");

        eprintln!(
            "  ch-{:03} | {:>5} lines | {:>2} headings | {:>3} list items | {:>2} code blocks | {:>2} links | {:>2} images | {} | \"{}\"",
            i,
            total_lines,
            heading_count,
            list_count,
            code_block_count,
            link_count,
            image_count,
            if has_content { "OK  " } else { "THIN" },
            toc_title
        );

        // Show first 5 lines as preview
        if !has_content && total_lines > 0 {
            for line in lines.iter().take(5) {
                eprintln!("    | {}", line);
            }
        }
    }
}

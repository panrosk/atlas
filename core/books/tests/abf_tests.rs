/// ABF module tests — covers container, reader, annotations, reading_session.
use abf::annotations::{AnnotationStore, Highlight};
use abf::container::{create_abf_from_content, open_abf};
use abf::manifest::AbfManifest;
use abf::reader::AbfReader;
use abf::reading_session::{ReadingPosition, ReadingSession, compute_progress};
use books::converters::epub::convert_epub_to_abf_content;
use tempfile::TempDir;

// ============================================================================
// Helpers: build a minimal synthetic EPUB ZIP in memory
// ============================================================================

fn build_minimal_epub(dir: &std::path::Path) -> std::path::PathBuf {
    use std::io::Write;
    use zip::CompressionMethod;
    use zip::write::SimpleFileOptions;

    let epub_path = dir.join("test.epub");
    let file = std::fs::File::create(&epub_path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);

    // mimetype
    zip.start_file("mimetype", opts).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();

    // META-INF/container.xml
    zip.start_file("META-INF/container.xml", opts).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#,
    )
    .unwrap();

    // OEBPS/content.opf
    zip.start_file("OEBPS/content.opf", opts).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<package version="3.0" xmlns="http://www.idpf.org/2007/opf" unique-identifier="uid">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:title>Test Book</dc:title>
    <dc:creator>Jane Doe</dc:creator>
    <dc:language>en</dc:language>
    <dc:identifier id="uid">urn:isbn:0000000000</dc:identifier>
    <dc:description>A test book.</dc:description>
  </metadata>
  <manifest>
    <item id="ch1" href="ch1.html" media-type="application/xhtml+xml"/>
    <item id="ch2" href="ch2.html" media-type="application/xhtml+xml"/>
    <item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
  </manifest>
  <spine toc="ncx">
    <itemref idref="ch1"/>
    <itemref idref="ch2"/>
  </spine>
</package>"#,
    )
    .unwrap();

    // OEBPS/toc.ncx
    zip.start_file("OEBPS/toc.ncx", opts).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?>
<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1">
  <navMap>
    <navPoint id="p1"><navLabel><text>Introduction</text></navLabel><content src="ch1.html"/></navPoint>
    <navPoint id="p2"><navLabel><text>Chapter One</text></navLabel><content src="ch2.html"/></navPoint>
  </navMap>
</ncx>"#,
    )
    .unwrap();

    // OEBPS/ch1.html
    zip.start_file("OEBPS/ch1.html", opts).unwrap();
    zip.write_all(
        br#"<!DOCTYPE html>
<html><body>
<h1>Introduction</h1>
<p>This is the <strong>first</strong> chapter.</p>
<ul><li>Item A</li><li>Item B</li></ul>
</body></html>"#,
    )
    .unwrap();

    // OEBPS/ch2.html
    zip.start_file("OEBPS/ch2.html", opts).unwrap();
    zip.write_all(
        br#"<!DOCTYPE html>
<html><body>
<h2>Chapter One</h2>
<p>A <em>paragraph</em> with a table:</p>
<table>
  <thead><tr><th>Col A</th><th>Col B</th></tr></thead>
  <tbody><tr><td>1</td><td>2</td></tr></tbody>
</table>
</body></html>"#,
    )
    .unwrap();

    zip.finish().unwrap();
    epub_path
}

/// Helper: convert epub → AbfContent → write to dest_dir, return abf path
fn create_abf_from_epub(epub_path: &std::path::Path, dest_dir: &std::path::Path) -> std::path::PathBuf {
    let stem = epub_path.file_stem().and_then(|s| s.to_str()).unwrap_or("test");
    let dest = dest_dir.join(format!("{}.abf", stem));
    let content = convert_epub_to_abf_content(epub_path).unwrap();
    create_abf_from_content(content, &dest).unwrap()
}

// ============================================================================
// OPF metadata extraction
// ============================================================================

#[test]
fn test_opf_metadata_extraction() {
    let dir = TempDir::new().unwrap();
    let epub_path = build_minimal_epub(dir.path());
    let content = convert_epub_to_abf_content(&epub_path).unwrap();

    assert_eq!(content.manifest.book.title, "Test Book");
    assert_eq!(content.manifest.book.authors, vec!["Jane Doe"]);
    assert_eq!(content.manifest.book.language, "en");
    assert_eq!(
        content.manifest.book.description.as_deref(),
        Some("A test book.")
    );
    let epub_data = content.manifest.format_data.epub.as_ref().unwrap();
    assert_eq!(epub_data.epub_version, "3.0");
    assert_eq!(epub_data.toc.len(), 2);
    assert_eq!(epub_data.toc[0].title, "Introduction");
    assert_eq!(epub_data.toc[1].title, "Chapter One");
}

// ============================================================================
// HTML-to-markdown conversion
// ============================================================================

#[test]
fn test_html_to_markdown_headings_and_lists() {
    let dir = TempDir::new().unwrap();
    let epub_path = build_minimal_epub(dir.path());
    let content = convert_epub_to_abf_content(&epub_path).unwrap();

    let ch1 = std::str::from_utf8(&content.chapters[0].1).unwrap();
    assert!(ch1.contains("# Introduction"), "expected h1: {}", ch1);
    assert!(ch1.contains("**first**"), "expected bold: {}", ch1);
    assert!(ch1.contains("- Item A"), "expected list item: {}", ch1);
    assert!(ch1.contains("- Item B"), "expected list item: {}", ch1);

    let ch2 = std::str::from_utf8(&content.chapters[1].1).unwrap();
    assert!(ch2.contains("## Chapter One"), "expected h2: {}", ch2);
    assert!(ch2.contains("_paragraph_"), "expected italic: {}", ch2);
    assert!(ch2.contains("| Col A |"), "expected table header: {}", ch2);
    assert!(ch2.contains("---"), "expected table separator: {}", ch2);
}

// ============================================================================
// Integration test: create_abf_from_content with real EPUB
// ============================================================================

#[test]
fn test_create_abf_structure() {
    use std::io::Read;

    let src_dir = TempDir::new().unwrap();
    let dest_dir = TempDir::new().unwrap();
    let epub_path = build_minimal_epub(src_dir.path());

    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    assert!(abf_path.exists());
    assert!(abf_path.extension().map(|e| e == "abf").unwrap_or(false));

    let f = std::fs::File::open(&abf_path).unwrap();
    let mut archive = zip::ZipArchive::new(f).unwrap();
    let names: Vec<String> = (0..archive.len())
        .map(|i| archive.by_index(i).unwrap().name().to_string())
        .collect();

    assert!(names.iter().any(|n| n == "manifest.json"), "missing manifest.json");
    assert!(names.iter().any(|n| n == "source/test.epub"), "missing source file");
    assert!(names.iter().any(|n| n == "annotations/highlights.json"), "missing highlights");
    assert!(names.iter().any(|n| n == "annotations/notes.json"), "missing notes");
    assert!(names.iter().any(|n| n == "reading-sessions/default.json"), "missing session");

    let ch_count = names.iter().filter(|n| n.starts_with("content/ch-")).count();
    assert_eq!(ch_count, 2, "expected 2 chapters, got {}", ch_count);

    let mut entry = archive.by_name("manifest.json").unwrap();
    let mut manifest_str = String::new();
    entry.read_to_string(&mut manifest_str).unwrap();
    let manifest: AbfManifest = serde_json::from_str(&manifest_str).unwrap();
    assert_eq!(manifest.book.title, "Test Book");
    assert_eq!(manifest.source.format, "epub");
    assert!(manifest.source.hash.starts_with("sha256:"));
}

// ============================================================================
// Source hash verification on open_abf
// ============================================================================

#[test]
fn test_open_abf_hash_verification() {
    let src_dir = TempDir::new().unwrap();
    let dest_dir = TempDir::new().unwrap();
    let epub_path = build_minimal_epub(src_dir.path());
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());

    let handle = open_abf(&abf_path).unwrap();
    assert_eq!(handle.read_manifest().book.title, "Test Book");

    let ch0 = handle.read_chapter("content/ch-000.md").unwrap();
    assert!(ch0.contains("Introduction"));
}

// ============================================================================
// Reading position round-trip
// ============================================================================

#[test]
fn test_reading_position_round_trip() {
    let src_dir = TempDir::new().unwrap();
    let dest_dir = TempDir::new().unwrap();
    let epub_path = build_minimal_epub(src_dir.path());
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());

    let handle = open_abf(&abf_path).unwrap();

    let session = ReadingSession {
        position: Some(ReadingPosition {
            file: "content/ch-001.md".to_string(),
            char_offset: 42,
            progress: 0.55,
        }),
        stats: Default::default(),
    };

    handle.write_session(&session).unwrap();
    let loaded = handle.read_session().unwrap();
    let pos = loaded.position.unwrap();
    assert_eq!(pos.file, "content/ch-001.md");
    assert_eq!(pos.char_offset, 42);
    assert!((pos.progress - 0.55).abs() < 1e-9);
}

// ============================================================================
// Highlight round-trip
// ============================================================================

#[test]
fn test_highlight_round_trip() {
    let src_dir = TempDir::new().unwrap();
    let dest_dir = TempDir::new().unwrap();
    let epub_path = build_minimal_epub(src_dir.path());
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());

    let handle = open_abf(&abf_path).unwrap();

    let highlight = Highlight {
        id: "h1".to_string(),
        file: "content/ch-000.md".to_string(),
        start: 10,
        end: 30,
        text: "first chapter".to_string(),
        created_at: "2026-03-12T00:00:00Z".to_string(),
    };
    let store = AnnotationStore {
        highlights: vec![highlight],
        notes: vec![],
    };

    handle.write_annotations(&store).unwrap();
    let loaded = handle.read_annotations().unwrap();
    assert_eq!(loaded.highlights.len(), 1);
    let h = &loaded.highlights[0];
    assert_eq!(h.id, "h1");
    assert_eq!(h.file, "content/ch-000.md");
    assert_eq!(h.start, 10);
    assert_eq!(h.end, 30);
    assert_eq!(h.text, "first chapter");
}

// ============================================================================
// Progress computation unit test
// ============================================================================

#[test]
fn test_compute_progress() {
    let files = vec![
        ("content/ch-000.md".to_string(), 100usize),
        ("content/ch-001.md".to_string(), 200usize),
        ("content/ch-002.md".to_string(), 100usize),
    ];
    let p = compute_progress(&files, "content/ch-001.md", 0);
    assert!((p - 100.0 / 400.0).abs() < 1e-9, "progress={}", p);

    let p = compute_progress(&files, "content/ch-001.md", 100);
    assert!((p - 200.0 / 400.0).abs() < 1e-9, "progress={}", p);
}

// ============================================================================
// AbfReader tests
// ============================================================================

#[test]
fn test_abf_reader_open_chapter_count_and_title() {
    let src_dir = TempDir::new().unwrap();
    let dest_dir = TempDir::new().unwrap();
    let epub_path = build_minimal_epub(src_dir.path());
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();

    let reader = AbfReader::open(handle).unwrap();
    let info = reader.chapter_info();

    assert_eq!(info.total, 2, "expected 2 chapters");
    assert_eq!(info.index, 0);
    assert_eq!(info.title, "Introduction");
    assert_eq!(info.char_offset, 0);
}

#[test]
fn test_abf_reader_navigation() {
    let src_dir = TempDir::new().unwrap();
    let dest_dir = TempDir::new().unwrap();
    let epub_path = build_minimal_epub(src_dir.path());
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    let moved = reader.next_chapter().unwrap();
    assert!(moved);
    assert_eq!(reader.chapter_info().index, 1);
    assert_eq!(reader.chapter_info().char_offset, 0);

    let moved = reader.next_chapter().unwrap();
    assert!(!moved, "should return false at boundary");
    assert_eq!(reader.chapter_info().index, 1);

    let moved = reader.prev_chapter().unwrap();
    assert!(moved);
    assert_eq!(reader.chapter_info().index, 0);

    let moved = reader.prev_chapter().unwrap();
    assert!(!moved, "should return false at boundary");
    assert_eq!(reader.chapter_info().index, 0);
}

#[test]
fn test_abf_reader_save_restore_position() {
    let src_dir = TempDir::new().unwrap();
    let dest_dir = TempDir::new().unwrap();
    let epub_path = build_minimal_epub(src_dir.path());
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());

    {
        let handle = open_abf(&abf_path).unwrap();
        let mut reader = AbfReader::open(handle).unwrap();
        reader.next_chapter().unwrap();
        reader.set_offset(250);
        reader.save().unwrap();
    }

    let handle = open_abf(&abf_path).unwrap();
    let reader = AbfReader::open(handle).unwrap();
    let info = reader.chapter_info();
    assert_eq!(info.index, 1);
    assert_eq!(info.char_offset, 250);
}

#[test]
fn test_abf_reader_progress() {
    let src_dir = TempDir::new().unwrap();
    let dest_dir = TempDir::new().unwrap();
    let epub_path = build_minimal_epub(src_dir.path());
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    let p0 = reader.progress();
    assert!((p0 - 0.0).abs() < 1e-9, "progress at start should be 0.0, got {}", p0);

    reader.next_chapter().unwrap();
    let p1 = reader.progress();
    assert!(p1 > p0, "progress should increase: {} -> {}", p0, p1);
}

#[test]
fn test_abf_reader_worm_epub_integration() {
    let worm_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("sample")
        .join("worm.epub");

    if !worm_path.exists() {
        eprintln!("worm.epub not found at {:?}, skipping integration test", worm_path);
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&worm_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    let total = reader.chapter_info().total;
    assert!(total >= 3, "expected at least 3 chapters, got {}", total);

    let mut last_progress = -1.0f64;
    for i in 0..3 {
        let content = reader.chapter_content().unwrap();
        assert!(!content.is_empty(), "chapter {} content should not be empty", i);

        let p = reader.progress();
        assert!(p >= last_progress, "progress should be non-decreasing at chapter {}: {} -> {}", i, last_progress, p);
        last_progress = p;

        if i < 2 {
            reader.next_chapter().unwrap();
        }
    }
}

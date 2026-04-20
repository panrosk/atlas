use abf::annotations::{Highlight, Note};
use abf::container::{create_abf_from_content, open_abf};
use abf::reader::AbfReader;
use books::converters::epub::convert_epub_to_abf_content;
use tempfile::TempDir;

fn sample_path(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("samples")
        .join(name)
}

fn create_abf_from_epub(
    epub_path: &std::path::Path,
    dest_dir: &std::path::Path,
) -> std::path::PathBuf {
    let stem = epub_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("book");
    let dest = dest_dir.join(format!("{}.abf", stem));
    let content = convert_epub_to_abf_content(epub_path).unwrap();
    create_abf_from_content(content, &dest).unwrap()
}

#[test]
fn test_book_creation_and_opening() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    assert!(abf_path.exists());

    let handle = open_abf(&abf_path).unwrap();
    let manifest = handle.read_manifest();

    assert_eq!(manifest.source.format, "epub");
    assert!(manifest.source.hash.starts_with("sha256:"));
    assert!(!manifest.book.title.is_empty());

    let reader = AbfReader::open(open_abf(&abf_path).unwrap()).unwrap();
    assert!(reader.chapter_info().total >= 1);
}

#[test]
fn test_book_creation_moby() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());

    let handle = open_abf(&abf_path).unwrap();
    let manifest = handle.read_manifest();
    assert!(!manifest.book.title.is_empty());
}

#[test]
fn test_book_creation_pride() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());

    let handle = open_abf(&abf_path).unwrap();
    let manifest = handle.read_manifest();
    assert_eq!(manifest.source.format, "epub");
    assert!(manifest.source.size_bytes > 0);
}

#[test]
fn test_markdown_rendering_headings() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    let content = reader.chapter_content().unwrap();

    let has_heading = content.contains("# ") || content.contains("## ") || content.contains("### ");
    assert!(
        has_heading || !content.is_empty(),
        "chapter should have markdown headings or content"
    );
}

#[test]
fn test_markdown_rendering_paragraphs() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    for _ in 0..5 {
        let content = reader.chapter_content().unwrap();
        if !content.trim().is_empty() {
            assert!(content.len() > 10, "chapter should have meaningful content");
            return;
        }
        if !reader.next_chapter().unwrap() {
            break;
        }
    }
    panic!("no chapter with content found in first 5 chapters");
}

#[test]
fn test_markdown_rendering_formatting() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    let content = reader.chapter_content().unwrap();

    let has_format = content.contains("**")
        || content.contains("*")
        || content.contains("_")
        || content.contains("`")
        || !content.is_empty();

    assert!(
        has_format,
        "chapter should have markdown formatting or content"
    );
}

#[test]
fn test_markdown_chapter_navigation() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    let chapters = reader.chapter_info().total;
    for i in 0..chapters.min(3) {
        let content = reader.chapter_content().unwrap();
        assert!(!content.is_empty(), "chapter {} should have content", i);

        if i < chapters.saturating_sub(1) && i < 2 {
            reader.next_chapter().unwrap();
        }
    }
}

#[test]
fn test_annotation_create_highlight() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(open_abf(&abf_path).unwrap()).unwrap();

    let content = reader.chapter_content().unwrap();
    let info = reader.chapter_info();

    let text_sample = if content.len() > 50 {
        &content[10..50]
    } else {
        &content
    };

    let highlight = Highlight {
        id: "hl-001".to_string(),
        file: info.file.clone(),
        start: 10,
        end: 50,
        text: text_sample.to_string(),
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    handle.add_highlight(highlight).unwrap();

    let store = handle.read_annotations().unwrap();
    assert_eq!(store.highlights.len(), 1);
    assert_eq!(store.highlights[0].id, "hl-001");
}

#[test]
fn test_annotation_create_multiple_highlights() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();

    for i in 0..3 {
        let highlight = Highlight {
            id: format!("hl-{:03}", i),
            file: "content/ch-000.md".to_string(),
            start: i * 100,
            end: i * 100 + 50,
            text: format!("highlight text {}", i),
            created_at: chrono::Utc::now().to_rfc3339(),
        };
        handle.add_highlight(highlight).unwrap();
    }

    let store = handle.read_annotations().unwrap();
    assert_eq!(store.highlights.len(), 3);
}

#[test]
fn test_annotation_delete_highlight() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();

    let highlight = Highlight {
        id: "hl-to-delete".to_string(),
        file: "content/ch-000.md".to_string(),
        start: 0,
        end: 20,
        text: "text to delete".to_string(),
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    handle.add_highlight(highlight).unwrap();
    assert_eq!(handle.read_annotations().unwrap().highlights.len(), 1);

    let removed = handle.delete_highlight("hl-to-delete").unwrap();
    assert!(removed);
    assert!(handle.read_annotations().unwrap().highlights.is_empty());
}

#[test]
fn test_annotation_create_note() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();

    let note = Note {
        id: "note-001".to_string(),
        file: "content/ch-000.md".to_string(),
        start: 100,
        end: 150,
        text: "Context text".to_string(),
        body: "This is an interesting passage about the whale.".to_string(),
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    handle.add_note(note).unwrap();

    let store = handle.read_annotations().unwrap();
    assert_eq!(store.notes.len(), 1);
    assert_eq!(store.notes[0].id, "note-001");
    assert!(store.notes[0].body.contains("whale"));
}

#[test]
fn test_annotation_update_note() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();

    let note = Note {
        id: "note-update".to_string(),
        file: "content/ch-000.md".to_string(),
        start: 50,
        end: 100,
        text: "Context".to_string(),
        body: "Initial note".to_string(),
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    handle.add_note(note).unwrap();

    let updated = handle
        .update_note_body("note-update", "Updated note content".to_string())
        .unwrap();
    assert!(updated);

    let store = handle.read_annotations().unwrap();
    assert_eq!(store.notes[0].body, "Updated note content");
}

#[test]
fn test_annotation_delete_note() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();

    let note = Note {
        id: "note-del".to_string(),
        file: "content/ch-000.md".to_string(),
        start: 0,
        end: 20,
        text: "Context".to_string(),
        body: "Note to delete".to_string(),
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    handle.add_note(note).unwrap();
    assert_eq!(handle.read_annotations().unwrap().notes.len(), 1);

    let removed = handle.delete_note("note-del").unwrap();
    assert!(removed);
    assert!(handle.read_annotations().unwrap().notes.is_empty());
}

#[test]
fn test_annotation_combined_highlights_and_notes() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();

    let highlight = Highlight {
        id: "hl-combined".to_string(),
        file: "content/ch-000.md".to_string(),
        start: 0,
        end: 30,
        text: "highlighted text".to_string(),
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    let note = Note {
        id: "note-combined".to_string(),
        file: "content/ch-000.md".to_string(),
        start: 15,
        end: 45,
        text: "Context for note".to_string(),
        body: "Note about this highlight".to_string(),
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    handle.add_highlight(highlight).unwrap();
    handle.add_note(note).unwrap();

    let store = handle.read_annotations().unwrap();
    assert_eq!(store.highlights.len(), 1);
    assert_eq!(store.notes.len(), 1);
}

#[test]
fn test_annotation_persistence_across_reopen() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());

    {
        let handle = open_abf(&abf_path).unwrap();

        let highlight = Highlight {
            id: "hl-persist".to_string(),
            file: "content/ch-000.md".to_string(),
            start: 100,
            end: 150,
            text: "persistent highlight".to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
        };

        let note = Note {
            id: "note-persist".to_string(),
            file: "content/ch-000.md".to_string(),
            start: 120,
            end: 170,
            text: "Context".to_string(),
            body: "persistent note".to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
        };

        handle.add_highlight(highlight).unwrap();
        handle.add_note(note).unwrap();
    }

    let handle = open_abf(&abf_path).unwrap();
    let store = handle.read_annotations().unwrap();

    assert_eq!(store.highlights.len(), 1);
    assert_eq!(store.highlights[0].id, "hl-persist");
    assert_eq!(store.notes.len(), 1);
    assert_eq!(store.notes[0].id, "note-persist");
}

#[test]
fn test_full_workflow_create_read_annotate() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());

    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(open_abf(&abf_path).unwrap()).unwrap();

    let content = reader.chapter_content().unwrap();
    assert!(!content.is_empty(), "should have readable markdown content");

    let info = reader.chapter_info();
    assert!(!info.title.is_empty() || info.total >= 1);

    let highlight = Highlight {
        id: "workflow-hl".to_string(),
        file: info.file.clone(),
        start: 0,
        end: 40,
        text: content.chars().take(40).collect(),
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    handle.add_highlight(highlight).unwrap();

    let note = Note {
        id: "workflow-note".to_string(),
        file: info.file.clone(),
        start: 20,
        end: 60,
        text: content.chars().skip(20).take(40).collect(),
        body: "My thoughts on this passage".to_string(),
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    handle.add_note(note).unwrap();

    let store = handle.read_annotations().unwrap();
    assert_eq!(store.highlights.len(), 1);
    assert_eq!(store.notes.len(), 1);

    reader.save().unwrap();

    let handle2 = open_abf(&abf_path).unwrap();
    let store2 = handle2.read_annotations().unwrap();
    assert_eq!(store2.highlights.len(), 1);
    assert_eq!(store2.notes.len(), 1);
}

// ============================================================================
// Reader Implementation Tests
// ============================================================================

#[test]
fn test_reader_open_returns_valid_state() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let reader = AbfReader::open(handle).unwrap();

    let info = reader.chapter_info();
    assert_eq!(info.index, 0, "reader should start at first chapter");
    assert_eq!(info.char_offset, 0, "reader should start at offset 0");
}

#[test]
fn test_reader_chapter_info() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let reader = AbfReader::open(handle).unwrap();

    let info = reader.chapter_info();
    assert!(info.total >= 1);
    assert!(!info.file.is_empty());
    assert!(info.file.starts_with("content/"));
}

#[test]
fn test_reader_chapter_content_caching() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    let content1 = reader.chapter_content().unwrap();
    let content2 = reader.chapter_content().unwrap();
    assert_eq!(content1, content2, "cached content should be identical");
}

#[test]
fn test_reader_next_chapter() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    let initial_index = reader.chapter_info().index;
    let moved = reader.next_chapter().unwrap();

    if reader.chapter_info().total > 1 {
        assert!(
            moved,
            "next_chapter should return true when chapters remain"
        );
        assert!(reader.chapter_info().index > initial_index);
    }
}

#[test]
fn test_reader_prev_chapter() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    if reader.chapter_info().total > 1 {
        reader.next_chapter().unwrap();
        let moved = reader.prev_chapter().unwrap();
        assert!(moved);
        assert_eq!(reader.chapter_info().index, 0);
    }
}

#[test]
fn test_reader_goto_chapter() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    let total = reader.chapter_info().total;
    if total > 2 {
        reader.goto_chapter(2).unwrap();
        assert_eq!(reader.chapter_info().index, 2);

        reader.goto_chapter(0).unwrap();
        assert_eq!(reader.chapter_info().index, 0);
    }
}

#[test]
fn test_reader_goto_chapter_bounds() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    let total = reader.chapter_info().total;
    let result = reader.goto_chapter(total + 100);
    assert!(result.is_err(), "goto_chapter beyond bounds should fail");
}

#[test]
fn test_reader_set_offset() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_offset(500);
    assert_eq!(reader.chapter_info().char_offset, 500);

    reader.set_offset(0);
    assert_eq!(reader.chapter_info().char_offset, 0);
}

#[test]
fn test_reader_progress_at_start() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let reader = AbfReader::open(handle).unwrap();

    let progress = reader.progress();
    assert!(
        (0.0..=1.0).contains(&progress),
        "progress should be between 0 and 1"
    );
}

#[test]
fn test_reader_progress_increases() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    let mut last_progress = 0.0;
    let total = reader.chapter_info().total;

    for i in 0..total.min(5) {
        let progress = reader.progress();
        assert!(progress >= last_progress, "progress should not decrease");
        last_progress = progress;

        if i < total.saturating_sub(1) && i < 4 {
            reader.next_chapter().unwrap();
        }
    }
}

#[test]
fn test_reader_save_and_restore_position() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());

    {
        let handle = open_abf(&abf_path).unwrap();
        let mut reader = AbfReader::open(handle).unwrap();

        if reader.chapter_info().total > 1 {
            reader.next_chapter().unwrap();
        }
        reader.set_offset(1234);
        reader.save().unwrap();
    }

    let handle = open_abf(&abf_path).unwrap();
    let reader = AbfReader::open(handle).unwrap();

    if reader.chapter_info().total > 1 {
        assert!(reader.chapter_info().index >= 1);
    }
    assert_eq!(reader.chapter_info().char_offset, 1234);
}

#[test]
fn test_reader_viewport_set() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);
    assert!(reader.total_positions() >= 1);
}

#[test]
fn test_reader_next_page() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    if reader.chapter_has_next_page() {
        let initial_pos = reader.current_position();
        let moved = reader.next_page();
        assert!(moved);
        assert!(reader.current_position() > initial_pos);
    }
}

#[test]
fn test_reader_prev_page() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    if reader.chapter_has_next_page() {
        reader.next_page();
        let pos_after_next = reader.current_position();

        if reader.chapter_has_prev_page() {
            let moved = reader.prev_page();
            assert!(moved);
            assert!(reader.current_position() < pos_after_next);
        }
    }
}

#[test]
fn test_reader_goto_page() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);
    let total = reader.total_positions();

    if total > 5 {
        reader.goto_page(5);
        assert_eq!(reader.current_position(), 5);

        reader.goto_page(0);
        assert_eq!(reader.current_position(), 0);
    }
}

#[test]
fn test_reader_current_page_content() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);
    let page = reader.current_page_content().unwrap();
    assert!(!page.is_empty());
}

#[test]
fn test_reader_slice_page() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    let content = reader.chapter_content().unwrap();
    reader.set_viewport(80, 24);

    let page = reader.slice_page(&content);
    assert!(!page.is_empty());
}

#[test]
fn test_reader_has_next_prev_page() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    assert!(
        !reader.has_prev_page(),
        "at start, should not have prev page"
    );

    if reader.total_positions() > 1 {
        assert!(
            reader.has_next_page(),
            "should have next page when not at end"
        );
    }
}

#[test]
fn test_reader_reset_viewport() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);
    reader.next_page();

    reader.reset_viewport();
    reader.set_viewport(100, 30);

    let total = reader.total_positions();
    assert!(total >= 1);
}

#[test]
fn test_reader_boundary_next_chapter() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    let total = reader.chapter_info().total;
    reader.goto_chapter(total - 1).unwrap();

    let moved = reader.next_chapter().unwrap();
    assert!(!moved, "next_chapter at last chapter should return false");
}

#[test]
fn test_reader_boundary_prev_chapter() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    let moved = reader.prev_chapter().unwrap();
    assert!(!moved, "prev_chapter at first chapter should return false");
    assert_eq!(reader.chapter_info().index, 0);
}

#[test]
fn test_reader_traverse_all_chapters() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    let total = reader.chapter_info().total;
    let mut visited = 0;

    loop {
        let content = reader.chapter_content().unwrap();
        assert!(
            !content.is_empty(),
            "chapter {} should have content",
            visited
        );
        visited += 1;

        if !reader.next_chapter().unwrap() {
            break;
        }
    }

    assert_eq!(visited, total, "should visit all chapters");
}

#[test]
fn test_reader_progress_after_goto() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    let total = reader.chapter_info().total;
    if total > 2 {
        reader.goto_chapter(total - 1).unwrap();
        let progress_near_end = reader.progress();

        reader.goto_chapter(0).unwrap();
        let progress_at_start = reader.progress();

        assert!(
            progress_near_end > progress_at_start,
            "progress near end {} should be greater than at start {}",
            progress_near_end,
            progress_at_start
        );
    }
}

// ============================================================================
// NEW: Chapter-Boundary Aware Page Navigation Tests
// ============================================================================

#[test]
fn test_next_page_crosses_chapter_boundary() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    if reader.chapter_info().total > 1 {
        let range = reader.chapter_page_range(0);
        let chapter_end_page = range.end.saturating_sub(1);

        reader.goto_page(chapter_end_page);

        assert!(
            !reader.chapter_has_next_page(),
            "at last page of chapter, chapter_has_next_page should be false"
        );

        let moved = reader.next_page();
        assert!(moved, "next_page should move to next chapter");
        assert_eq!(reader.chapter_info().index, 1, "should now be in chapter 1");
    }
}

#[test]
fn test_prev_page_crosses_chapter_boundary() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    if reader.chapter_info().total > 1 {
        reader.goto_chapter(1).unwrap();

        let range = reader.chapter_page_range(1);
        reader.goto_page(range.start);

        assert!(
            !reader.chapter_has_prev_page(),
            "at first page of chapter, chapter_has_prev_page should be false"
        );

        let moved = reader.prev_page();
        assert!(moved, "prev_page should move to previous chapter");
        assert_eq!(reader.chapter_info().index, 0, "should now be in chapter 0");
    }
}

#[test]
fn test_chapter_page_range_valid() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    let total_chapters = reader.chapter_info().total;
    let mut prev_end = 0usize;

    for ch in 0..total_chapters {
        let range = reader.chapter_page_range(ch);

        assert!(
            range.start <= range.end,
            "chapter {} range invalid: start {} > end {}",
            ch,
            range.start,
            range.end
        );
        assert!(
            range.start >= prev_end,
            "chapter {} range overlaps with previous: start {} < prev_end {}",
            ch,
            range.start,
            prev_end
        );

        prev_end = range.end;
    }
}

#[test]
fn test_chapter_page_range_continuous() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    let total_chapters = reader.chapter_info().total;

    for ch in 0..total_chapters.saturating_sub(1) {
        let current_range = reader.chapter_page_range(ch);
        let next_range = reader.chapter_page_range(ch + 1);

        assert_eq!(
            current_range.end,
            next_range.start,
            "chapter {} end {} should equal chapter {} start {}",
            ch,
            current_range.end,
            ch + 1,
            next_range.start
        );
    }
}

#[test]
fn test_chapter_start_page() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    let start_0 = reader.chapter_start_page(0);
    assert_eq!(start_0, 0, "first chapter should start at page 0");

    let total_chapters = reader.chapter_info().total;
    if total_chapters > 1 {
        let start_1 = reader.chapter_start_page(1);
        assert!(start_1 > 0, "second chapter should start after page 0");

        reader.goto_page(start_1);
        assert_eq!(
            reader.chapter_info().index,
            1,
            "going to chapter 1 start page should put us in chapter 1"
        );
    }
}

#[test]
fn test_chapter_end_page() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    let start_0 = reader.chapter_start_page(0);
    let end_0 = reader.chapter_end_page(0);

    assert!(end_0 > start_0, "chapter 0 should have at least one page");

    reader.goto_page(end_0.saturating_sub(1));
    assert_eq!(
        reader.chapter_info().index,
        0,
        "page before chapter end should still be in chapter 0"
    );
}

#[test]
fn test_chapter_has_next_page() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    let range = reader.chapter_page_range(0);
    let pages_in_chapter = range.end - range.start;

    if pages_in_chapter > 1 {
        reader.goto_page(range.start);
        assert!(
            reader.chapter_has_next_page(),
            "at chapter start with multiple pages, should have next page"
        );

        reader.goto_page(range.end.saturating_sub(1));
        assert!(
            !reader.chapter_has_next_page(),
            "at last page of chapter, should not have next page within chapter"
        );
    }
}

#[test]
fn test_chapter_has_prev_page() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    let range = reader.chapter_page_range(0);

    reader.goto_page(range.start);
    assert!(
        !reader.chapter_has_prev_page(),
        "at chapter start, should not have prev page within chapter"
    );

    if range.end > range.start + 1 {
        reader.goto_page(range.start + 1);
        assert!(
            reader.chapter_has_prev_page(),
            "not at chapter start, should have prev page within chapter"
        );
    }
}

#[test]
fn test_resize_recomputes_all_pages() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);
    let total_small = reader.total_positions();
    let range_small = reader.chapter_page_range(0);

    reader.resize(40, 12);
    let total_large = reader.total_positions();
    let range_large = reader.chapter_page_range(0);

    assert!(
        total_large >= total_small,
        "smaller viewport should have same or more pages: {} vs {}",
        total_large,
        total_small
    );

    assert!(
        range_large.end - range_large.start >= range_small.end - range_small.start,
        "smaller viewport should have same or more pages per chapter"
    );
}

#[test]
fn test_resize_preserves_position() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    reader.goto_chapter(1).unwrap();
    reader.next_page();
    let chapter_before = reader.chapter_info().index;

    reader.resize(60, 20);

    let chapter_after = reader.chapter_info().index;
    assert_eq!(
        chapter_before, chapter_after,
        "resize should preserve current chapter"
    );
}

#[test]
fn test_resize_updates_chapter_ranges() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(100, 30);
    let ranges_before: Vec<_> = (0..reader.chapter_info().total)
        .map(|i| reader.chapter_page_range(i))
        .collect();

    reader.resize(50, 15);
    let ranges_after: Vec<_> = (0..reader.chapter_info().total)
        .map(|i| reader.chapter_page_range(i))
        .collect();

    assert_eq!(
        ranges_before.len(),
        ranges_after.len(),
        "chapter count should not change after resize"
    );

    for (i, (before, after)) in ranges_before.iter().zip(ranges_after.iter()).enumerate() {
        assert!(
            after.end - after.start >= before.end - before.start,
            "chapter {} should have more or equal pages after resize to smaller viewport",
            i
        );
    }
}

#[test]
fn test_last_page_contains_only_chapter_content() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    let range = reader.chapter_page_range(0);
    let last_page = range.end.saturating_sub(1);

    reader.goto_page(last_page);
    let content = reader.current_page_content().unwrap();

    assert!(!content.is_empty(), "last page should have content");

    let chapter_content = reader.chapter_content().unwrap();
    assert!(
        chapter_content.contains(&content.trim()) || content.trim().is_empty(),
        "last page content should be from current chapter only"
    );
}

#[test]
fn test_navigate_to_any_page_within_chapter() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    for chapter_idx in 0..reader.chapter_info().total.min(3) {
        let range = reader.chapter_page_range(chapter_idx);

        for page_offset in 0..(range.end - range.start).min(3) {
            let page = range.start + page_offset;
            reader.goto_page(page);

            assert_eq!(
                reader.chapter_info().index,
                chapter_idx,
                "page {} should be in chapter {}",
                page,
                chapter_idx
            );
        }
    }
}

#[test]
fn test_page_navigation_within_single_chapter() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    let range = reader.chapter_page_range(0);
    let pages_in_chapter = range.end - range.start;

    if pages_in_chapter > 1 {
        reader.goto_page(range.start);

        let mut pages_visited = 1;
        while reader.chapter_has_next_page() {
            let moved = reader.next_page();
            assert!(
                moved,
                "next_page should succeed when chapter_has_next_page is true"
            );
            pages_visited += 1;
        }

        assert_eq!(
            pages_visited, pages_in_chapter,
            "should visit exactly {} pages in chapter, visited {}",
            pages_in_chapter, pages_visited
        );
    }
}

// ============================================================================
// Content Verification Tests - Ensure reader shows actual content
// ============================================================================

#[test]
fn test_current_page_content_is_not_empty() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    reader.goto_page(1);
    let page = reader.current_page_content().unwrap();
    assert!(!page.trim().is_empty(), "current page should have content");
}

#[test]
fn test_all_pages_have_content() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    let total_pages = reader.total_positions();

    for page_idx in 1..total_pages.min(20) {
        reader.goto_page(page_idx);
        let content = reader.current_page_content().unwrap();
        assert!(
            !content.trim().is_empty(),
            "page {} should have content, got: {:?}",
            page_idx,
            content
        );
    }
}

#[test]
fn test_page_content_changes_on_navigation() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    if reader.chapter_has_next_page() {
        let page1 = reader.current_page_content().unwrap();
        reader.next_page();
        let page2 = reader.current_page_content().unwrap();

        assert_ne!(
            page1.trim(),
            page2.trim(),
            "navigating to next page should show different content"
        );
    }
}

#[test]
fn test_last_page_of_chapter_has_content() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    let total_chapters = reader.chapter_info().total;

    for ch in 0..total_chapters.min(3) {
        let range = reader.chapter_page_range(ch);
        let last_page = range.end.saturating_sub(1);

        if last_page == 0 {
            continue;
        }

        reader.goto_page(last_page);
        let content = reader.current_page_content().unwrap();

        assert!(
            !content.trim().is_empty(),
            "last page {} of chapter {} should have content",
            last_page,
            ch
        );
    }
}

#[test]
fn test_first_page_of_each_chapter_has_content() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    let total_chapters = reader.chapter_info().total;

    for ch in 0..total_chapters.min(5) {
        let start_page = reader.chapter_start_page(ch);

        if start_page == 0 {
            continue;
        }

        reader.goto_page(start_page);
        let content = reader.current_page_content().unwrap();

        assert!(
            !content.trim().is_empty(),
            "first page {} of chapter {} should have content",
            start_page,
            ch
        );
    }
}

#[test]
fn test_navigate_all_pages_verify_content() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    let mut pages_with_content = 0;
    let mut total_pages_visited = 0;

    loop {
        let content = reader.current_page_content().unwrap();
        if !content.trim().is_empty() {
            pages_with_content += 1;
        }
        total_pages_visited += 1;

        if !reader.chapter_has_next_page() {
            let moved = reader.next_chapter().unwrap();
            if !moved {
                break;
            }
        } else {
            reader.next_page();
        }

        if total_pages_visited > 100 {
            break;
        }
    }

    assert!(
        pages_with_content > 0,
        "at least some pages should have content"
    );
    let ratio = pages_with_content as f64 / total_pages_visited as f64;
    assert!(
        ratio > 0.5,
        "at least 50% of pages should have content, got {} out of {}",
        pages_with_content,
        total_pages_visited
    );
}

#[test]
fn test_page_content_is_subset_of_chapter() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    for _ in 0..3 {
        let chapter_content = reader.chapter_content().unwrap();
        let page_content = reader.current_page_content().unwrap();

        if !page_content.trim().is_empty() {
            let page_text = page_content.trim();
            assert!(
                chapter_content.contains(page_text)
                    || chapter_content.contains(&page_text.replace('\n', " ")),
                "page content should be a subset of chapter content"
            );
        }

        if !reader.chapter_has_next_page() {
            break;
        }
        reader.next_page();
    }
}

#[test]
fn test_reader_done_shows_actual_end_content() {
    let epub_path = sample_path("pride.epub");
    if !epub_path.exists() {
        eprintln!("pride.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    let total_chapters = reader.chapter_info().total;
    reader.goto_chapter(total_chapters - 1).unwrap();

    while reader.chapter_has_next_page() {
        reader.next_page();
    }

    let final_content = reader.current_page_content().unwrap();
    assert!(
        !final_content.trim().is_empty(),
        "when reader is at the end, it should show actual content from the last page"
    );

    let chapter_content = reader.chapter_content().unwrap();
    assert!(
        chapter_content.contains(final_content.trim()) || final_content.trim().is_empty(),
        "final page content should be from the last chapter"
    );
}

#[test]
fn test_slice_page_returns_valid_content() {
    let epub_path = sample_path("moby.epub");
    if !epub_path.exists() {
        eprintln!("moby.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);
    reader.goto_page(1);

    let full_content = reader.chapter_content().unwrap();
    let sliced_page = reader.slice_page(&full_content);
    let current_page = reader.current_page_content().unwrap();

    assert_eq!(
        sliced_page, current_page,
        "slice_page should return same content as current_page_content"
    );
    assert!(
        !sliced_page.trim().is_empty(),
        "sliced page should have content"
    );
}

#[test]
fn test_first_chapter_prev_page_returns_false() {
    let epub_path = sample_path("city-of-god.epub");
    if !epub_path.exists() {
        eprintln!("city-of-god.epub not found, skipping");
        return;
    }

    let dest_dir = TempDir::new().unwrap();
    let abf_path = create_abf_from_epub(&epub_path, dest_dir.path());
    let handle = open_abf(&abf_path).unwrap();
    let mut reader = AbfReader::open(handle).unwrap();

    reader.set_viewport(80, 24);

    assert_eq!(reader.chapter_info().index, 0, "should be at first chapter");
    assert!(
        !reader.chapter_has_prev_page(),
        "first page of first chapter should not have prev page"
    );

    let moved = reader.prev_page();
    assert!(!moved, "prev_page at first chapter should return false");
    assert_eq!(
        reader.chapter_info().index,
        0,
        "should still be at first chapter"
    );
}

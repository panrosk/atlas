#![cfg(feature = "pdf-reader")]

use books::readers::pdf::{PdfReader, PdfReaderOptions};
use books::readers::reader::{Block, Locator, Reader};
use std::path::PathBuf;

fn zkagents_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("sample")
        .join("zkagents.pdf")
}

#[tokio::test]
async fn test_zkagents_text_extraction() {
    let path = zkagents_path();
    assert!(path.exists(), "zkagents.pdf not found at {:?}", path);

    let reader = PdfReader::new(path).expect("Failed to create PdfReader");

    // Get the page view to know total pages
    let view = reader
        .get_view("pages")
        .await
        .expect("Failed to get pages view");
    println!("Total pages: {}", view.items.len());

    // Read first 3 pages with text extraction only
    let max_pages = 3.min(view.items.len());
    for page_num in 1..=max_pages {
        let viewport = reader
            .open(&Locator::new("page", &page_num.to_string()))
            .await
            .unwrap_or_else(|_| panic!("Failed to open page {}", page_num));

        let text_layer = viewport.blocks.iter().find_map(|block| {
            if let Block::Page { text_layer, .. } = block {
                text_layer.clone()
            } else {
                None
            }
        });

        match text_layer {
            Some(text) => {
                println!("\n=== Page {} ({} chars) ===", page_num, text.trim().len());
                let preview: String = text.trim().chars().take(500).collect();
                println!("{}", preview);
            }
            None => println!("\n=== Page {}: NO TEXT LAYER ===", page_num),
        }
    }
}

#[tokio::test]
#[cfg(feature = "ocr-tesseract")]
async fn test_zkagents_ocr() {
    let path = zkagents_path();
    assert!(path.exists(), "zkagents.pdf not found at {:?}", path);

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let options = PdfReaderOptions {
        ocr_enabled: true,
        ocr_languages: "eng".to_string(),
        ocr_min_text_len: 1_000_000, // Force OCR on every page
        ocr_cache_dir: temp_dir.path().to_path_buf(),
        ocr_dpi: 200,
    };

    let reader =
        PdfReader::new_with_options(path, options).expect("Failed to create PdfReader with OCR");

    // OCR first 2 pages (OCR is slow)
    for page_num in 1..=2 {
        let start = std::time::Instant::now();
        let viewport = reader
            .open(&Locator::new("page", &page_num.to_string()))
            .await
            .unwrap_or_else(|_| panic!("Failed to open page {} with OCR", page_num));
        let elapsed = start.elapsed();

        let text_layer = viewport.blocks.iter().find_map(|block| {
            if let Block::Page { text_layer, .. } = block {
                text_layer.clone()
            } else {
                None
            }
        });

        match text_layer {
            Some(text) => {
                println!(
                    "\n=== OCR Page {} ({} chars, {:.2}s) ===",
                    page_num,
                    text.trim().len(),
                    elapsed.as_secs_f64()
                );
                let preview: String = text.trim().chars().take(500).collect();
                println!("{}", preview);
            }
            None => println!("\n=== OCR Page {}: NO TEXT ===", page_num),
        }
    }

    // Test that cache works (second read should be near-instant)
    let start = std::time::Instant::now();
    let _ = reader
        .open(&Locator::new("page", "1"))
        .await
        .expect("Failed to re-open page 1 from cache");
    let cached_elapsed = start.elapsed();
    println!(
        "\n=== Cache test: page 1 re-read took {:.4}s ===",
        cached_elapsed.as_secs_f64()
    );
}

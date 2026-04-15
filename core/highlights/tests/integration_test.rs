use datasources::domain::DataSource;
use highlights::domain::highlight::Highlight;

#[test]
fn test_end_to_end_book_highlight() {
    let book = DataSource::new_book(
        "Clean Code".to_string(),
        "Robert C. Martin".to_string(),
        Some("cover.jpg".to_string()),
    );

    let highlight = Highlight::new("Clean code is simple and direct.".to_string(), book, None);

    let output = format!("{}", highlight);

    // Verify the complete output structure
    assert!(output.starts_with("┏"));
    assert!(output.ends_with("┘\n"));
    assert!(output.contains("💡 INSIGHT"));
    assert!(output.contains("Clean code is simple and direct."));
    assert!(output.contains("📖 Source: Clean Code by Robert C. Martin"));
}

#[test]
fn test_book_highlight_without_cover() {
    let book = DataSource::new_book(
        "The Pragmatic Programmer".to_string(),
        "Andy Hunt".to_string(),
        None,
    );

    let highlight = Highlight::new("Don't live with broken windows.".to_string(), book, None);

    let output = format!("{}", highlight);

    assert!(output.contains("💡 INSIGHT"));
    assert!(output.contains("Don't live with broken windows."));
    assert!(output.contains("📖 Source: The Pragmatic Programmer by Andy Hunt"));
}

#[test]
fn test_website_highlight_with_title() {
    let website = DataSource::new_website(
        "https://rust-lang.org".to_string(),
        Some("Rust Programming Language".to_string()),
    );

    let highlight = Highlight::new(
        "A language empowering everyone to build reliable and efficient software.".to_string(),
        website,
        None,
    );

    let output = format!("{}", highlight);

    assert!(output.contains("💡 INSIGHT"));
    assert!(output.contains("A language empowering everyone"));
    assert!(output.contains("🌐 Source: Rust Programming Language (https://rust-lang.org)"));
}

#[test]
fn test_website_highlight_without_title() {
    let website = DataSource::new_website("https://example.com".to_string(), None);

    let highlight = Highlight::new("This is an example website.".to_string(), website, None);

    let output = format!("{}", highlight);

    assert!(output.contains("🌐 Source: https://example.com"));
    assert!(!output.contains("🌐 Source: (https://example.com)"));
}

#[test]
fn test_podcast_highlight() {
    let podcast = DataSource::new_podcast(
        "Testing in Rust".to_string(),
        "Rustacean Station".to_string(),
    );

    let highlight = Highlight::new(
        "Testing is a critical part of software development.".to_string(),
        podcast,
        None,
    );

    let output = format!("{}", highlight);

    assert!(output.contains("💡 INSIGHT"));
    assert!(output.contains("Testing is a critical part"));
    assert!(output.contains("🎧 Source: \"Testing in Rust\" - Rustacean Station"));
}

#[test]
fn test_social_media_highlight_with_username() {
    let social = DataSource::new_social_media("Twitter".to_string(), Some("rustlang".to_string()));

    let highlight = Highlight::new("Rust 1.91 has been released!".to_string(), social, None);

    let output = format!("{}", highlight);

    assert!(output.contains("💡 INSIGHT"));
    assert!(output.contains("Rust 1.91 has been released!"));
    assert!(output.contains("📱 Source: @rustlang on Twitter"));
}

#[test]
fn test_social_media_highlight_without_username() {
    let social = DataSource::new_social_media("LinkedIn".to_string(), None);

    let highlight = Highlight::new("Professional networking insight.".to_string(), social, None);

    let output = format!("{}", highlight);

    assert!(output.contains("📱 Source: LinkedIn"));
    assert!(!output.contains("@"));
}

#[test]
fn test_rss_feed_highlight_with_episode_title() {
    let rss = DataSource::new_rss_feed(
        "https://feeds.example.com/podcast".to_string(),
        Some("Episode 42: The Answer".to_string()),
    );

    let highlight = Highlight::new(
        "The answer to life, universe, and everything.".to_string(),
        rss,
        None,
    );

    let output = format!("{}", highlight);

    assert!(output.contains("💡 INSIGHT"));
    assert!(
        output.contains("📡 Source: Episode 42: The Answer (https://feeds.example.com/podcast)")
    );
}

#[test]
fn test_rss_feed_highlight_without_episode_title() {
    let rss = DataSource::new_rss_feed("https://feeds.example.com/news".to_string(), None);

    let highlight = Highlight::new("Latest news update.".to_string(), rss, None);

    let output = format!("{}", highlight);

    assert!(output.contains("📡 Source: RSS feed https://feeds.example.com/news"));
}

#[test]
fn test_other_datasource_highlight() {
    let other = DataSource::new_other();

    let highlight = Highlight::new(
        "A highlight from an unknown source.".to_string(),
        other,
        None,
    );

    let output = format!("{}", highlight);

    assert!(output.contains("💡 INSIGHT"));
    assert!(output.contains("A highlight from an unknown source."));
    assert!(output.contains("📝 Source: Other"));
}

#[test]
fn test_multiple_datasource_types() {
    let sources = vec![
        DataSource::new_book("Book".to_string(), "Author".to_string(), None),
        DataSource::new_website("https://example.com".to_string(), None),
        DataSource::new_podcast("Episode".to_string(), "Show".to_string()),
        DataSource::new_social_media("Platform".to_string(), Some("user".to_string())),
        DataSource::new_rss_feed("https://feed.com".to_string(), None),
        DataSource::new_other(),
    ];

    for source in sources {
        let highlight = Highlight::new("Test content".to_string(), source, None);
        let output = format!("{}", highlight);

        // Each should produce valid output
        assert!(output.contains("💡 INSIGHT"));
        assert!(output.contains("Test content"));
        assert!(output.starts_with("┏"));
        assert!(output.ends_with("┘\n"));
    }
}

#[test]
fn test_long_content_wrapping() {
    let long_content = "This is a very long highlight that should wrap across multiple lines because it exceeds the maximum width defined for the card display format and we want to make sure it renders properly.";

    let datasource = DataSource::new_book(
        "Long Book Title".to_string(),
        "Verbose Author".to_string(),
        None,
    );

    let highlight = Highlight::new(long_content.to_string(), datasource, None);
    let output = format!("{}", highlight);

    // Check that the content appears in the output
    assert!(output.contains("This is a very long highlight"));
    assert!(output.contains("properly"));

    // The output should have multiple lines
    let line_count = output.lines().count();
    assert!(line_count > 7); // Should have header (3 lines), wrapped content (multiple lines), separator, source, and footer

    // All lines should have proper box drawing
    for line in output.lines() {
        // Each line should start with a box character
        assert!(
            line.starts_with('┏')
                || line.starts_with('┃')
                || line.starts_with('┡')
                || line.starts_with('│')
                || line.starts_with('├')
                || line.starts_with('└')
        );
    }
}

#[test]
fn test_short_content() {
    let datasource = DataSource::new_website("https://example.com".to_string(), None);
    let highlight = Highlight::new("Short.".to_string(), datasource, None);
    let output = format!("{}", highlight);

    assert!(output.contains("Short."));
    assert!(output.contains("💡 INSIGHT"));
    assert!(output.starts_with("┏"));
}

#[test]
fn test_empty_content() {
    let datasource = DataSource::new_other();
    let highlight = Highlight::new("".to_string(), datasource, None);
    let output = format!("{}", highlight);

    // Should still produce valid output structure even with empty content
    assert!(output.contains("💡 INSIGHT"));
    assert!(output.contains("📝 Source: Other"));
    assert!(output.starts_with("┏"));
    assert!(output.ends_with("┘\n"));
}

#[test]
fn test_special_characters_in_content() {
    let datasource = DataSource::new_book("Special Chars".to_string(), "Author".to_string(), None);

    let highlight = Highlight::new(
        "Test with emoji 🚀 and symbols @#$%".to_string(),
        datasource,
        None,
    );

    let output = format!("{}", highlight);

    assert!(output.contains("🚀"));
    assert!(output.contains("@#$%"));
}

#[test]
fn test_multiple_highlights_independence() {
    let datasource1 = DataSource::new_book("Book 1".to_string(), "Author 1".to_string(), None);
    let datasource2 = DataSource::new_book("Book 2".to_string(), "Author 2".to_string(), None);

    let highlight1 = Highlight::new("Content 1".to_string(), datasource1, None);
    let highlight2 = Highlight::new("Content 2".to_string(), datasource2, None);

    let output1 = format!("{}", highlight1);
    let output2 = format!("{}", highlight2);

    // Each highlight should have its own content
    assert!(output1.contains("Content 1"));
    assert!(output1.contains("Book 1"));
    assert!(!output1.contains("Content 2"));
    assert!(!output1.contains("Book 2"));

    assert!(output2.contains("Content 2"));
    assert!(output2.contains("Book 2"));
    assert!(!output2.contains("Content 1"));
    assert!(!output2.contains("Book 1"));
}

#[test]
fn test_datasource_ids_are_unique() {
    let book1 = DataSource::new_book("Title".to_string(), "Author".to_string(), None);
    let book2 = DataSource::new_book("Title".to_string(), "Author".to_string(), None);

    // Even with identical content, IDs should be different
    assert_ne!(book1.get_data_source_id(), book2.get_data_source_id());
}

#[test]
fn test_datasource_type_matches() {
    let book = DataSource::new_book("Title".to_string(), "Author".to_string(), None);
    assert_eq!(
        book.get_data_source_type(),
        datasources::domain::DataSourceType::Book
    );

    let website = DataSource::new_website("url".to_string(), None);
    assert_eq!(
        website.get_data_source_type(),
        datasources::domain::DataSourceType::Website
    );

    let podcast = DataSource::new_podcast("Episode".to_string(), "Show".to_string());
    assert_eq!(
        podcast.get_data_source_type(),
        datasources::domain::DataSourceType::Podcast
    );
}

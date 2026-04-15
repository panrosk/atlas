# web-extraction

Web content extraction for Atlas — extracting clean article content and metadata from arbitrary web pages.

## ADDED Requirements

### Requirement: WebExtractor trait

The `web-extraction` crate SHALL provide a `WebExtractor` trait with the following interface:

```rust
pub trait WebExtractor: Send + Sync {
    fn matches_url(&self, url: &Url) -> bool;
    fn can_extract(&self, url: &Url, html: &str) -> bool;
    fn extract(&self, url: &Url, html: &str) -> Result<ExtractedPage>;
    fn needs_api(&self) -> bool { false }
    async fn extract_with_api(&self, url: &Url, html: &str) -> Result<ExtractedPage> {
        self.extract(url, html)
    }
}
```

#### Scenario: URL pattern match returns true
- **WHEN** `matches_url()` is called with a URL matching the extractor's domain pattern
- **THEN** it SHALL return `true`

#### Scenario: URL pattern match returns false
- **WHEN** `matches_url()` is called with a URL NOT matching the extractor's domain pattern
- **THEN** it SHALL return `false`

#### Scenario: DOM confirmation succeeds
- **WHEN** `can_extract()` is called after `matches_url()` returned `true`
- **THEN** it SHALL parse the HTML and confirm the DOM contains extractable content

#### Scenario: DOM confirmation fails
- **WHEN** `can_extract()` is called and the DOM does not contain expected content structure
- **THEN** it SHALL return `false` (allowing next extractor to try)

### Requirement: ExtractorRegistry dispatch

The `ExtractorRegistry` SHALL dispatch to the first extractor where both `matches_url()` and `can_extract()` return `true`.

#### Scenario: Site-specific extractor takes priority
- **WHEN** a URL matches multiple extractors (site-specific + generic)
- **THEN** the registry SHALL return the first registered extractor whose `can_extract()` returns `true`

#### Scenario: Falls back to generic extractor
- **WHEN** no site-specific extractor matches or `can_extract()` returns false for all site-specific extractors
- **THEN** the registry SHALL return the GenericExtractor

#### Scenario: No extractor available
- **WHEN** no extractor's `matches_url()` or `can_extract()` succeeds
- **THEN** the registry SHALL return `None`

### Requirement: GenericExtractor content scoring

The `GenericExtractor` SHALL implement a multi-stage scoring pipeline to extract article content:

1. Entry point detection: test priority selectors in order (article, main, .post-content, .article-content, etc.)
2. Content block scoring: score elements by text density, paragraph count, link density, class bonuses
3. Non-content removal: remove elements matching known nav/sidebar/ad/footer selectors
4. Content pattern cleanup: remove hero headers, bylines, trailing thin sections, boilerplate sentences

#### Scenario: Well-structured article page
- **WHEN** extracting from a page with `<article>` tag containing 500+ words of prose
- **THEN** the extracted content SHALL contain at least 80% of the original article text

#### Scenario: Page with sidebar and ads
- **WHEN** extracting from a page with `<article>` alongside sidebar and ad elements
- **THEN** the extracted content SHALL NOT include sidebar or ad elements

#### Scenario: Content below word count threshold
- **WHEN** extracted content has fewer than 200 words
- **THEN** the extractor SHALL retry with relaxed selector constraints

#### Scenario: No article content found
- **WHEN** no extractable content is found after all retry attempts
- **THEN** extraction SHALL return an error with `ExtractionFailed` variant

### Requirement: MetadataExtractor

The `MetadataExtractor` SHALL extract page metadata from HTML using a priority cascade:

1. Schema.org JSON-LD (`<script type="application/ld+json">`)
2. OpenGraph meta tags (`og:title`, `og:image`, etc.)
3. Twitter card meta tags
4. Standard meta tags (`<meta name="author">`, `<meta name="description">`)
5. DOM elements (`<title>`, `<time datetime>`)

#### Scenario: Page with og:title
- **WHEN** extracting metadata from a page with `<meta property="og:title" content="Article Title">`
- **THEN** the returned `title` SHALL be "Article Title"

#### Scenario: Page with schema.org author
- **WHEN** extracting metadata from a page with schema.org JSON-LD containing `author.name`
- **THEN** the returned `author` SHALL be the schema.org author name

#### Scenario: Page with no metadata
- **WHEN** extracting metadata from a page with no meta tags or schema.org data
- **THEN** the returned metadata SHALL contain only the `<title>` element text and domain

### Requirement: ExtractedPage struct

The `extract()` method SHALL return an `ExtractedPage` containing:

```rust
pub struct ExtractedPage {
    pub title: Option<String>,
    pub author: Option<String>,
    pub description: Option<String>,
    pub content_html: String,
    pub published: Option<String>,
    pub domain: String,
    pub favicon: Option<String>,
    pub image: Option<String>,
    pub word_count: usize,
}
```

#### Scenario: Valid extraction returns all fields
- **WHEN** extraction succeeds on a well-structured page
- **THEN** the returned `ExtractedPage` SHALL contain title, content_html, and domain

#### Scenario: Minimal page
- **WHEN** extraction succeeds on a page with minimal metadata
- **THEN** the returned `ExtractedPage` SHALL contain content_html and domain; all Option fields MAY be None

### Requirement: SubstackExtractor site-specific override

The `SubstackExtractor` SHALL handle substack.com domains by stripping paywall modal selectors and extracting the underlying article body.

#### Scenario: Substack article with paywall modal
- **WHEN** extracting from a substack.com article with a newsletter signup modal overlay
- **THEN** the extracted content SHALL NOT include the modal HTML

#### Scenario: Substack article in reader mode
- **WHEN** extracting from a substack.com article served in reader mode (no paywall)
- **THEN** extraction SHALL behave like GenericExtractor

### Requirement: TwitterExtractor for tweet threads

The `TwitterExtractor` SHALL extract tweet threads from twitter.com or x.com article/tweet URLs by walking the tweet DOM tree.

#### Scenario: Tweet thread page
- **WHEN** extracting from a tweet thread URL (e.g., `x.com/user/status/thread`)
- **THEN** the extracted content SHALL contain all tweets in the thread

#### Scenario: Single tweet URL
- **WHEN** extracting from a single tweet URL
- **THEN** the extracted content SHALL contain that single tweet

### Requirement: Bookmarks integration

The `core/bookmarks/` crate SHALL use `ExtractorRegistry` to fetch and archive bookmark URLs.

#### Scenario: Adding a new bookmark
- **WHEN** `BookmarkService::add_bookmark()` is called with a URL
- **THEN** the service SHALL use `ExtractorRegistry::find_extractor()` to find the appropriate extractor and extract content

#### Scenario: Fetch status on extraction failure
- **WHEN** extraction fails (no content extracted, word count < 100, network error)
- **THEN** the bookmark's `fetch_status` SHALL be set to `Failed` or `Paywalled` as appropriate

### Requirement: Async extraction support

Extractors that need API calls (e.g., future YouTubeExtractor) SHALL support async extraction via `extract_with_api()`.

#### Scenario: Async extractor preferred
- **WHEN** `needs_api()` returns `true` and `prefers_async()` returns `true`
- **THEN** callers SHOULD use `extract_with_api()` instead of `extract()`

#### Scenario: Sync fallback for async extractors
- **WHEN** `extract_with_api()` is not called but `extract()` is called on an async extractor
- **THEN** the extractor SHALL return its sync extraction result

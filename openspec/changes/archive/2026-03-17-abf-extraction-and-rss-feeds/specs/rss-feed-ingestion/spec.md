## ADDED Requirements

### Requirement: Fetch and parse RSS 2.0 feeds
`core/feeds` SHALL fetch a URL, detect RSS 2.0 by the presence of a `<rss` root element, and parse it into the internal `ParsedFeed` model with all available items.

#### Scenario: Valid RSS 2.0 feed is parsed
- **WHEN** `feeds::fetch_feed(url)` is called with a URL serving RSS 2.0 XML
- **THEN** it returns a `ParsedFeed` with `feed_format = "rss2"`, a non-empty `title`, and at least the items present in the feed

#### Scenario: Item with content:encoded is captured
- **WHEN** an RSS item contains a `<content:encoded>` element
- **THEN** `ParsedItem.content_html` is set to that element's text content

---

### Requirement: Fetch and parse Atom 1.0 feeds
`core/feeds` SHALL detect Atom 1.0 by the presence of a `<feed` root element and parse it into the same `ParsedFeed` model.

#### Scenario: Valid Atom feed is parsed
- **WHEN** `feeds::fetch_feed(url)` is called with a URL serving Atom 1.0 XML
- **THEN** it returns a `ParsedFeed` with `feed_format = "atom"` and items populated from `<entry>` elements

#### Scenario: Atom item with content element is captured
- **WHEN** an Atom entry contains a `<content type="html">` element
- **THEN** `ParsedItem.content_html` is set to that element's text content

---

### Requirement: Full article content resolution
For each `ParsedItem`, `core/feeds` SHALL resolve the best available markdown content using a priority cascade.

#### Scenario: Embedded HTML content is used when present
- **WHEN** `ParsedItem.content_html` is `Some`
- **THEN** the item's ABF chapter is produced by converting `content_html` via `HtmlToMarkdown` without making an HTTP request to the item URL

#### Scenario: Article page is fetched when no embedded content
- **WHEN** `ParsedItem.content_html` is `None` and `ParsedItem.url` is `Some`
- **THEN** `core/feeds` fetches the article page and extracts the body from the first `<article>` or `<main>` element via `scraper`, then converts to markdown

#### Scenario: Summary used as fallback
- **WHEN** both `content_html` and article fetch produce no usable content, but `summary` is `Some`
- **THEN** the item's chapter contains the summary text as a markdown paragraph

#### Scenario: Fetch failure does not abort the whole feed
- **WHEN** fetching an individual article page returns an HTTP error or times out
- **THEN** that item falls back to summary (or placeholder), and processing continues with remaining items

---

### Requirement: Feed is written as ABF to feeds storage path
`core/feeds` SHALL expose `create_abf_from_feed_url(url: &str, dest_dir: &Path) -> Result<PathBuf>` that writes a valid `.abf` file into `dest_dir`. The filename SHALL be derived from the feed title slugified plus the fetch date (`<slug>-YYYY-MM-DD.abf`).

#### Scenario: ABF file is created at the correct path
- **WHEN** `create_abf_from_feed_url(url, dest_dir)` completes successfully
- **THEN** a file named `<slug>-YYYY-MM-DD.abf` exists in `dest_dir` and is a valid ZIP

#### Scenario: ABF contains one chapter per feed item
- **WHEN** the produced ABF is opened with `abf::container::open_abf`
- **THEN** the manifest's `toc` has one entry per feed item and `content/item-NNN.md` files exist for each

#### Scenario: Raw feed XML is stored in ABF
- **WHEN** the ABF is opened as a ZIP archive
- **THEN** the entry `source/feed.xml` exists and contains the original fetched XML

---

### Requirement: feeds_path config field with default
`shared::config::Storage` SHALL include a `feeds_path: PathBuf` field. When not specified in the config file, it SHALL default to `~/.atlas/feeds/`.

#### Scenario: Default feeds path resolves to home directory
- **WHEN** a `Storage` config is deserialized without a `feeds_path` key
- **THEN** `storage.feeds_path` equals `<home>/.atlas/feeds/`

#### Scenario: Custom feeds path is respected
- **WHEN** a `Storage` config specifies `feeds_path = "/custom/feeds"`
- **THEN** `storage.feeds_path` equals `/custom/feeds`

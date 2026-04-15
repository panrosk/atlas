# Web Extraction & Bookmark Clipping

Investigation into how to extract clean content from arbitrary URLs for a bookmark/clipping feature. Research done before any proposal — this is the "what are our options, what does the prior art look like" phase.

## The Problem

We want to save URLs (bookmarks) and read their content inside Atlas. That means:

1. Fetch the URL
2. Extract the meaningful content (strip nav, ads, sidebars, etc.)
3. Extract metadata (title, author, published date, favicon, image)
4. Handle site-specific cases (YouTube transcripts, Reddit threads, Twitter/X, etc.)
5. Store it in a way that's readable in the Atlas TUI

Right now `core/feeds/src/extractor.rs` does a naive version of step 2 — just tries `<article>` then `<main>`. That's not enough.

---

## Prior Art: Defuddle

**Repo**: https://github.com/kepano/defuddle
**Language**: TypeScript (browser + Node.js)
**Origin**: Built for the Obsidian Web Clipper browser extension
**License**: check before using

Defuddle is the most relevant prior art. It's a Readability replacement with better metadata extraction, site-specific extractors, and HTML standardization.

### What it extracts

```
DefuddleResponse {
  title        string    — cleaned, site name stripped
  author       string    — from meta, schema.org, byline
  description  string    — OG description, meta description
  domain       string    — hostname without www
  favicon      string    — URL
  image        string    — OG image, schema.org image
  language     string    — BCP 47
  published    string    — publication date
  site         string    — site name
  wordCount    number
  schemaOrgData object   — raw schema.org JSON-LD
  content      string    — clean HTML or Markdown
}
```

### The Extractor Pattern (the key abstraction)

This is the part worth porting to Rust. Defuddle has a registry of site-specific extractors:

```
URL
 │
 ▼
ExtractorRegistry.findExtractor(document, url)
 │
 │  1. match URL against domain patterns / regexes
 │  2. instantiate extractor candidates in priority order
 │  3. call canExtract() — DOM-level confirmation
 │  4. return first match, or null (falls back to generic)
 │
 ▼
BaseExtractor (abstract)
  canExtract()       → bool    sync DOM check
  extract()          → Result  sync extraction from existing HTML
  canExtractAsync()  → bool    needs a network call?
  prefersAsync()     → bool    async is strictly better even if sync works
  extractAsync()     → Result  fetch from APIs, then extract
```

The double-check matters: pattern match is coarse (domain), `canExtract()` is fine (inspects DOM to confirm it actually has the right structure).

### Site-specific extractors in defuddle

| Extractor | What it does |
|-----------|--------------|
| `YoutubeExtractor` | Extracts transcript via unofficial InnerTube API (`/youtubei/v1/player`). Async preferred. Groups captions into paragraphs. |
| `TwitterExtractor` | Parses tweet thread from DOM. Falls back to oEmbed API. |
| `XArticleExtractor` | Handles X.com long-form articles (different DOM than tweets). Registered before TwitterExtractor to take priority. |
| `RedditExtractor` | Post + top-level comments. Handles old/new/subdomain reddit URLs. |
| `HackerNewsExtractor` | Post + comment tree from HN DOM. |
| `GitHubExtractor` | READMEs, issues, PRs, code files. |
| `ChatGPTExtractor` | Shared conversation pages. |
| `ClaudeExtractor` | Shared claude.ai conversation pages. |
| `GeminiExtractor` | Shared Gemini conversation pages. |
| `BbcodeDataExtractor` | Catch-all for BBCode forums. Registered with `/.*/` pattern. |

The registry walks in registration order. Multiple extractors can match the same URL — the first whose `canExtract()` returns true wins.

### Generic content extraction (non-site-specific)

When no site-specific extractor matches, defuddle runs a scoring pipeline:

```
HTML
 ├─ removeExactSelectors   — known ad/nav CSS selectors
 ├─ removePartialSelectors — partial class name matches (ad-, sidebar-, etc.)
 ├─ removeHiddenElements   — display:none, visibility:hidden
 ├─ removeLowScoring       — scores blocks by text density, link ratio
 ├─ removeSmallImages      — tracking pixels, icons
 ├─ removeContentPatterns  — boilerplate: read time, article cards
 └─ standardize            — normalize footnotes, code blocks, math, callouts
```

This is closer to what Readability does. The scraper crate can handle this in Rust.

### Metadata extraction

Defuddle's `MetadataExtractor` pulls from (in priority order):
- `schema.org` JSON-LD (`<script type="application/ld+json">`)
- OpenGraph meta tags (`og:title`, `og:image`, etc.)
- Twitter card meta tags
- Standard meta tags (`<meta name="author">`, `<meta name="description">`)
- DOM elements (`<title>`, `<time>`, byline patterns)

This is purely HTML parsing — fully implementable with the `scraper` crate.

---

## Integration Options

We are a Rust codebase. Defuddle is TypeScript. Options:

### Option A: Subprocess (call defuddle CLI)
```
Rust → spawn `npx defuddle parse <url> --json` → parse stdout JSON
```
- Requires Node.js on user machine
- Cold start latency per call
- Gets all of defuddle's extractors for free
- **Not viable for a CLI tool with no Node.js dependency**

### Option B: Port the pattern, not the code
Implement the extractor registry pattern in Rust. Start with:
- Generic extraction using `scraper` (we already have it)
- Metadata from OG/schema.org/meta tags
- A few high-value site extractors (YouTube transcript, Reddit)
- Grow the registry over time

This is the right path. We don't need all of defuddle's extractors on day one.

### Option C: Embed a JS runtime
Run defuddle inside `quickjs-rs` or `deno_core` embedded in Rust.
- Full defuddle fidelity
- Significant binary size and complexity cost
- Maintenance burden
- **Overkill for now**

---

## Mapping to Our Architecture

```
defuddle concept              →   Atlas location
─────────────────────────────────────────────────────────
ExtractorRegistry             →   core/feeds/src/extractor.rs (expand)
                                  OR new module in core/datasources

BaseExtractor trait           →   trait WebExtractor

ExtractedContent              →   struct ExtractedPage

MetadataExtractor             →   new metadata.rs in core/feeds
                                  (OG tags, schema.org, meta parsing)

fetch_article_html()          →   already in core/feeds/src/fetcher.rs

DataSourceType::Website       →   already in core/datasources/src/domain
DataSourceType::SocialMedia   →   already in core/datasources/src/domain
```

The `core/datasources` crate already has the taxonomy (`Website`, `SocialMedia`, `Podcast`, etc.). The extractor layer is what backs that taxonomy with actual content extraction logic.

### Trait shape (Rust)

```rust
pub trait WebExtractor: Send + Sync {
    /// Coarse URL match. Registry calls this first.
    fn matches_url(&self, url: &Url) -> bool;

    /// Fine DOM check. Called only if matches_url() is true.
    /// Multiple extractors can match a URL; first with can_extract()=true wins.
    fn can_extract(&self, url: &Url, html: &str) -> bool;

    /// Sync extraction from already-fetched HTML.
    fn extract(&self, url: &Url, html: &str) -> Result<ExtractedPage>;

    /// Whether this extractor benefits from an additional API call.
    fn needs_api(&self) -> bool { false }

    /// Async extraction (e.g. YouTube InnerTube, oEmbed).
    /// Default: same as sync extract.
    async fn extract_with_api(&self, url: &Url, html: &str) -> Result<ExtractedPage> {
        self.extract(url, html)
    }
}

pub struct ExtractedPage {
    pub title: Option<String>,
    pub author: Option<String>,
    pub description: Option<String>,
    pub content_html: String,           // clean HTML
    pub published: Option<String>,
    pub domain: String,
    pub favicon: Option<String>,
    pub image: Option<String>,
    pub word_count: usize,
    pub source_type: DataSourceType,    // from core/datasources
}
```

---

## What to Build in a Proposal

When we turn this into an openspec change, the scope should be:

1. **`WebExtractor` trait** in `core/feeds` (or a new `core/web-extraction` crate)
2. **`ExtractorRegistry`** — URL pattern matching + ordered extractor dispatch
3. **`GenericExtractor`** — scraper-based, handles most article sites
4. **`MetadataExtractor`** — OG tags, schema.org, meta tags
5. **`YoutubeExtractor`** — transcript via InnerTube API (high value, async)
6. **`RedditExtractor`** — post + comments (high value, DOM-based)
7. **Bookmark storage** — where does an `ExtractedPage` live? Probably alongside feeds in SQLite
8. **CLI command** — `atlas bookmark add <url>`, `atlas bookmark read <slug>`

The feeds infrastructure (fetcher, SQLite, TUI reader) already exists — bookmarks can reuse most of it.

---

## Open Questions

- Does a bookmarked page get stored as ABF, raw HTML, or Markdown? The feeds articles currently store as HTML blobs.
- Is the reading experience the same TUI as feeds, or different?
- Do bookmarks and feed articles share a unified "saved articles" view?
- Which site-specific extractors are actually high priority? (YouTube and Reddit seem obvious)
- For YouTube specifically: the InnerTube API is unofficial — acceptable dependency?

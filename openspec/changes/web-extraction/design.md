## Context

Atlas bookmarks (read-it-later) and feeds (RSS) both need to extract clean article content from web pages. The current implementation in `core/bookmarks/src/services/mod.rs` uses naive `<article>` then `<main>` detection — it works only on sites that strictly use those HTML5 elements.

The investigation (`investigation/web-extraction.md`) researched Defuddle, a TypeScript Readability replacement with site-specific extractors and a registry pattern. The investigation confirmed:
- The pattern is worth porting to Rust
- No suitable Rust crates exist (trek-rs is too young, article-extractor is GPL-3.0)
- Building on `scraper` (already used in Atlas) + custom scoring is the right path

The investigation also identified that both `core/bookmarks/` and `core/feeds/` have duplicated fetch/extract/convert logic. This change introduces a shared `core/web-extraction/` crate that both consumers depend on.

## Goals / Non-Goals

**Goals:**
- Extract readable content from arbitrary web pages (better than `<article>` tag detection)
- Support site-specific extraction overrides (Substack, Twitter/X)
- Provide a `WebExtractor` trait so new site extractors can be added without modifying core logic
- Unified extraction crate that both bookmarks and feeds depend on
- Metadata extraction (title, author, published date, favicon, og:image)

**Non-Goals:**
- Implementing every site-specific extractor on day one (Substack and Twitter/X only)
- Replacing the HTML-to-Markdown conversion (already in `core/shared/markdown/`)
- Supporting JavaScript-rendered pages that require a headless browser
- Implementing YouTube InnerTube extraction (future work, separate extractor)

## Decisions

### 1. New `core/web-extraction/` crate (not in `shared` or `feeds`)

**Decision:** Create a new crate at `core/web-extraction/` rather than adding to `shared` or `feeds`.

**Rationale:** Extraction is a distinct subsystem with its own growth trajectory. A dedicated crate:
- Clearly signals this is a meaningful, evolvable component
- Avoids `shared` becoming a kitchen sink (it already has markdown conversion + DB helpers)
- Allows `feeds` and `bookmarks` to depend on it without semantic coupling
- Makes site-specific extractors easy to add without touching the main crate

**Alternatives considered:**
- `core/shared/extraction/` — too deep in shared, extraction is more than a utility
- `core/feeds/src/extractor.rs` — wrong ownership, bookmarks shouldn't depend on feeds

### 2. `WebExtractor` trait with two-phase matching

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

**Decision:** Two-phase matching (URL pattern match + DOM-level confirmation) before invoking extraction.

**Rationale:** This is the Defuddle pattern. URL matching is coarse (e.g., `*.substack.com`). DOM confirmation (`can_extract`) does a fine-grained check — multiple extractors can match a URL, but only the first `can_extract()=true` wins. The double-check avoids false positives from regex alone.

**Alternatives considered:**
- URL-only matching — too coarse, can't distinguish article pages from listing pages
- DOM-only matching — expensive to run DOM parse on every candidate

### 3. `ExtractorRegistry` with ordered registration

```rust
pub struct ExtractorRegistry {
    extractors: Vec<Box<dyn WebExtractor>>,
}

impl ExtractorRegistry {
    pub fn register(&mut self, extractor: Box<dyn WebExtractor>);
    pub fn find_extractor(&self, url: &Url, html: &str) -> Option<&dyn WebExtractor>;
}
```

**Decision:** Registry walks extractors in registration order (priority). Site-specific extractors registered before generic ones.

**Rationale:** Some URLs match multiple extractors (e.g., `x.com` matches both `XArticleExtractor` and `TwitterExtractor`). Registration order lets us control priority explicitly. GenericExtractor is registered last with a catch-all URL pattern.

### 4. GenericExtractor: Defuddle-lite scoring algorithm

**Decision:** Implement the Defuddle content scoring pipeline:
1. Entry point detection (priority selectors: article, main, .post-content, etc.)
2. Content scoring (text density, link density, paragraph ratio, class bonuses)
3. Non-content removal (exact selectors, partial class patterns, hidden elements)
4. Content pattern cleanup (hero headers, bylines, trailing thin sections)
5. Retry with relaxed heuristics if word count too low

**Rationale:** This is proven in Defuddle/Readability. Implementing from scratch on `scraper` gives us full control and avoids external dependencies. The algorithm handles 80%+ of well-structured article sites.

**Alternatives considered:**
- Use `article-extractor` crate — GPL-3.0 license conflict
- Use `readability` crate — stale, Arc90 algorithm (older than Mozilla Readability)
- No scoring (purely structural) — current naive approach, too many failures

### 5. MetadataExtractor as a standalone component

**Decision:** Separate `MetadataExtractor` from content extraction, returning `PageMetadata` struct.

```rust
pub struct PageMetadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub description: Option<String>,
    pub published: Option<String>,
    pub domain: String,
    pub favicon: Option<String>,
    pub image: Option<String>,
    pub language: Option<String>,
    pub site_name: Option<String>,
}
```

**Rationale:** Metadata (og:title, schema.org, etc.) is purely HTML parsing — no scoring needed. Keeping it separate makes both easier to test and use independently. The bookmarks crate already has a working `extract_metadata()` — this formalizes it as a reusable component.

### 6. SubstackExtractor: Override for paywall-gated content

**Decision:** SubstackExtractor registered before GenericExtractor for `*.substack.com` domains.

**Rationale:** Substack pages often have content hidden behind CSS paywalls. The page structure includes `newsletter-modal` overlay divs and specific class patterns. A dedicated extractor handles these cases — stripping modal selectors and extracting the underlying article body. Relatively straightforward to implement given the generic scoring pipeline handles the rest.

### 7. TwitterExtractor: Thread-level extraction

**Decision:** TwitterExtractor for tweet threads (not timeline tweets).

**Rationale:** Twitter/X threads have a distinct DOM structure (tweet articles with `data-testid="tweet"`). Extracting the full thread requires walking the DOM tree of tweets. More complex than Substack but still DOM-based (no API needed for v1). A separate `XOembedExtractor` can provide oEmbed fallback if DOM extraction fails.

## Risks / Trade-offs

[Risk: Content extraction quality varies widely across sites] → Mitigation: Start with proven Defuddle scoring. Add site-specific extractors as failures are encountered. The registry makes this additive.

[Risk: Substack paywall CSS changes frequently] → Mitigation: SubstackExtractor uses class selectors that can be updated. Monitor failure rate and iterate.

[Risk: Twitter/X DOM changes with platform updates] → Mitigation: Site-specific extractors are isolated. DOM changes only affect the specific extractor, not the generic pipeline.

[Risk: Many sites are JS-rendered (React, Vue SPAs)] → Mitigation: Accept this limitation. Not solvable without a headless browser. Failed extractions get `FetchStatus::Failed` and are retryable.

[Risk: GenericExtractor retry heuristics add complexity] → Mitigation: Implement a minimal retry (word count < 200 → retry with relaxed selectors). Full retry cascade can be added incrementally.

## Open Questions

- Should `core/feeds/` also be refactored to use `web-extraction`? It has `extract_article_body()` but may not need the full registry — its source HTML often comes directly from feed XML.
- Should the crate expose async extraction directly (`fn extract_async(...)`) or keep sync extraction primary?
- For YouTube transcripts: should that be a separate extractor in `web-extraction` or a different crate?

## Why

Atlas needs to extract clean article content from arbitrary web pages for the bookmarks feature. The current extraction is naive — it only checks for `<article>` or `<main>` tags, which fails on most real websites. The same extraction pipeline will also benefit the feeds crate when articles need to be fetched from their source URLs.

## What Changes

- New `core/web-extraction/` crate with a `WebExtractor` trait and `ExtractorRegistry`
- `GenericExtractor` implementing Defuddle-style content scoring (Readability-lite)
- `MetadataExtractor` for OG tags, schema.org, and meta tag parsing
- Site-specific extractors for Substack and Twitter/X (pluggable, more can be added)
- `core/bookmarks/` refactored to use the new extraction crate
- `core/feeds/` refactored to use the new extraction crate (optional, for source URL fetching)

## Capabilities

### New Capabilities

- `web-extraction`: Trait-based web content extraction with site-specific override registry. Defines `WebExtractor` trait, `ExtractorRegistry`, `GenericExtractor`, `MetadataExtractor`, and site-specific extractors for Substack and Twitter/X.

## Impact

- New crate: `core/web-extraction/`
- Refactored: `core/bookmarks/src/services/mod.rs` (extract calls)
- Refactored: `core/feeds/src/extractor.rs` (can reuse GenericExtractor)
- No API breaking changes to existing public interfaces

## ADDED Requirements

### Requirement: ABF runtime lives in a standalone crate
The `core/abf` crate SHALL provide the complete ABF runtime — container creation, container opening, manifest schema, reader/paginator, reading sessions, and annotations — with no dependency on book-domain types (`Book`, `BookFormat`, epub/pdf converters).

#### Scenario: ABF crate compiles without books crate
- **WHEN** `core/abf` is compiled in isolation (without `core/books` as a dependency)
- **THEN** it compiles successfully with no missing symbol errors

#### Scenario: books crate depends on abf crate
- **WHEN** `core/books` is compiled
- **THEN** it resolves ABF types from `abf::` not from `crate::abf::`

---

### Requirement: Container write API accepts generic content
The `abf::container` module SHALL expose `create_abf_from_content(content: AbfContent, dest: &Path) -> Result<PathBuf>` where `AbfContent` carries chapters, manifest, optional source bytes, and optional assets. Format-specific converters produce `AbfContent`; container writes the ZIP.

#### Scenario: EPUB converter produces AbfContent
- **WHEN** `books::converters::epub::convert_epub_to_abf_content()` is called
- **THEN** it returns an `AbfContent` that `abf::container::create_abf_from_content` can write to disk

#### Scenario: RSS converter produces AbfContent
- **WHEN** `feeds::converter::convert_feed_to_abf_content()` is called
- **THEN** it returns an `AbfContent` that `abf::container::create_abf_from_content` can write to disk

---

### Requirement: Manifest supports RSS format data
`abf::manifest::FormatData` SHALL include an `rss: Option<RssFormatData>` field. `RssFormatData` SHALL carry: `feed_url`, `feed_title`, `home_url` (optional), `fetched_at` (ISO 8601), `feed_format` (`"rss2"` or `"atom"`), and `toc: Vec<TocEntry>`.

#### Scenario: RSS manifest round-trips through JSON
- **WHEN** an `AbfManifest` with `format_data.rss` set is serialized to JSON and deserialized back
- **THEN** all `RssFormatData` fields are preserved exactly

#### Scenario: Existing EPUB manifests are unaffected
- **WHEN** an existing ABF file with only `format_data.epub` is opened
- **THEN** `format_data.rss` is `None` and no error occurs

---

### Requirement: Reader works on feed ABF files unchanged
`abf::reader::AbfReader` SHALL open and paginate a feed-produced `.abf` file using the same code path as a book-produced `.abf` file.

#### Scenario: Feed ABF opens in reader
- **WHEN** `AbfReader::open(handle)` is called on a feed-produced ABF
- **THEN** the reader initialises, `total_positions()` reflects the total pages across all items, and `current_page_content()` returns markdown text

## ADDED Requirements

### Requirement: Fetch new articles for a feed
The system SHALL fetch a subscribed feed, convert only new articles to ABF, and update metadata.

#### Scenario: Fetch with new articles
- **WHEN** user runs `atlas feeds fetch <name>`
- **THEN** system fetches the feed XML, skips articles whose ID already exists in `articles/`, writes new articles as `articles/<article-slug>.abf`, and updates `last_fetched_at`, `fetch_count`, and `article_count` in `metadata.json`

#### Scenario: Fetch with no new articles
- **WHEN** user runs `atlas feeds fetch <name>` and all articles already exist
- **THEN** system updates `last_fetched_at` and prints "No new articles"

#### Scenario: Fetch all feeds
- **WHEN** user runs `atlas feeds fetch` with no argument
- **THEN** system fetches every subscribed feed sequentially and prints a per-feed summary

### Requirement: Per-article ABF storage
The system SHALL store each article as an individual ABF file under `articles/<article-slug>.abf`.

#### Scenario: Article written as ABF
- **WHEN** a new article is fetched
- **THEN** system creates `~/.atlas/feeds/<feed-slug>/articles/<article-slug>.abf` containing a single-chapter ABF with the article content as markdown

#### Scenario: Article content resolution
- **WHEN** converting an article to ABF
- **THEN** system uses embedded `content_html` if present, else fetches the article URL and extracts body HTML, else falls back to `summary`, else writes a placeholder

### Requirement: Article deduplication
The system SHALL not create duplicate ABF files for articles already fetched.

#### Scenario: Duplicate article skipped
- **WHEN** a fetched feed contains an article whose slug already exists in `articles/`
- **THEN** system skips that article and does not overwrite the existing ABF

#### Scenario: Article slug derived from ID
- **WHEN** generating the filename for an article ABF
- **THEN** system uses `slugify(item.id)`, falling back to `slugify(item.url)`, then `slugify(item.title)`

## ADDED Requirements

### Requirement: Subscribe to a feed
The system SHALL subscribe to an RSS or Atom feed by URL, creating a folder under `feeds_path/<slug>/` with a `metadata.json` file and performing an initial article fetch.

#### Scenario: Add a new feed
- **WHEN** user runs `atlas feeds add <url>`
- **THEN** system fetches the feed XML, resolves a unique slug from the feed title, creates `~/.atlas/feeds/<slug>/metadata.json`, fetches all current articles into `articles/`, and prints a success summary with article count

#### Scenario: Feed URL is unreachable
- **WHEN** user runs `atlas feeds add <url>` and the URL returns an error or timeout
- **THEN** system prints an error message and creates no files

#### Scenario: Feed slug conflicts with existing feed
- **WHEN** a new feed's slug matches an existing feed folder name
- **THEN** system appends `-2` (or `-3`, etc.) to the slug and proceeds

### Requirement: List subscribed feeds
The system SHALL display all subscribed feeds in a table showing name, URL, article count, and last fetched timestamp.

#### Scenario: List with subscriptions
- **WHEN** user runs `atlas feeds list`
- **THEN** system prints a table with one row per feed: slug, title, URL, article count, last fetched

#### Scenario: List with no subscriptions
- **WHEN** user runs `atlas feeds list` and no feeds are subscribed
- **THEN** system prints a friendly empty-state message

### Requirement: Remove a feed
The system SHALL remove a feed and all its articles after user confirmation.

#### Scenario: Remove an existing feed
- **WHEN** user runs `atlas feeds remove <name>`
- **THEN** system prompts for confirmation, and on confirmation deletes `~/.atlas/feeds/<name>/` recursively

#### Scenario: Remove a non-existent feed
- **WHEN** user runs `atlas feeds remove <name>` and no such feed folder exists
- **THEN** system prints an error message and exits

### Requirement: Feed metadata persisted in metadata.json
The system SHALL persist feed configuration and read state in `~/.atlas/feeds/<slug>/metadata.json`.

#### Scenario: Metadata written on subscribe
- **WHEN** a feed is successfully added
- **THEN** `metadata.json` contains: `feed_url`, `title`, `description`, `home_url`, `format`, `slug`, `added_at`, `last_fetched_at`, `fetch_count`, `article_count`, `tags`, `read_articles`

#### Scenario: Read state updated on mark-read
- **WHEN** an article is marked as read
- **THEN** its ID is appended to `read_articles` in `metadata.json`

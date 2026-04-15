## ADDED Requirements

### Requirement: Feed URL is the authoritative identity
The system SHALL use `feed_url` as the unique identifier for a feed subscription. No two subscriptions in `atlas.db` SHALL share the same `feed_url`.

#### Scenario: Duplicate URL rejected
- **WHEN** a user runs `atlas feeds add <url>` and that URL already exists in the database
- **THEN** the command SHALL exit with an error message: `already subscribed to '<title>' (slug: <slug>)`

#### Scenario: Different URL allowed
- **WHEN** a user runs `atlas feeds add <url2>` and `url2` differs from all existing feed URLs
- **THEN** the subscription SHALL be created successfully even if the feed title is identical to an existing subscription

### Requirement: Feed metadata persisted to atlas.db
The system SHALL store all feed metadata (title, description, slug, format, tags, read state, timestamps, counters) in the `feeds` table of `atlas.db`.

#### Scenario: Subscription persists across restarts
- **WHEN** a feed is added and the CLI process exits and restarts
- **THEN** `atlas feeds list` SHALL show the feed with correct metadata

#### Scenario: No metadata.json files created
- **WHEN** a feed is added
- **THEN** no `metadata.json` file SHALL be written to the feeds directory

### Requirement: Article ABF files written to disk on subscribe and fetch
The system SHALL write one `.abf` file per article to `~/.atlas/feeds/<slug>/articles/` during `add` and `fetch` operations.

#### Scenario: Articles written on initial subscribe
- **WHEN** `atlas feeds add <url>` succeeds
- **THEN** all current feed items SHALL be written as `.abf` files under `~/.atlas/feeds/<slug>/articles/`

#### Scenario: Existing articles not overwritten on fetch
- **WHEN** `atlas feeds fetch <slug>` is run and an article's ABF file already exists on disk
- **THEN** that article SHALL be skipped (not re-fetched or overwritten)

### Requirement: Feed removal deletes DB record and files
The system SHALL delete the feed's row from `atlas.db` AND remove the feed's directory from disk when `atlas feeds remove <slug>` is run.

#### Scenario: Feed removed completely
- **WHEN** `atlas feeds remove <slug>` is called for an existing feed
- **THEN** the feed row SHALL be deleted from `atlas.db` AND `~/.atlas/feeds/<slug>/` SHALL be removed from disk

#### Scenario: Remove non-existent feed errors
- **WHEN** `atlas feeds remove <slug>` is called for a slug not in the database
- **THEN** the command SHALL exit with an error: `feed '<slug>' not found`

### Requirement: Read state stored in atlas.db
The system SHALL persist per-article read state as a list of article IDs in the `read_articles_json` column of the `feeds` table.

#### Scenario: Mark article as read persists
- **WHEN** an article is marked as read in the TUI
- **THEN** its ID SHALL be stored in `read_articles_json` in `atlas.db` and persist across restarts

#### Scenario: Mark article as unread removes ID
- **WHEN** an article is marked as unread
- **THEN** its ID SHALL be removed from `read_articles_json` in `atlas.db`

### Requirement: Feed list reads from atlas.db
The system SHALL retrieve the list of subscribed feeds from `atlas.db`, not by scanning the filesystem.

#### Scenario: List is consistent with DB
- **WHEN** `atlas feeds list` is run
- **THEN** it SHALL return exactly the feeds present in the `feeds` table, sorted by title

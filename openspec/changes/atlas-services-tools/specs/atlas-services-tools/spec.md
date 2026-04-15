## ADDED Requirements

### Requirement: Books tools available to agent
The system SHALL expose 5 book operations as individual `AgentTool` implementations:
`list_books`, `get_book`, `search_books`, `get_library_stats`, `update_book_status`.

#### Scenario: Agent lists books by status
- **WHEN** the agent calls `list_books` with `{ "status": "reading" }`
- **THEN** the tool returns a JSON array of books whose read status matches, each with `id`, `title`, `author`, `status`, `progress`, `format`, `tags`

#### Scenario: Agent retrieves a single book
- **WHEN** the agent calls `get_book` with `{ "id": "<uuid>" }`
- **THEN** the tool returns the full book object as JSON, or `{ "error": "not found" }` if the ID does not exist

#### Scenario: Agent searches books
- **WHEN** the agent calls `search_books` with `{ "query": "Dostoevsky" }`
- **THEN** the tool returns matching books from `book_service.search_books()`

#### Scenario: Agent gets library stats
- **WHEN** the agent calls `get_library_stats` with `{}`
- **THEN** the tool returns aggregate counts from `book_service.get_library_stats()`

#### Scenario: Agent updates book status
- **WHEN** the agent calls `update_book_status` with `{ "id": "<uuid>", "status": "finished" }`
- **THEN** the tool calls `book_service.update_status()` and returns `{ "ok": true }`

### Requirement: Collections tools available to agent
The system SHALL expose 5 collection operations as individual `AgentTool` implementations:
`list_collections`, `get_collection`, `create_collection`, `add_book_to_collection`, `get_book_collections`.

#### Scenario: Agent lists collections
- **WHEN** the agent calls `list_collections` with `{}`
- **THEN** the tool returns all collections as JSON array with `id`, `name`, `description`, `parent_id`

#### Scenario: Agent creates a collection
- **WHEN** the agent calls `create_collection` with `{ "name": "Philosophy", "description": "..." }`
- **THEN** the tool calls `collection_service.create_collection()` and returns the created collection

#### Scenario: Agent adds a book to a collection
- **WHEN** the agent calls `add_book_to_collection` with `{ "collection_id": "...", "book_id": "..." }`
- **THEN** the tool calls `collection_service.add_book_to_collection()` and returns `{ "ok": true }`

#### Scenario: Agent gets book's collections
- **WHEN** the agent calls `get_book_collections` with `{ "book_id": "..." }`
- **THEN** the tool returns all collections containing that book

#### Scenario: Agent gets a single collection
- **WHEN** the agent calls `get_collection` with `{ "id": "..." }`
- **THEN** the tool returns the collection object or `{ "error": "not found" }`

### Requirement: Highlights tools available to agent
The system SHALL expose 4 highlight operations as individual `AgentTool` implementations:
`list_highlights`, `search_highlights`, `get_random_highlight`, `create_highlight`.

#### Scenario: Agent lists all highlights
- **WHEN** the agent calls `list_highlights` with `{}`
- **THEN** the tool returns all highlights with `id`, `content`, `datasource` fields

#### Scenario: Agent searches highlights
- **WHEN** the agent calls `search_highlights` with `{ "query": "consciousness" }`
- **THEN** the tool returns matching highlights from `highlight_service.search_highlights()`

#### Scenario: Agent gets a random highlight
- **WHEN** the agent calls `get_random_highlight` with `{}`
- **THEN** the tool returns one random highlight, or `{ "none": true }` if the library is empty

#### Scenario: Agent creates a highlight
- **WHEN** the agent calls `create_highlight` with `{ "content": "...", "source_title": "...", "source_type": "book" }`
- **THEN** the tool calls `highlight_service.create_highlight()` and returns the created highlight

### Requirement: Feeds tools available to agent
The system SHALL expose 4 feed operations as individual `AgentTool` implementations:
`list_feeds`, `add_feed`, `fetch_feed`, `list_articles`.

#### Scenario: Agent lists subscribed feeds
- **WHEN** the agent calls `list_feeds` with `{}`
- **THEN** the tool returns all feeds with `slug`, `title`, `url`, `last_fetched_at`, `article_count`

#### Scenario: Agent subscribes to a feed
- **WHEN** the agent calls `add_feed` with `{ "url": "https://..." }`
- **THEN** the tool calls `feed_service.add_feed()` and returns the created feed metadata

#### Scenario: Agent fetches new articles
- **WHEN** the agent calls `fetch_feed` with `{ "slug": "hacker-news" }`
- **THEN** the tool calls `feed_service.fetch_feed()` and returns `{ "new_articles": N, "skipped": M }`

#### Scenario: Agent lists articles for a feed
- **WHEN** the agent calls `list_articles` with `{ "slug": "hacker-news" }`
- **THEN** the tool returns articles with `id`, `title`, `url`, `published_at`, `read`

### Requirement: Bookmarks tools available to agent
The system SHALL expose 3 bookmark operations as individual `AgentTool` implementations:
`list_bookmarks`, `add_bookmark`, `get_bookmark`.

#### Scenario: Agent lists bookmarks
- **WHEN** the agent calls `list_bookmarks` with `{}`
- **THEN** the tool returns all bookmarks with `slug`, `url`, `title`, `tags`, `note`, `status`, `created_at`

#### Scenario: Agent saves a bookmark
- **WHEN** the agent calls `add_bookmark` with `{ "url": "https://..." }`
- **THEN** the tool calls `bookmark_service.add_bookmark()` and returns the created bookmark

#### Scenario: Agent gets a single bookmark
- **WHEN** the agent calls `get_bookmark` with `{ "slug": "some-article" }`
- **THEN** the tool returns the bookmark object or `{ "error": "not found" }`

### Requirement: Service injection at construction
The system SHALL inject each service as `Arc<XxxService>` into the tool constructor.

#### Scenario: Tool constructed with service
- **WHEN** a tool struct is instantiated with `ToolName::new(Arc::clone(&service))`
- **THEN** the tool stores the Arc internally and uses it on every `execute()` call

### Requirement: Errors serialized as JSON
The system SHALL return `{ "error": "<message>" }` from any tool that encounters a service error.

#### Scenario: Service returns an error
- **WHEN** the underlying service call returns `Err(...)`
- **THEN** the tool returns a JSON string `{ "error": "<error message>" }` rather than panicking

### Requirement: BookmarkService added to AppContext
The system SHALL store a `BookmarkService` handle on `AppContext` so the `ai` command can construct bookmark tools without duplicating setup.

#### Scenario: AppContext provides BookmarkService
- **WHEN** `AppContext::new()` is called
- **THEN** a `bookmark_service: Arc<BookmarkService<...>>` field is available on the returned context

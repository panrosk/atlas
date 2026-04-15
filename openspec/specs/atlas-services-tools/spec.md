# Atlas Services Tools — Agent Tool Spec

Fine-grained `AgentTool` implementations for `core/agent` that expose Atlas services
(books, collections, highlights, feeds, bookmarks) to the LLM. One struct per operation.

Each tool receives its service via constructor injection (`Arc<XxxService>`), implements
`yoagent::types::AgentTool`, and returns JSON-serialised results as a `String`.

---

## Architecture

```
AtlasAgent
  └── tools: Vec<Box<dyn AgentTool>>
        ├── books::ListBooksTool(Arc<BookService>)
        ├── books::GetBookTool(Arc<BookService>)
        ├── books::SearchBooksTool(Arc<BookService>)
        ├── books::GetLibraryStatsTool(Arc<BookService>)
        ├── books::UpdateBookStatusTool(Arc<BookService>)
        ├── collections::ListCollectionsTool(Arc<CollectionService>)
        ├── collections::GetCollectionTool(Arc<CollectionService>)
        ├── collections::CreateCollectionTool(Arc<CollectionService>)
        ├── collections::AddBookToCollectionTool(Arc<CollectionService>)
        ├── collections::GetBookCollectionsTool(Arc<CollectionService>)
        ├── highlights::ListHighlightsTool(Arc<HighlightService>)
        ├── highlights::SearchHighlightsTool(Arc<HighlightService>)
        ├── highlights::GetRandomHighlightTool(Arc<HighlightService>)
        ├── highlights::CreateHighlightTool(Arc<HighlightService>)
        ├── feeds::ListFeedsTool(Arc<FeedService>)
        ├── feeds::AddFeedTool(Arc<FeedService>)
        ├── feeds::FetchFeedTool(Arc<FeedService>)
        ├── feeds::ListArticlesTool(Arc<FeedService>)
        ├── bookmarks::ListBookmarksTool(Arc<BookmarkService>)
        ├── bookmarks::AddBookmarkTool(Arc<BookmarkService>)
        └── bookmarks::GetBookmarkTool(Arc<BookmarkService>)
```

Tools live under `core/agent/src/tools/` as submodules:
`books.rs`, `collections.rs`, `highlights.rs`, `feeds.rs`, `bookmarks.rs`.

---

## Module layout

```
core/agent/src/tools/
  mod.rs          ← re-exports all tool constructors
  books.rs
  collections.rs
  highlights.rs
  feeds.rs
  bookmarks.rs
```

`agent` `Cargo.toml` gains workspace dependencies on:
`books`, `highlights`, `feeds`, `bookmarks`, `shared`

---

## Books tools

### `ListBooksTool`
- **Tool name**: `list_books`
- **Description**: List all books in the library with metadata
- **Input schema**: `{ status?: "reading" | "finished" | "want_to_read" | "dropped" }`
- **Calls**: `book_service.list_books(ListBooksOptions { status, .. })`
- **Returns**: JSON array of `{ id, title, author, status, progress, format, tags }`

### `GetBookTool`
- **Tool name**: `get_book`
- **Description**: Get full details of a single book by ID
- **Input schema**: `{ id: string }`
- **Calls**: `book_service.get_book(id)`
- **Returns**: JSON object with full book fields, or error if not found

### `SearchBooksTool`
- **Tool name**: `search_books`
- **Description**: Full-text search across book titles and authors
- **Input schema**: `{ query: string }`
- **Calls**: `book_service.search_books(&query)`
- **Returns**: JSON array of matching books (same shape as `list_books`)

### `GetLibraryStatsTool`
- **Tool name**: `get_library_stats`
- **Description**: Get aggregate stats about the library (total books, by status, by format)
- **Input schema**: `{}`
- **Calls**: `book_service.get_library_stats()`
- **Returns**: JSON object `{ total, reading, finished, want_to_read, dropped, by_format: {...} }`

### `UpdateBookStatusTool`
- **Tool name**: `update_book_status`
- **Description**: Change a book's reading status
- **Input schema**: `{ id: string, status: "reading" | "finished" | "want_to_read" | "dropped" }`
- **Calls**: `book_service.update_status(id, status)`
- **Returns**: `{ ok: true }` or error message

---

## Collections tools

### `ListCollectionsTool`
- **Tool name**: `list_collections`
- **Description**: List all collections in the library
- **Input schema**: `{}`
- **Calls**: `collection_service.list_all_collections()`
- **Returns**: JSON array of `{ id, name, description, parent_id, book_count }`

### `GetCollectionTool`
- **Tool name**: `get_collection`
- **Description**: Get a collection and its books by collection ID
- **Input schema**: `{ id: string }`
- **Calls**: `collection_service.get_collection(id)`
- **Returns**: JSON object with collection fields

### `CreateCollectionTool`
- **Tool name**: `create_collection`
- **Description**: Create a new collection, optionally nested under a parent
- **Input schema**: `{ name: string, description?: string, parent_id?: string }`
- **Calls**: `collection_service.create_collection(input)`
- **Returns**: Created collection as JSON

### `AddBookToCollectionTool`
- **Tool name**: `add_book_to_collection`
- **Description**: Add a book to an existing collection
- **Input schema**: `{ collection_id: string, book_id: string }`
- **Calls**: `collection_service.add_book_to_collection(collection_id, book_id)`
- **Returns**: `{ ok: true }` or error message

### `GetBookCollectionsTool`
- **Tool name**: `get_book_collections`
- **Description**: List all collections that a given book belongs to
- **Input schema**: `{ book_id: string }`
- **Calls**: `collection_service.get_book_collections(book_id)`
- **Returns**: JSON array of collections

---

## Highlights tools

### `ListHighlightsTool`
- **Tool name**: `list_highlights`
- **Description**: List all saved highlights across all sources
- **Input schema**: `{ limit?: number }`
- **Calls**: `highlight_service.list_all_highlights()`
- **Returns**: JSON array of `{ id, content, datasource: { title, author, type } }`

### `SearchHighlightsTool`
- **Tool name**: `search_highlights`
- **Description**: Full-text search across saved highlights
- **Input schema**: `{ query: string }`
- **Calls**: `highlight_service.search_highlights(&query)`
- **Returns**: JSON array of matching highlights (same shape as `list_highlights`)

### `GetRandomHighlightTool`
- **Tool name**: `get_random_highlight`
- **Description**: Get a random highlight for serendipitous discovery
- **Input schema**: `{}`
- **Calls**: `highlight_service.get_random_highlight()`
- **Returns**: Single highlight object or `{ none: true }` if library is empty

### `CreateHighlightTool`
- **Tool name**: `create_highlight`
- **Description**: Save a new highlight with its source information
- **Input schema**: `{ content: string, source_title: string, source_author?: string, source_type: "book" | "website" | "article" }`
- **Calls**: `highlight_service.create_highlight(input)`
- **Returns**: Created highlight as JSON

---

## Feeds tools

### `ListFeedsTool`
- **Tool name**: `list_feeds`
- **Description**: List all subscribed RSS/Atom feeds
- **Input schema**: `{}`
- **Calls**: `feed_service.list_feeds()`
- **Returns**: JSON array of `{ slug, title, url, last_fetched_at, article_count }`

### `AddFeedTool`
- **Tool name**: `add_feed`
- **Description**: Subscribe to a new RSS or Atom feed by URL
- **Input schema**: `{ url: string }`
- **Calls**: `feed_service.add_feed(&url)`
- **Returns**: Created feed metadata as JSON

### `FetchFeedTool`
- **Tool name**: `fetch_feed`
- **Description**: Fetch new articles for a subscribed feed by slug
- **Input schema**: `{ slug: string }`
- **Calls**: `feed_service.fetch_feed(&slug)`
- **Returns**: `{ new_articles: number, skipped: number }` summary

### `ListArticlesTool`
- **Tool name**: `list_articles`
- **Description**: List articles for a given feed
- **Input schema**: `{ slug: string }`
- **Calls**: `feed_service.list_articles(&slug)`
- **Returns**: JSON array of `{ id, title, url, published_at, read }`

---

## Bookmarks tools

### `ListBookmarksTool`
- **Tool name**: `list_bookmarks`
- **Description**: List all read-it-later bookmarks
- **Input schema**: `{ status?: "pending" | "fetched" | "failed" }`
- **Calls**: `bookmark_service.list_bookmarks()` or `list_by_status(status)`
- **Returns**: JSON array of `{ slug, url, title, tags, note, status, created_at }`

### `AddBookmarkTool`
- **Tool name**: `add_bookmark`
- **Description**: Save a URL as a read-it-later bookmark
- **Input schema**: `{ url: string }`
- **Calls**: `bookmark_service.add_bookmark(&url)`
- **Returns**: Created bookmark as JSON

### `GetBookmarkTool`
- **Tool name**: `get_bookmark`
- **Description**: Get a single bookmark by its slug
- **Input schema**: `{ slug: string }`
- **Calls**: `bookmark_service.get_bookmark(&slug)`
- **Returns**: Bookmark object or error if not found

---

## Error handling

All tools return a `String` result. On service error the string is a JSON error object:
`{ "error": "<message>" }` — the agent can read and reason about it without panicking.

## Shared service container

The caller (CLI `ai` command) constructs all services from `AppContext` and passes
`Arc` handles into each tool constructor. The agent crate does not own the DB pool.

```
// in apps/cli/src/commands/ai.rs
let tools: Vec<Box<dyn AgentTool>> = vec![
    Box::new(ListBooksTool::new(Arc::clone(&ctx.book_service))),
    Box::new(GetBookTool::new(Arc::clone(&ctx.book_service))),
    // ...
];
let mut agent = AtlasAgent::new(config, tools);
```

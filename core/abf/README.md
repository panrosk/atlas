# ABF - Atlas Book Format

ABF is a ZIP-based container format for storing books with annotations, reading progress, and AI conversations. It's designed as Atlas's native format, converting various source formats (EPUB, PDF, RSS, Web) into a unified structure.

## Overview

```
book.abf (ZIP file)
├── manifest.json              # Book metadata and format info
├── source/                    # Original source file (optional)
│   └── <original-filename>    # EPUB, PDF, etc.
│   └── assets/                # Images and other assets
├── content/                   # Chapters as Markdown
│   ├── ch-000.md
│   ├── ch-001.md
│   └── ...
├── annotations/
│   ├── highlights.json        # User highlights
│   └── notes.json             # User notes
├── reading-sessions/
│   └── default.json           # Reading position and stats
└── conversations/             # AI chat history
    └── <uuid>.jsonl
```

## Manifest (`manifest.json`)

The manifest contains all book metadata and format-specific data.

```json
{
  "version": "1.0",
  "created_at": "2025-01-14T10:30:00Z",
  "source": {
    "format": "epub",
    "filename": "my-book.epub",
    "hash": "sha256:abc123...",
    "size_bytes": 1048576
  },
  "book": {
    "title": "Book Title",
    "authors": ["Author Name"],
    "language": "en",
    "description": "Optional description"
  },
  "format_data": {
    "epub": {
      "uid": "unique-identifier",
      "epub_version": "3.0",
      "spine": [...],
      "toc": [...]
    }
  }
}
```

### Source Info

| Field | Description |
|-------|-------------|
| `format` | Source format: `epub`, `pdf`, `rss`, `web` |
| `filename` | Original filename |
| `hash` | SHA-256 hash with `sha256:` prefix |
| `size_bytes` | Original file size |

### Book Info

| Field | Description |
|-------|-------------|
| `title` | Book title |
| `authors` | List of author names |
| `language` | ISO language code |
| `description` | Optional book description |

### Format Data

Format-specific metadata varies by source type:

**EPUB:**
```json
{
  "epub": {
    "uid": "urn:uuid:...",
    "epub_version": "3.0",
    "spine": [{ "id": "ch1", "file": "content/ch-000.md", "spine_order": 0 }],
    "toc": [{ "id": "toc-1", "title": "Chapter 1", "file": "content/ch-000.md", "spine_order": 0, "depth": 0 }]
  }
}
```

**PDF:**
```json
{
  "pdf": {
    "page_count": 250,
    "toc": [...]
  }
}
```

**RSS:**
```json
{
  "rss": {
    "feed_url": "https://example.com/feed.xml",
    "feed_title": "Feed Name",
    "home_url": "https://example.com",
    "fetched_at": "2025-01-14T10:00:00Z",
    "feed_format": "rss2",
    "toc": [...]
  }
}
```

**Web Article:**
```json
{
  "web": {
    "source_url": "https://example.com/article",
    "saved_at": "2025-01-14T10:00:00Z",
    "fetched_at": "2025-01-14T10:00:00Z",
    "source_domain": "example.com",
    "published_at": "2025-01-10T09:00:00Z",
    "tags": ["tag1", "tag2"],
    "note": "Optional user note",
    "toc": [...]
  }
}
```

## Content (`content/`)

All source formats are converted to Markdown chapters:

- Files named `ch-000.md`, `ch-001.md`, etc.
- Stored in reading order (matches spine for EPUBs)
- Plain Markdown for easy rendering

## Annotations

### Highlights (`annotations/highlights.json`)

```json
[
  {
    "id": "uuid-here",
    "file": "content/ch-003.md",
    "start": 150,
    "end": 280,
    "text": "The highlighted text excerpt...",
    "created_at": "2025-01-14T10:30:00Z"
  }
]
```

| Field | Description |
|-------|-------------|
| `id` | Unique identifier |
| `file` | Path within ABF ZIP |
| `start` | Start byte offset in the markdown file |
| `end` | End byte offset |
| `text` | The highlighted text snippet |
| `created_at` | RFC3339 timestamp |

### Notes (`annotations/notes.json`)

```json
[
  {
    "id": "uuid-here",
    "file": "content/ch-003.md",
    "start": 150,
    "end": 280,
    "text": "The text being annotated...",
    "body": "User's note content",
    "created_at": "2025-01-14T10:30:00Z"
  }
]
```

| Field | Description |
|-------|-------------|
| `id` | Unique identifier |
| `file` | Path within ABF ZIP |
| `start` | Start byte offset |
| `end` | End byte offset |
| `text` | The annotated text |
| `body` | User's note |
| `created_at` | RFC3339 timestamp |

## Reading Sessions (`reading-sessions/default.json`)

```json
{
  "position": {
    "file": "content/ch-005.md",
    "char_offset": 1234,
    "progress": 0.42
  },
  "stats": {
    "total_seconds": 3600,
    "sessions_count": 5,
    "last_read_at": "2025-01-14T10:30:00Z"
  }
}
```

### ReadingPosition

| Field | Description |
|-------|-------------|
| `file` | Current chapter path |
| `char_offset` | Byte offset within the file |
| `progress` | Overall progress (0.0 to 1.0) |

### ReadingStats

| Field | Description |
|-------|-------------|
| `total_seconds` | Total time spent reading |
| `sessions_count` | Number of reading sessions |
| `last_read_at` | Last session timestamp |

## Conversations (`conversations/*.jsonl`)

AI chat history stored as JSONL (one JSON object per line):

```jsonl
{"type":"header","id":"uuid","book_title":"Book Name","created_at":"2025-01-14T10:00:00Z","position_at_open":{"file":"content/ch-001.md","char_offset":0,"progress":0.0}}
{"type":"user_message","text":"What is this chapter about?"}
{"type":"assistant_message","text":"This chapter introduces..."}
{"type":"reader_block","chapter_index":3,"chapter_title":"Chapter 4","progress":0.25}
{"type":"context_push","chapter_index":3,"chapter_title":"Chapter 4","content":"..."}
```

### Turn Types

| Type | Description |
|------|-------------|
| `header` | Conversation metadata (first line) |
| `user_message` | User's question/comment |
| `assistant_message` | AI response |
| `reader_block` | Current reading position context |
| `context_push` | Chapter content sent to AI |

### ConversationHeader

| Field | Description |
|-------|-------------|
| `id` | Conversation UUID |
| `book_title` | Book being discussed |
| `author` | Book author |
| `chapter_count` | Total chapters |
| `position_at_open` | Where user was when starting |
| `created_at` | Creation timestamp |
| `first_user_message` | First message (for preview) |

## Rust API

### Creating an ABF

```rust
use abf::{create_abf_from_content, AbfContent, AbfManifest};

let content = AbfContent {
    manifest: manifest,
    chapters: vec![
        ("content/ch-000.md".to_string(), b"# Chapter 1\n...".to_vec()),
    ],
    source_bytes: Some(original_epub_bytes),
    assets: vec![],
};

create_abf_from_content(content, &PathBuf::from("book.abf"))?;
```

### Opening an ABF

```rust
use abf::open_abf;

let handle = open_abf(&PathBuf::from("book.abf"))?;
let manifest = handle.read_manifest();
let chapter = handle.read_chapter("content/ch-003.md")?;
```

### Working with Annotations

```rust
// Read annotations
let store = handle.read_annotations()?;

// Add a highlight
handle.add_highlight(Highlight {
    id: uuid::Uuid::new_v4().to_string(),
    file: "content/ch-001.md".to_string(),
    start: 100,
    end: 250,
    text: "Highlighted text".to_string(),
    created_at: Utc::now().to_rfc3339(),
})?;

// Delete a highlight
handle.delete_highlight("highlight-id")?;
```

### Reading Progress

```rust
// Read current session
let session = handle.read_session()?;

// Update and save
handle.write_session(&ReadingSession {
    position: Some(ReadingPosition {
        file: "content/ch-005.md".to_string(),
        char_offset: 1234,
        progress: 0.42,
    }),
    stats: ReadingStats {
        total_seconds: 3600,
        sessions_count: 5,
        last_read_at: Some(Utc::now().to_rfc3339()),
    },
})?;
```

### Conversations

```rust
// List all conversations
let convos = list_conversations(&abf_path)?;

// Create new conversation
let header = ConversationHeader {
    id: uuid::Uuid::new_v4().to_string(),
    book_title: Some("Book Title".to_string()),
    created_at: Utc::now().to_rfc3339(),
    ..Default::default()
};
let zip_path = create_conversation(&abf_path, header)?;

// Append turns
append_conversation_turn(&abf_path, &zip_path, ConversationTurn::UserMessage {
    text: "What is the main theme?".to_string(),
})?;

// Read conversation
let turns = read_conversation(&abf_path, &zip_path)?;
```

## Design Decisions

1. **ZIP-based**: Standard format, easy to inspect and debug
2. **Markdown content**: Universal, portable, easy to render
3. **Byte offsets for annotations**: Precise positioning that survives format changes
4. **Source verification**: SHA-256 hash ensures integrity
5. **JSONL for conversations**: Append-friendly, line-delimited parsing
6. **Atomic writes**: Uses temp file + rename for safe updates

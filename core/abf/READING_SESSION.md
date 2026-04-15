# Reading Session

The reading session tracks a user's position and statistics while reading a book in ABF format.

## Storage Location

```
reading-sessions/default.json
```

Currently only a single "default" session is supported. Future versions may support multiple named sessions (e.g., for different devices or reading modes).

## Data Structure

### ReadingSession

```rust
pub struct ReadingSession {
    pub position: Option<ReadingPosition>,
    pub stats: ReadingStats,
}
```

| Field | Type | Description |
|-------|------|-------------|
| `position` | `Option<ReadingPosition>` | Current reading position. `None` if the book has never been opened. |
| `stats` | `ReadingStats` | Aggregate statistics about reading activity. |

### ReadingPosition

```rust
pub struct ReadingPosition {
    pub file: String,
    pub char_offset: usize,
    pub progress: f64,
}
```

| Field | Type | Description |
|-------|------|-------------|
| `file` | `String` | Path within the ABF ZIP to the current chapter, e.g. `"content/ch-005.md"`. This identifies which chapter the user is currently viewing. |
| `char_offset` | `usize` | Byte offset within the markdown file. This is a viewport-independent position that allows resuming at the exact character, regardless of screen size or font settings. |
| `progress` | `f64` | Overall book progress as a value in `[0.0, 1.0]`. For example, `0.42` means the user is 42% through the book. Used for progress bars and sorting by "last read position". |

### ReadingStats

```rust
pub struct ReadingStats {
    pub total_seconds: u64,
    pub sessions_count: u32,
    pub last_read_at: Option<String>,
}
```

| Field | Type | Description |
|-------|------|-------------|
| `total_seconds` | `u64` | Total cumulative time spent reading this book, in seconds. Updated each time the user closes the book or the session is saved. |
| `sessions_count` | `u32` | Number of distinct reading sessions. Incremented each time the book is opened. Useful for analytics and "recently read" sorting. |
| `last_read_at` | `Option<String>` | RFC3339 timestamp of when the book was last closed. `None` if the book has never been opened. Used for "last read" sorting and UI labels like "Read 2 hours ago". |

## Example JSON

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

## Rust API

### Reading the Session

```rust
use abf::open_abf;

let handle = open_abf(&PathBuf::from("book.abf"))?;
let session = handle.read_session()?;

if let Some(pos) = &session.position {
    println!("Currently at chapter: {}", pos.file);
    println!("Progress: {:.0}%", pos.progress * 100.0);
}

println!("Total reading time: {} seconds", session.stats.total_seconds);
println!("Sessions: {}", session.stats.sessions_count);
```

### Updating the Session

```rust
use abf::{open_abf, ReadingSession, ReadingPosition, ReadingStats};
use chrono::Utc;

let handle = open_abf(&PathBuf::from("book.abf"))?;
let mut session = handle.read_session()?;

// Update position
session.position = Some(ReadingPosition {
    file: "content/ch-006.md".to_string(),
    char_offset: 2500,
    progress: 0.48,
});

// Update stats
session.stats.total_seconds += 300; // 5 more minutes
session.stats.last_read_at = Some(Utc::now().to_rfc3339());

// Persist changes
handle.write_session(&session)?;
```

### Starting a New Session

When a user opens a book, increment the session count:

```rust
let handle = open_abf(&PathBuf::from("book.abf"))?;
let mut session = handle.read_session()?;

session.stats.sessions_count += 1;

handle.write_session(&session)?;
```

### Computing Progress

The `compute_progress` function calculates the progress value based on byte position:

```rust
use abf::compute_progress;

let file_sizes = vec![
    ("content/ch-000.md".to_string(), 5000),
    ("content/ch-001.md".to_string(), 3200),
    ("content/ch-002.md".to_string(), 4800),
];

// User is at character 1500 in chapter 1
let progress = compute_progress(&file_sizes, "content/ch-001.md", 1500);
// progress ≈ 0.35 (35% through the book)
```

**Formula:**
```
progress = (bytes_before_current_file + char_offset) / total_bytes
```

## Page Layout (Advanced)

For paginated rendering (e.g., showing page numbers), use `PageLayout`:

```rust
use abf::PageLayout;

// Create layout with chapter sizes
let file_sizes = vec![
    ("content/ch-000.md".to_string(), 5000),
    ("content/ch-001.md".to_string(), 3200),
];
let layout = PageLayout::new(&file_sizes, page_size: 1000, content_width: 80);

// Resolve global position to chapter + local page
let (chapter_index, local_page) = layout.resolve(global_pos: 5);

// Get global position from chapter + page
let global_pos = layout.global_pos(chapter_index: 2, local_page: 3);

// Total pages in the book
println!("Total pages: {}", layout.total_positions);
```

### PageLayout Fields

| Field | Type | Description |
|-------|------|-------------|
| `page_size` | `usize` | Characters per page (minimum 200) |
| `content_width` | `usize` | Character width for layout calculations |
| `chapter_page_counts` | `Vec<Option<usize>>` | Cached exact page counts per chapter |
| `chapter_offsets` | `Vec<usize>` | Starting page number for each chapter |
| `total_positions` | `usize` | Total pages in the book |
| `byte_sizes` | `Vec<usize>` | Byte size of each chapter |

## How Updates Work

ABF uses atomic writes to prevent corruption:

1. Read all ZIP entries into memory
2. Modify the `reading-sessions/default.json` entry
3. Write to a temporary file `book.abf.tmp`
4. Atomically rename temp file to `book.abf`

This ensures the ABF is never left in a corrupted state, even if the app crashes during the write.

## Best Practices

1. **Save on exit**: Always call `write_session` when the user closes the book
2. **Debounce saves**: For long reading sessions, save periodically (e.g., every 5 minutes) rather than on every character change
3. **Track time**: Calculate elapsed time between session start and end to update `total_seconds`
4. **Progress consistency**: Use `compute_progress` or `PageLayout` to ensure consistent progress values across different viewports

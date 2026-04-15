# TUI Components

Reusable TUI components for building terminal UIs with ratatui.

## Components

### BookCard
A card component for displaying book information:
- Book title
- Progress percentage (e.g., "Progress: 45%") or completion status
- Chapter/arc information
- Tags/genres
- Rating (0.0-10.0)

#### Example
```rust
use tui_components::components::{BookCard, BookCardData};

let card = BookCardData::new("Worm".to_string())
    .with_progress("Arc 1, Ch 1.1".to_string(), 25)
    .with_tags(vec!["Web Serial".to_string()])
    .with_rating(9.2);

let book_card = BookCard::new(card);
let info_lines = book_card.render_info(); // Vec<Line>
```

### StatusIndicator
A simple indicator component showing status with symbol and color:
- Status variants: Idle, Loading, Success, Error, Warning
- Automatic color and symbol mapping

#### Example
```rust
use tui_components::components::StatusIndicator;
use tui_components::components::status_indicator::Status;

let indicator = StatusIndicator::new(Status::Success);
let span = indicator.render(); // Span with styled symbol
```

## Testing

### Unit Tests
```bash
cargo test -p tui-components
```

### Interactive Demo
```bash
cargo run --example demo -p tui-components
```

**Demo Controls:**
- `←/→` or `h/l` - Navigate between books
- `q` - Exit demo

The demo displays one book at a time (centered on screen) with:
- Title
- Progress percentage or "Completed ✓"
- Chapter/arc information
- Tags
- Rating

## Demo Usage

The demo showcases 5 books:
1. **Worm** - 25% progress, Web Serial, Rating 9.2/10
2. **Cradle** - 100% complete, Cultivation, Rating 9.8/10
3. **Mistborn** - 45% progress, Fantasy, Rating 8.5/10
4. **The Way of Kings** - 35% progress, Epic Fantasy, Rating 9.6/10
5. **Code Health Guardian** - 60% progress, Technical, Rating 8.9/10

```bash
cargo run --example demo -p tui-components
```

Then use arrow keys to flip through the books.

## Architecture

```
core/tui-components/
├── src/
│   ├── lib.rs                    # Main library
│   ├── components/               # Component modules
│   │   ├── mod.rs               # Component exports
│   │   ├── status_indicator.rs  # Status indicator component
│   │   └── book_card.rs         # Book card component
│   └── demo/                     # Demo module for testing
│       └── mod.rs               # Interactive demo
├── assets/
│   └── covers/                   # Book cover images
│       ├── worm.jpg
│       ├── mistborn.jpg
│       ├── way-of-kings.jpg
│       ├── code-health-guardian.jpg
│       └── cradle.ppm
├── examples/
│   └── demo.rs                   # Demo entry point
└── Cargo.toml
```

## Design Patterns

Components follow these patterns:

- **Builder Pattern**: Configuration through method chaining
- **Immutable Rendering**: `render()` method returns owned `Vec<Line>`
- **No State Management**: Components receive data, don't manage application state
- **Testable**: Unit tests verify component logic, separate from rendering
- **Composable**: Render output can be combined with other ratatui widgets

## Adding New Components

1. Create a new file in `src/components/`
2. Implement the component with a builder pattern for configuration
3. Add unit tests in `#[cfg(test)]` module
4. Export from `src/components/mod.rs`
5. Add demo showcase in `src/demo/mod.rs` (optional)

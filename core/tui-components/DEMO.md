# BookCard Component Demo

## Running the Demo

```bash
cargo run --example demo -p tui-components
```

**Controls:**
- `←/→` or `h/l` - Navigate between book cards
- `q` - Exit demo

## What You'll See

The demo displays 5 sample books with different states:

```
┌─────────────────┐  ┌─────────────────┐  ┌─────────────────┐
│ 📖 Worm         │  │ 📖 Cradle       │  │ 📖 Mistborn     │
│                 │  │                 │  │                 │
│ Progress: ██░░  │  │ Completed ✓     │  │ Progress: ████░ │
│ Arc 1, Ch 1.1   │  │ 12 books        │  │ Book 2, Ch 15   │
│ 🏷️  Web Serial  │  │ 🏷️  Cultivation │  │ 🏷️  Fantasy     │
│ ⭐ 9.2/10        │  │ ⭐ 9.8/10        │  │ ⭐ 8.5/10        │
└─────────────────┘  └─────────────────┘  └─────────────────┘

┌─────────────────┐  ┌─────────────────┐
│ 📖 The Way of.. │  │ 📖 Code Health..│
│                 │  │                 │
│ Progress: ███░░ │  │ Progress: ██████│
│ Part 2          │  │ Ch 5            │
│ 🏷️  Epic Fantasy │  │ 🏷️  Technical   │
│ ⭐ 9.6/10        │  │ ⭐ 8.9/10        │
└─────────────────┘  └─────────────────┘
```

## Card Features

### Progress States
- **In Progress**: Shows progress bar and chapter info
- **Completed**: Displays "Completed ✓" status

### Visual Elements
- 📖 Book emoji
- Progress bar with fill characters (█ for filled, ░ for empty)
- Optional tags/genres
- ⭐ Rating from 0.0 to 10.0

## Example Data

The demo uses these real books:
1. **Worm** - 25% progress, Web Serial, Rating 9.2/10
2. **Cradle** - Completed, Cultivation, Rating 9.8/10
3. **Mistborn** - 45% progress, Fantasy, Rating 8.5/10
4. **The Way of Kings** - 35% progress, Epic Fantasy, Rating 9.6/10
5. **Code Health Guardian** - 60% progress, Technical, Rating 8.9/10

## Interactive Features

- Navigate left/right through the book collection
- Current selection is highlighted with cyan color
- Shows book count and current book name in footer
- Real-time responsive to terminal size (cards wrap as needed)

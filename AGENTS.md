# AGENTS.md - Atlas Development Guide

> **Overview**: This guide helps developers and AI agents understand the Atlas codebase, architecture, and development workflows. Atlas is a local-first book highlights management application with multiple frontends (CLI, TUI, Desktop GUI).

---

## Table of Contents

1. [Build & Test Commands](#build--test-commands)
2. [Architecture Overview](#architecture-overview)
3. [Backend (Rust Core)](#backend-rust-core)
4. [Frontend (Tauri Desktop App)](#frontend-tauri-desktop-app)
5. [CLI Application](#cli-application)
6. [Development Workflow](#development-workflow)

---

## Build & Test Commands

### Rust Backend & CLI

```bash
# Build all Rust packages
cargo build

# Build in release mode
cargo build --release

# Run all tests
cargo test

# Run tests for a specific package
cargo test -p highlights
cargo test -p books

# Run a specific test
cargo test -p highlights test_name

# Run tests with output
cargo test -- --nocapture

# Check code without building (faster)
cargo check

# Format code (required before commit)
cargo fmt

# Lint with clippy
cargo clippy -- -D warnings

# Run CLI app
cargo run --bin atlas-cli -- <command>
```

### Tauri Desktop App

```bash
# Navigate to Tauri app directory
cd apps/atlas-tauri

# Install dependencies (first time)
npm install
# or
bun install

# Development mode (hot reload)
npm run dev
# This starts Vite dev server + Tauri window

# Build for production
npm run build

# Tauri-specific commands
npm run tauri dev        # Run in dev mode
npm run tauri build      # Build distributable
npm run tauri info       # Show Tauri info

# Format frontend code
npx prettier --write "src/**/*.{ts,tsx}"

# Type check
npm run build  # TypeScript check happens here
```

---

## Architecture Overview

**Atlas** is a local-first, privacy-focused application for managing book highlights. It follows a workspace monorepo pattern with clear separation of concerns.

### Project Structure

```
atlas/
├── apps/                          # User-facing applications
│   ├── cli/                      # Command-line interface (Rust)
│   ├── atlas-tauri/              # Desktop GUI (React + Tauri)
│   └── tui/                      # Terminal UI (planned)
│
├── core/                          # Core business logic (Rust)
│   ├── books/                    # Book metadata & EPUB/PDF reader
│   ├── highlights/               # Highlight management service
│   ├── bookmarks/                # Read-it-later bookmarks
│   ├── datasources/              # Import from various sources
│   ├── devices/                  # Device management
│   ├── tui-components/           # Terminal UI components
│   └── shared/                   # Shared utilities, config, DB helpers
│
├── docs/                          # Documentation
│   ├── ARCHITECTURE.md           # Detailed technical architecture
│   └── *.md                      # Feature specs and guides
│
├── Cargo.toml                     # Rust workspace configuration
└── AGENTS.md                      # This file
```

### Core Principles

1. **Local-First**: All data stored locally in SQLite, works fully offline
2. **Privacy by Design**: User owns their data, E2E encryption for sync
3. **Performance First**: Fast search (<100ms for 10k+ highlights), instant startup
4. **Extensibility**: Plugin system, API-first design
5. **Multi-Platform**: CLI, TUI, Desktop GUI (Tauri), future Mobile apps

### Technology Stack

**Backend:**
- **Language**: Rust 2021
- **Database**: SQLite with FTS5 (full-text search)
- **Async Runtime**: Tokio
- **Database ORM**: SQLx (compile-time verified queries)

**Desktop Frontend:**
- **Framework**: React 19 + TypeScript
- **Build Tool**: Vite 7
- **Styling**: Tailwind CSS v4 (with Vite plugin)
- **UI Components**: shadcn/ui (New York style)
- **Icons**: Lucide React
- **Bridge**: Tauri v2 (React ↔ Rust)

See `docs/ARCHITECTURE.md` for full technical details.

---

## Backend (Rust Core)

### Code Organization

The core business logic lives in the `core/` directory, organized by domain:

- **`books/`**: Book domain with EPUB/PDF readers, format abstraction
- **`highlights/`**: CRUD operations, search, tagging, export
- **`datasources/`**: Import from Kindle, Apple Books, PDF annotations, etc.
- **`devices/`**: Device identification and management
- **`shared/`**: Database setup, config management, common utilities

### Architectural Patterns

**Layered Architecture:**
```
Presentation (CLI/TUI/GUI)
    ↓
Application Layer (Use Cases)
    ↓
Domain Layer (Entities, Services)
    ↓
Infrastructure (Repositories, DB)
```

**Repository Pattern:**
Each domain has a repository trait for data access abstraction:
```rust
#[async_trait]
pub trait HighlightRepository {
    async fn save(&self, highlight: &Highlight) -> Result<()>;
    async fn find_by_id(&self, id: i64) -> Result<Option<Highlight>>;
    async fn search(&self, query: &str) -> Result<Vec<Highlight>>;
}
```

### Code Style & Conventions

- **Error Handling**:
  - Use `anyhow::Result<T>` for application logic
  - Use `thiserror` for library errors with custom types

- **Async Patterns**:
  - Use `#[async_trait]` for trait methods returning futures
  - Tokio runtime for async execution

- **Database**:
  - SQLx with compile-time query verification
  - Migrations in `core/shared/migrations/`
  - Full-text search with SQLite FTS5

- **Serialization**:
  - `serde` for JSON/YAML serialization
  - Derive `Serialize`, `Deserialize` on data structures

- **Module Organization**:
  - Public API in `lib.rs`
  - Group related functionality in modules
  - Use `mod.rs` for module organization
  - Re-export public items at crate root

- **Naming Conventions**:
  - `snake_case` for functions, variables, modules
  - `PascalCase` for types, structs, enums, traits
  - `SCREAMING_SNAKE_CASE` for constants

- **Testing**:
  - Unit tests in same file with `#[cfg(test)]`
  - Integration tests in `tests/` directory
  - Use `cargo test -- --nocapture` to see println! output

### Database Schema

Core tables:
- `books`: Book metadata (title, author, ISBN, source)
- `highlights`: User highlights with content, notes, location
- `tags`: Tags for organization
- `highlight_tags`: Many-to-many junction table
- `highlights_fts`: Full-text search virtual table (FTS5)

See migration files in `core/shared/migrations/` for full schema.

---

## Frontend (Tauri Desktop App)

### Overview

The desktop app is located in `apps/atlas-tauri/` and uses:
- **React 19** for UI framework
- **TypeScript** for type safety
- **Vite 7** for fast development and building
- **Tailwind CSS v4** for styling (using the new `@tailwindcss/vite` plugin)
- **shadcn/ui** for pre-built, customizable components
- **Tauri v2** for native desktop capabilities

### Directory Structure

```
apps/atlas-tauri/
├── src/
│   ├── components/
│   │   └── ui/              # shadcn/ui components
│   ├── lib/
│   │   └── utils.ts         # Utility functions (cn, etc.)
│   ├── assets/              # Images, logos
│   ├── App.tsx              # Main application component
│   ├── main.tsx             # React entry point
│   └── index.css            # Global styles + Tailwind
│
├── src-tauri/               # Rust backend for Tauri
│   ├── src/
│   │   └── lib.rs           # Tauri commands
│   ├── Cargo.toml           # Rust dependencies
│   ├── tauri.conf.json      # Tauri configuration
│   └── icons/               # App icons
│
├── package.json             # Node dependencies
├── components.json          # shadcn/ui configuration
├── vite.config.ts           # Vite configuration
└── tsconfig.json            # TypeScript configuration
```

### Styling with Tailwind CSS v4

**Important**: This project uses Tailwind CSS v4 with the new Vite plugin (`@tailwindcss/vite`).

**Key differences from v3:**
- No `tailwind.config.js` file
- Configuration done via CSS variables in `src/index.css`
- Uses `@import "tailwindcss"` in CSS
- Vite plugin handles processing

**Example** (`src/index.css`):
```css
@import "tailwindcss";

@theme {
  --font-sans: 'Inter', sans-serif;
}
```

**Usage in components:**
```tsx
<div className="flex items-center gap-4 p-4 rounded-lg bg-background">
  <Button variant="default">Click me</Button>
</div>
```

### shadcn/ui Components

**Configuration** (`components.json`):
- Style: `new-york`
- Base color: `neutral`
- CSS variables: `true`
- Path aliases configured (`@/components`, `@/lib`)

**Adding new components:**
```bash
cd apps/atlas-tauri
npx shadcn@latest add button
npx shadcn@latest add card
npx shadcn@latest add dialog
```

Components are installed in `src/components/ui/` and can be customized.

**Using components:**
```tsx
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"

function MyComponent() {
  return (
    <Card>
      <Button variant="outline">Click me</Button>
    </Card>
  )
}
```

### Tauri Bridge (React ↔ Rust)

**Calling Rust from React:**

1. **Define command in Rust** (`src-tauri/src/lib.rs`):
```rust
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

2. **Call from React** (`src/App.tsx`):
```tsx
import { invoke } from "@tauri-apps/api/core"

async function greet() {
  const result = await invoke<string>("greet", { name: "World" })
  console.log(result) // "Hello, World!"
}
```

**Type Safety:**
Create TypeScript types that match your Rust types for better DX.

### Component Patterns

**Recommended patterns:**

1. **Composition over inheritance**
```tsx
// Good
<Card>
  <CardHeader>
    <CardTitle>Title</CardTitle>
  </CardHeader>
  <CardContent>Content</CardContent>
</Card>
```

2. **Use path aliases**
```tsx
// Good
import { Button } from "@/components/ui/button"
import { cn } from "@/lib/utils"

// Avoid
import { Button } from "../../components/ui/button"
```

3. **Utility-first styling with Tailwind**
```tsx
// Good
<div className="flex items-center gap-2 p-4">

// Avoid creating custom CSS classes unless necessary
```

4. **Type your props**
```tsx
interface BookCardProps {
  title: string
  author: string
  onSelect: (id: string) => void
}

export function BookCard({ title, author, onSelect }: BookCardProps) {
  // ...
}
```

### State Management

For now, use React's built-in state management:
- `useState` for local component state
- `useContext` for shared state
- `useReducer` for complex state logic

Future: Consider Zustand or Jotai when state becomes more complex.

### Folder Organization

Organize by feature when the app grows:
```
src/
├── features/
│   ├── highlights/
│   │   ├── components/
│   │   ├── hooks/
│   │   └── types.ts
│   ├── books/
│   └── search/
├── components/
│   └── ui/              # shadcn components
└── lib/
    └── utils.ts
```

### Performance Considerations

- Use `React.memo()` for expensive components
- Lazy load routes with `React.lazy()`
- Optimize re-renders with proper dependency arrays
- Debounce search inputs
- Virtual scroll for long lists (react-virtual)

---

## CLI Application

Located in `apps/cli/`, the CLI provides a command-line interface to Atlas.

**Common commands:**
```bash
# Import highlights
atlas import kindle ~/Documents/MyClippings.txt

# Search highlights
atlas search "quantum physics"

# Export highlights
atlas export --format markdown --output notes.md

# Review highlights (SRS)
atlas review

# Bookmarks - Read-it-later
atlas bookmarks add <url>              # Save URL as bookmark
atlas bookmarks list                   # List all bookmarks
atlas bookmarks fetch                  # Retry failed/pending
atlas bookmarks read <slug>            # Read bookmark content
atlas bookmarks remove <slug>           # Delete bookmark
atlas bookmarks tag <slug> add <tag>   # Add tag to bookmark
atlas bookmarks note <slug> "note"     # Add note to bookmark
```

See CLI README for full command reference.

---

## Development Workflow

### Starting Development

1. **Clone and setup:**
```bash
git clone <repo-url>
cd atlas
cargo build
```

2. **Run Tauri app in dev mode:**
```bash
cd apps/atlas-tauri
npm install
npm run dev
```

3. **Make changes:**
- Edit React components in `src/`
- Changes hot reload automatically
- Edit Rust in `src-tauri/src/` or `core/`
- Rust changes require restart

### Before Committing

```bash
# Format Rust code
cargo fmt

# Lint Rust code
cargo clippy -- -D warnings

# Run Rust tests
cargo test

# Type check TypeScript
cd apps/atlas-tauri
npm run build
```

### Common Tasks

**Add a new Tauri command:**
1. Add command in `src-tauri/src/lib.rs`
2. Register in `invoke_handler![]`
3. Call from React with `invoke()`

**Add new shadcn component:**
```bash
cd apps/atlas-tauri
npx shadcn@latest add <component-name>
```

**Add new Rust dependency:**
```bash
# Add to workspace root or specific package
cargo add <crate-name> -p <package-name>
```

**Database migration:**
1. Create SQL file in `core/shared/migrations/`
2. Name: `YYYYMMDD_description.sql`
3. Run migrations on app start

### Troubleshooting

**Tauri won't start:**
- Check Rust toolchain: `rustc --version`
- Rebuild: `cd src-tauri && cargo clean && cargo build`

**Vite/React issues:**
- Clear cache: `rm -rf node_modules .vite && npm install`
- Check port 1420 is available

**TypeScript errors:**
- Check path aliases in `tsconfig.json`
- Restart TypeScript server in IDE

---

## Resources

- **Architecture**: `docs/ARCHITECTURE.md` - Complete technical architecture
- **Tauri Docs**: https://tauri.app/
- **React Docs**: https://react.dev/
- **Tailwind CSS v4**: https://tailwindcss.com/
- **shadcn/ui**: https://ui.shadcn.com/
- **Rust Book**: https://doc.rust-lang.org/book/

---

*Last updated: 2025-01-14*

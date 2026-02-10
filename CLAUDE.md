# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

GBA (Geektine Bootcamp Agent) is a Rust-based CLI tool that wraps the Claude Agent SDK (`claude-agent-sdk-rs`), providing a modular framework for building AI-powered automation workflows. The project uses a workspace architecture with three main components:

- **gba-core**: Core execution engine wrapping Claude Agent SDK
- **gba-pm**: Prompt manager using minijinja for template rendering
- **gba-cli**: Command-line interface using clap

## Development Commands

### Building

```bash
# Build all workspace members
cargo build

# Build release version
cargo build --release

# Build specific crate
cargo build -p gba-core
cargo build -p gba-pm
cargo build -p gba-cli
```

### Testing

```bash
# Run all tests
cargo test

# Run tests for specific crate
cargo test -p gba-core

# Run specific test
cargo test test_name

# Run tests with output
cargo test -- --nocapture

# Run ignored tests
cargo test -- --ignored
```

### Linting and Formatting

```bash
# Format code (must run before committing)
cargo fmt

# Check formatting without modifying
cargo fmt -- --check

# Run clippy (must pass before committing)
cargo clippy -- -D warnings

# Run stricter clippy
cargo clippy -- -D warnings -W clippy::pedantic
```

### Running the CLI

```bash
# Show help
cargo run --bin gba -- --help

# Execute a task
cargo run --bin gba -- execute <task-name>

# List available prompts
cargo run --bin gba -- prompt list

# Render a prompt template
cargo run --bin gba -- prompt render <template-name>

# Render with context from JSON file
cargo run --bin gba -- prompt render <template-name> <context.json>

# Run with logging enabled
RUST_LOG=info cargo run --bin gba -- execute <task-name>
RUST_LOG=debug cargo run --bin gba -- execute <task-name>
```

## Architecture

### Workspace Structure

```
gba/
├── apps/
│   └── gba-cli/          # CLI application
│       ├── src/
│       │   ├── main.rs   # Entry point
│       │   ├── app.rs    # Application state
│       │   └── commands.rs # Command definitions
│       └── Cargo.toml
├── crates/
│   ├── gba-core/         # Core execution engine
│   │   ├── src/
│   │   │   ├── lib.rs    # Public API
│   │   │   ├── engine.rs # Engine implementation
│   │   │   └── error.rs  # Error types
│   │   └── Cargo.toml
│   └── gba-pm/           # Prompt manager
│       ├── src/
│       │   ├── lib.rs    # Public API
│       │   ├── manager.rs # Manager implementation
│       │   └── error.rs  # Error types
│       └── Cargo.toml
├── specs/
│   └── design.md         # Detailed design documentation
├── Cargo.toml            # Workspace configuration
└── rust-toolchain.toml   # Rust version pinning
```

### Component Responsibilities

**gba-core (Core Engine)**
- Wraps `claude-agent-sdk-rs` for Claude API interactions
- Manages task execution lifecycle
- Handles context and session state
- Provides async execution capabilities using tokio
- Defines core types: `Engine`, `Error`, `Result`

**gba-pm (Prompt Manager)**
- Loads and manages prompt templates
- Renders templates using minijinja template engine
- Supports dynamic context injection via JSON
- Provides template caching (planned)
- Defines core types: `PromptManager`, `Error`, `Result`

**gba-cli (CLI Application)**
- Parses command-line arguments using clap
- Coordinates between gba-core and gba-pm
- Formats output for users
- Manages application configuration
- Provides interactive user experience

### Data Flow

```
User Command
    ↓
CLI Parser (clap) → Parse & validate arguments
    ↓
App State → Initialize Engine & PromptManager
    ↓
PromptManager → Load & render template with context
    ↓
Engine → Execute task via Claude Agent SDK
    ↓
Claude API → Process request
    ↓
Engine → Handle response
    ↓
CLI → Format & display output
    ↓
User Output
```

## Key Dependencies

### Core Dependencies (Workspace-level)

- **tokio** (1.49): Async runtime with multi-threaded executor
- **claude-agent-sdk-rs** (0.6.3): Official Claude Agent SDK for Rust
- **minijinja** (2.9): Jinja2-compatible template engine
- **clap** (4.5): Command-line argument parser with derive macros
- **anyhow** (1.0): Application-level error handling
- **thiserror** (2.0): Library-level error type derivation
- **serde** (1.0): Serialization framework
- **tracing** (0.1): Structured logging and diagnostics

### Template Engine (minijinja)

The project uses minijinja instead of handlebars for template rendering because:
- Pure Rust implementation (no dependencies on C libraries)
- Jinja2-compatible syntax (familiar to Python developers)
- Better performance and smaller binary size
- Strong type safety with Rust integration

### Error Handling Strategy

- **Libraries (gba-core, gba-pm)**: Use `thiserror` for custom error enums
- **Application (gba-cli)**: Use `anyhow` for error context and propagation
- All public functions return `Result<T, Error>` or `Result<T>`
- Never use `unwrap()` or `expect()` in production code

## Development Workflow

### Before Committing

Always run these commands before committing:

```bash
cargo fmt
cargo clippy -- -D warnings
cargo test
cargo build
```

### Adding New Features

1. **Plan**: Review `specs/design.md` for architecture guidance
2. **Implement**: Follow the module structure and error handling patterns
3. **Test**: Write unit tests in the same file using `#[cfg(test)] mod tests`
4. **Document**: Add doc comments (`///`) for all public items
5. **Lint**: Run `cargo fmt` and `cargo clippy`
6. **Verify**: Run `cargo test` and `cargo build`

### Error Handling Pattern

```rust
// In library crates (gba-core, gba-pm)
use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Template not found: {0}")]
    TemplateNotFound(String),

    #[error("Rendering failed: {0}")]
    RenderError(#[from] minijinja::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

// In application crate (gba-cli)
use anyhow::{Context, Result};

pub async fn run(&self) -> Result<()> {
    let result = do_something()
        .context("Failed to do something")?;
    Ok(result)
}
```

### Logging Pattern

```rust
use tracing::{debug, info, warn, error};

pub fn process_task(&self, task: &str) -> Result<()> {
    info!("Processing task: {}", task);
    debug!("Task details: {:?}", task);

    match self.execute(task) {
        Ok(result) => {
            info!("Task completed successfully");
            Ok(result)
        }
        Err(e) => {
            error!("Task failed: {}", e);
            Err(e)
        }
    }
}
```

## Current Implementation Status

### Completed (Phase 1 - Basic Structure)

- ✅ Workspace structure with three crates
- ✅ Basic CLI command parsing (execute, prompt list/render)
- ✅ Core Engine skeleton with async support
- ✅ Prompt Manager with minijinja integration
- ✅ Error types for all crates
- ✅ Tracing/logging setup
- ✅ Workspace dependencies configuration

### In Progress / TODO

- ⏳ Claude Agent SDK integration in Engine
- ⏳ Template loading from filesystem
- ⏳ Template caching in PromptManager
- ⏳ Context management in Engine
- ⏳ Configuration file support (YAML)
- ⏳ Interactive mode for CLI
- ⏳ Comprehensive test coverage

## Important Notes

### Async Runtime

- All async code uses tokio runtime
- Main function is annotated with `#[tokio::main]`
- Engine methods are async: `pub async fn execute(&self) -> Result<()>`
- Use `tokio::spawn` for concurrent tasks

### Template Rendering

- Templates use Jinja2 syntax via minijinja
- Context is passed as `serde_json::Value`
- Templates can be added dynamically: `manager.add_template(name, source)`
- Rendering: `manager.render(template_name, &context)`

### CLI Design

- Uses clap's derive API for type-safe argument parsing
- Subcommands: `execute`, `prompt` (with `list` and `render` actions)
- All commands are async and return `anyhow::Result<()>`
- Logging is initialized in main.rs before command execution

### Code Organization

- Public API is exported from `lib.rs` in each crate
- Implementation details are in separate modules
- Error types are in dedicated `error.rs` files
- Follow Rust naming conventions: `snake_case` for functions, `PascalCase` for types

### Design Documentation

For detailed architecture, component design, and development roadmap, see `specs/design.md`. This document contains:
- High-level architecture diagrams
- Component responsibilities and interfaces
- Data flow diagrams
- Phase-by-phase development plan
- Technical design decisions

## Testing Strategy

- Unit tests in same file as implementation: `#[cfg(test)] mod tests`
- Integration tests in `tests/` directory (when added)
- Use descriptive test names: `test_should_render_template_with_context`
- Test error cases explicitly
- Mock external dependencies when necessary

## Troubleshooting

### Build Errors

If you encounter build errors:
1. Ensure Rust toolchain matches `rust-toolchain.toml` (currently 1.84.0)
2. Run `cargo clean` and rebuild
3. Check workspace dependencies are properly configured

### Clippy Warnings

The workspace enforces strict linting:
- `missing_docs`: All public items must have doc comments
- `missing_debug_implementations`: All types should derive or implement Debug
- `clippy::pedantic`: Additional style and correctness checks

### Logging Not Showing

Set the `RUST_LOG` environment variable:
```bash
RUST_LOG=debug cargo run --bin gba
RUST_LOG=gba_core=debug,gba_pm=info cargo run --bin gba
```

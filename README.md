# GBA - Geektine Bootcamp Agent

GBA (Geektine Bootcamp Agent) is a Rust-based CLI that wraps the Claude Agent SDK (`claude-agent-sdk-rs`), providing a modular framework for AI-powered automation workflows.

## Project Structure

This is a Cargo workspace:

| Path | Description |
|------|-------------|
| `crates/gba-core` | Core execution engine (Claude Agent SDK, async) |
| `crates/gba-pm` | Prompt manager (minijinja templates, YAML loading) |
| `apps/gba-cli` | Command-line interface (clap, ratatui) |
| `specs/` | Design and specification documents |

## Quick Start

```bash
# Build
cargo build

# Run the CLI
cargo run --bin gba -- --help

# Execute a task (placeholder)
cargo run --bin gba -- execute my-task

# List prompts
cargo run --bin gba -- prompt list

# Render a prompt with optional context JSON
cargo run --bin gba -- prompt render init
cargo run --bin gba -- prompt render init context.json
```

## Building and Development

```bash
# Build all workspace members
cargo build
cargo build --release

# Format code (run before committing)
cargo fmt

# Lint
cargo clippy -- -D warnings

# Run tests
cargo test

# Run with logging
RUST_LOG=info cargo run --bin gba
RUST_LOG=debug cargo run --bin gba
```

## Configuration

Configuration can be provided via:

- Environment variables (e.g. `CLAUDE_API_KEY`)
- Config file (e.g. `.gbarc` or `config.yml`) when supported by the CLI

See `specs/design.md` for the full configuration schema.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for development setup, code style, and the PR process.

## License

MIT

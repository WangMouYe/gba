# Contributing to GBA

Thank you for your interest in contributing to GBA (Geektine Bootcamp Agent).

## Development Setup

1. **Clone the repository**
   ```bash
   git clone https://github.com/geektine/gba.git
   cd gba
   ```

2. **Ensure Rust is installed**  
   The project uses the toolchain specified in `rust-toolchain.toml` (Rust nightly with `rustfmt` and `clippy`).

3. **Build and test**
   ```bash
   cargo build
   cargo test
   ```

## Before Submitting

Run these checks locally:

```bash
cargo fmt
cargo clippy -- -D warnings
cargo test
cargo build
```

## Code Style

- Follow standard Rust style; run `cargo fmt` before committing.
- All public items must have doc comments (`///`).
- Prefer `Result` and `?`; avoid `unwrap()`/`expect()` in library code.

## Pull Request Process

1. Create a branch from `master` or `main`.
2. Make your changes with clear commits.
3. Ensure CI passes (format, clippy, tests).
4. Open a PR with a short description and reference any issues.

## Project Structure

- `crates/gba-core` – Core execution engine
- `crates/gba-pm` – Prompt template manager
- `apps/gba-cli` – CLI application
- `specs/` – Design and specification documents

For detailed architecture, see `specs/design.md`.

# OmniVid Rust

An independent Rust-first implementation of OmniVid. The original Next.js application remains untouched as the behavioral and visual reference.

## First milestone

- Rust HTTP backend using Axum and Tokio.
- Health endpoint and structured request tracing.
- Imported 195-country catalogue and country-to-platform mapping.
- Framework-independent media domain model and search ranking foundation.
- CI checks for formatting, tests and Clippy.

This is a port foundation, not feature parity. Provider integrations, unified search/feed behavior, accounts, profiles, library, uploads, player and workspaces remain on the migration ledger. Missing features are not performance wins.

## Run

Install Rust stable, then run `cargo run`.

Open http://127.0.0.1:3000/api/health

Tests: `cargo test`
Production build: `cargo build --release`

See REFERENCE.md and BENCHMARKS.md for source pinning and comparison rules.

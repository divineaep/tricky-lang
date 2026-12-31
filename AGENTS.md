# Tricky (`tricky-lang`) — AI Agent Guide

Read `SKILL.md` and `tricky.toml` before making edits or running services.

## Project Overview
- **Language & runtime:** Tricky v4 (`tricky-lang`) — natural-English scripts backed by a Rust runtime (`tokio`, `axum`, `rusqlite`, `reqwest`, `serde`, `toml`, `tower-http`, `tracing`).
- **Key features:** Manifest-driven startup (`tricky.toml`), SHA-256 AST caching, SQLite WAL migrations, parameterized queries, sandbox mode, and `/healthz` + `/readyz` probes.

## Repository Layout
- `src/main.rs` — Rust CLI, HTTP server, middleware, and runtime
- `src/main.trk` — Default entrypoint script
- `examples/api.trk` & `examples/bot.trk` — Reference API and bot scripts
- `migrations/001_init.sql` — Initial SQLite schema (append new numbered SQL files for schema changes)
- `tests/smoke.trk` — Smoke test suite
- `tricky.toml` — Runtime manifest
- `SKILL.md` — Detailed skill/usage contract for agents
- `.github/workflows/ci.yml` — CI verification pipeline

## Build, Check & Test Gate
Run these checks before finishing any task:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo build --release
./target/release/tricky version
./target/release/tricky check src/main.trk
./target/release/tricky migrate
./target/release/tricky test

```

## Rules for Agents

1. Validate scripts with `tricky check` before running or serving them.
2. Never hardcode secrets or tokens; load them via environment variables referenced in `tricky.toml`.
3. Keep database access parameterized; do not rewrite applied migration files in `migrations/`.
4. Prefer `--sandbox` when executing untrusted `.trk` files.
5. Keep changes minimal, scoped to the request, and formatted with `cargo fmt`.

```

```

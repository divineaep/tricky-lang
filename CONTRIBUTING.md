# Contributing to Tricky (`tricky-lang`)

Thanks for your interest in contributing to Tricky. Small, well-tested pull requests are the easiest to review and merge.

## Development Setup
```bash
git clone https://github.com/divineaep/tricky-lang.git
cd tricky-lang
cargo build --release
```

## Before You Submit a PR
- Run `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`.
- Verify the release build with `cargo build --release`.
- Run `./target/release/tricky version`, `./target/release/tricky check src/main.trk`, `./target/release/tricky migrate`, and `./target/release/tricky test`.
- Do not commit `target/`, `.tricky/`, `data/*.db*`, or `.env`.

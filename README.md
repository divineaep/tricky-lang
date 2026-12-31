```markdown
<p align="center">
  <img src="assets/logo.png" alt="Tricky logo" width="128" />
</p>

<h1 align="center">Tricky</h1>

<p align="center">
  Natural-English scripts backed by a Rust runtime for APIs, bots, automation, and SQLite apps.
</p>

## Downloads & Releases

- **GitHub Releases:** [divineaep/tricky-lang/releases](https://github.com/divineaep/tricky-lang/releases) — grab prebuilt `v4.0.0` archives (`tar.gz` / `zip`) and checksums when attached.
- **Source Tarball (v4.0.0):** `https://github.com/divineaep/tricky-lang/archive/refs/tags/v4.0.0.tar.gz`
- **Source Zip (v4.0.0):** `https://github.com/divineaep/tricky-lang/archive/refs/tags/v4.0.0.zip`
- **Clone Repository:**
  ```bash
  git clone --branch v4.0.0 --depth 1 [https://github.com/divineaep/tricky-lang.git](https://github.com/divineaep/tricky-lang.git)
  cd tricky-lang

```

* **Local Installer / Scripts:** Check `installer/` in this repository for setup scripts alongside the `cargo build --release` binary.

## Why Tricky Exists

Most scripting languages are either fast to write and fragile in production, or safe in theory and heavy for small services. Tricky is built around practical failure modes:

* **Glue-script drift:** Shell scripts and ad-hoc bots often break silently when env vars, payloads, or schemas change. Tricky validates programs up front (`tricky check`) and uses manifest-driven startup (`tricky.toml`).
* **Repeated parse overhead:** Re-parsing scripts on every cold start wastes cycles. Tricky caches ASTs by SHA-256 hash.
* **Unsafe SQL & lock contention:** String-concatenated queries invite injection, and naive SQLite setups stall under concurrent reads/writes. Tricky uses parameterized queries and WAL-mode migrations.
* **Unbounded services:** Long-running handlers without timeouts, body limits, CORS rules, or health/readiness probes (`/healthz`, `/readyz`) fail noisily under load.

## Architecture at a Glance

* **Runtime:** Rust (`tokio`, `axum`, `rusqlite`, `reqwest`, `serde`, `toml`, `tower-http`, `tracing`)
* **Config:** `tricky.toml`
* **Storage:** SQLite with WAL migrations (`migrations/001_init.sql`)
* **Safety controls:** `--sandbox` mode, request timeouts, body size limits, CORS middleware

## Quick Start

```bash
# 1. Verify formatting & lints
cargo fmt --check
cargo clippy --all-targets -- -D warnings

# 2. Build release binary
cargo build --release

# 3. Check, migrate, and run smoke tests
./target/release/tricky version
./target/release/tricky check src/main.trk
./target/release/tricky migrate
./target/release/tricky test

```
## AI Agent Setup
```
1. Install `tricky` (`v4.0.0`) and confirm `./target/release/tricky version` works.
2. Point your coding agent at `AGENTS.md` and `SKILL.md` in this repository.
3. Paste this starter prompt:

> You are working in a Tricky (`tricky-lang` v4) project. Read `AGENTS.md` and `SKILL.md` first.
> Validate changes with `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
> `./target/release/tricky check src/main.trk`, and `./target/release/tricky test`.
> Do not modify `migrations/` history; add a new numbered SQL file if schema changes are needed.
```

## Project Layout

* `assets/logo.png` — Repository emblem
* `installer/` — Installer files
* `src/main.rs` — Rust CLI, HTTP server, middleware, and runtime
* `src/main.trk` — Entrypoint script
* `examples/api.trk` & `examples/bot.trk` — API and bot examples
* `migrations/001_init.sql` — Initial SQLite schema
* `tests/smoke.trk` — Smoke test suite
* `tricky.toml` — Runtime manifest
* `.github/workflows/ci.yml` — Formatting, clippy, release build, migrate, and test gate

## Contributing & License

See [CONTRIBUTING.md](CONTRIBUTING.md) for development guidelines. Licensed under [LICENSE](https://www.google.com/search?q=LICENSE).

Join Our [Discord Server](https://discord.gg/tricky) For Helps
```

```

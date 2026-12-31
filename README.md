# Tricky (`tricky-lang`) v4

Plain-English (`.trk`) programming language backed by an async Rust runtime (`tokio`, `axum`, `rusqlite`, `reqwest`, `tower-http`, `tracing`).

## Quick Start (Linux / macOS)

```bash
git clone https://github.com/divineaep/tricky-lang.git
cd tricky-lang
cargo build --release
./target/release/tricky version
./target/release/tricky check src/main.trk
./target/release/tricky migrate
./target/release/tricky test
DISCORD_TOKEN="your-token" ./target/release/tricky start
```

## Endpoints
- `GET /healthz` — liveness probe
- `GET /readyz` — SQLite readiness probe
- `GET /meta` — package metadata, AST hash, registered bot commands
- `POST /bot/dispatch` — command dispatch webhook
- `GET /db/notes`, `POST /db/notes` — parameterized SQLite CRUD

## Roadmap
- Live Discord Gateway WebSocket sharding (`twilight` or `serenity`)
- Multi-driver pooled database support (`sqlx` / PostgreSQL)
- Native Tauri/WebView2 and mobile FFI packaging pipelines

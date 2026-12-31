# Tricky (`tricky-lang`)

Tricky is a natural-English programming language (`.trk`) with a Rust runtime (`axum`, `tokio`, `rusqlite`, `reqwest`, `serde_json`) for building automation scripts, SQLite-backed databases, web servers and JSON APIs, Discord bot command loops, desktop HTML shells, and mobile FFI bridge exports.

## What You Can Build
- **CLI & Automation:** Variables, skills (functions), loops, conditionals, file I/O, and HTTP requests.
- **Databases:** Embedded SQLite persistence (`open database`, `run sql on`, `query sql on`).
- **Web Servers & APIs:** HTTP/JSON routes and HTML serving (`when web`, `serve web on port`).
- **Discord Bots:** Command handlers and gateway runner (`when bot command`, `start discord bot with token`).
- **PC & Mobile Bridges:** Desktop HTML shell export (`open app window`) and C/FFI bridge headers (`export mobile bridge`).

## Install via AI Agent (Recommended)

Copy and paste either prompt into your AI coding agent (Claude Code, Cursor, Codex, Gemini CLI, etc.):

```text
Setup Tricky Language & Skill From [https://github.com/divineaep/tricky-lang](https://github.com/divineaep/tricky-lang)

```

Or use the explicit verification prompt:

```text
Setup Tricky Language & Skill From [https://github.com/divineaep/tricky-lang](https://github.com/divineaep/tricky-lang) — clone the repo, install Rust prerequisites if missing (noting libssl-dev/pkg-config on Linux only if needed), run `cargo build --release`, verify `./target/release/tricky version` and `./target/release/tricky check examples/01_hello_and_skills.trk`, and install/activate `SKILL.md` as the Tricky skill.

```

### Installing `SKILL.md` Manually for Agents

* **Project-scoped agent skill:** Place `SKILL.md` in your repo's skill directory (for example, `.agents/skills/tricky-lang/SKILL.md` or `.claude/skills/tricky-lang/SKILL.md`, depending on your tool).
* **User-scoped agent skill:** Copy `SKILL.md` into your agent's global skills folder so it stays available across repositories.

## Install from Source (CLI)

### Prerequisites

* Rust toolchain (`rustup` and `cargo`)
* **Linux only (if a dependency pulls OpenSSL):** `libssl-dev` and `pkg-config` (e.g., `sudo apt update && sudo apt install -y libssl-dev pkg-config`)

### Linux / macOS

```bash
git clone [https://github.com/divineaep/tricky-lang.git](https://github.com/divineaep/tricky-lang.git)
cd tricky-lang
cargo build --release

```

### Windows (PowerShell / CMD)

```powershell
git clone [https://github.com/divineaep/tricky-lang.git](https://github.com/divineaep/tricky-lang.git)
cd tricky-lang
cargo build --release

```

## Quick Start

```bash
./target/release/tricky version
./target/release/tricky check examples/01_hello_and_skills.trk
./target/release/tricky run examples/01_hello_and_skills.trk
./target/release/tricky run examples/02_database_app.trk
./target/release/tricky run examples/03_web_server.trk

```

## Sandboxing

Pass `--sandbox` to restrict network access and filesystem writes while keeping database queries isolated:

```bash
./target/release/tricky run examples/03_web_server.trk --sandbox

```

## Notes & Limitations

* **Discord Gateway:** The built-in runner dispatches registered command handlers and a local test trigger; wire a dedicated gateway crate (such as `twilight` or `serenity`) for live production events.
* **SQL Queries:** Use parameterized queries before exposing `run sql on` or `query sql on` to untrusted input.
* **Desktop & Mobile:** `open app window` writes a standalone HTML shell for wrapping (e.g., Tauri or WebView2), and `export mobile bridge` generates C header stubs for Android/iOS integration.

Join Our [Discord Server](https://discord.gg/VSRQQmSDTu) And Contact `dvn.js` for any help .
```

```

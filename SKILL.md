---
name: tricky-lang
description: Build, check, migrate, test, and run natural-English (.trk) projects with the Tricky v4 Rust runtime.
---

# Tricky v4 Skill

Use the `tricky` binary from the repository root:

- `tricky version` — print runtime version.
- `tricky check [file.trk]` — compile, SHA-256 cache, and report diagnostics.
- `tricky migrate` — apply transactional SQLite WAL migrations from `migrations/`.
- `tricky test [tests_dir]` — validate `.trk` test suites.
- `tricky start` — run `package.entry` from `tricky.toml`.
- `tricky run <file.trk> [--sandbox]` — execute a script with optional capability sandboxing.

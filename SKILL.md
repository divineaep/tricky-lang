---
name: tricky-lang
description: Author, validate, execute, debug, and extend Tricky (.trk) natural-English programs using the Rust runtime (axum, tokio, rusqlite, reqwest, serde_json) across CLI automation, SQLite databases, web servers and JSON APIs, Discord bot command loops, desktop HTML shells, and mobile FFI bridge exports.
license: MIT
metadata:
  repository: https://github.com/divineaep/tricky-lang
  runtime: rust-v3
  file-extension: .trk
---

# Tricky (`tricky-lang`)

## Overview
Use this skill whenever a task involves writing, reviewing, debugging, checking, or running `.trk` scripts, or bootstrapping the **Tricky** Rust runtime from `https://github.com/divineaep/tricky-lang`. Tricky pairs readable English-like syntax with an async Rust host layer (`tokio`, `axum`, `rusqlite`, `reqwest`, `serde_json`) .

## Installation & Verification (Source-First)
Always prefer building from source via CLI rather than assuming prebuilt release binaries are attached:

```bash
git clone [https://github.com/divineaep/tricky-lang.git](https://github.com/divineaep/tricky-lang.git)
cd tricky-lang
cargo build --release

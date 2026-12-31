# Tricky (`.trk`)

Tricky is a natural-English programming language implemented in Rust with zero external runtime dependencies. It ships native release builds for Windows, macOS, and Linux, plus a Windows Setup Wizard via Inno Setup (`installer/TrickySetup.iss`) and automated GitHub Actions releases.

## Download & Install

### Option 1: Prebuilt Binaries (Recommended)
Go to the [Releases](https://github.com/divineaep/tricky-lang/releases) page and download the build for your operating system:

- **Linux (`x86_64`):** Download `tricky-linux-x64`
  ```
  chmod +x tricky-linux-x64
  sudo mv tricky-linux-x64 /usr/local/bin/tricky
  tricky version

```

* **macOS (`arm64`):** Download `tricky-macos-arm64`
```
chmod +x tricky-macos-arm64
sudo mv tricky-macos-arm64 /usr/local/bin/tricky
tricky version

```


* **Windows (`x64`):** Download `tricky-windows-x64.exe` (or build the Inno Setup wizard from `installer/TrickySetup.iss` using `tricky.exe` in `target\release\`) and add its folder to your `PATH`, or run it directly from Command Prompt / PowerShell:
```powershell
.\tricky-windows-x64.exe version

```

## How It Works

Tricky uses a Rust compilation and execution pipeline configured in `Cargo.toml` with stripped release optimizations:

1. **Source files (`.trk`):** Scripts are written in natural-English statements and saved with the `.trk` extension.
2. **CLI runner:** The `tricky` binary loads `.trk` files, validates/executes them, and exposes subcommands for running scripts, checking syntax, and starting an interactive session.
3. **Cross-platform CI:** Pushing a version tag (`v*`) triggers `.github/workflows/release.yml` to compile release binaries for `x86_64-unknown-linux-gnu`, `aarch64-apple-darwin`, and `x86_64-pc-windows-msvc` and attach them to the GitHub Release.

Common CLI commands:

```
tricky version
tricky run examples/demo.trk
tricky check examples/demo.trk
tricky interactive
tricky help

```

## Example Code

Check `examples/` in this repository for runnable samples. A typical `.trk` workflow looks like this:

```tricky
set name to "Tricky"
set count to 3

say "Welcome to " + name

repeat count times:
    say "Running build check"

```

Run it from the terminal:

```
tricky run examples/demo.trk

```

## Repository & Releases

* Source & issues: `https://github.com/divineaep/tricky-lang`
* Automated releases: Tagged with `v*` (for example, `v2.0.2`) via GitHub Actions.
EOF

```

```

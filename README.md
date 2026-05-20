# macOS App Architecture Inspector

[![macOS](https://img.shields.io/badge/platform-macOS-lightgrey)](https://www.apple.com/macos/)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange?logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

> Scan installed `.app` bundles and find Intel-only apps before Apple drops Rosetta support.

[Русская версия](README.ru.md)

## Why this tool exists

Apple is winding down Intel app support on Apple Silicon Macs:

- **Rosetta** remains available through **macOS 27**, but from **macOS 28** most Intel-only apps will stop working unless you replace them with **Universal** or **Apple Silicon** builds.
- [Apple Support — Using Intel-based apps on a Mac with Apple silicon](https://support.apple.com/en-by/102527)

Checking each app via **Get Info → Kind** is tedious. This CLI scans application folders, parses Mach-O headers, and prints a grouped colour report.

## What it detects

| Architecture | Meaning | Action |
|---|---|---|
| **Universal** | Intel + Apple Silicon (FAT / universal binary) | None |
| **Apple Silicon** | ARM64 only | None on Apple Silicon Macs |
| **Intel** | x86_64 only | Update or replace before macOS 28 |
| **Unknown** | Unrecognised Mach-O | Investigate manually |

## Scan modes

| Mode | Command | Scope |
|---|---|---|
| **Shallow** (default) | `mac-app-inspector` | Top-level `.app` in `/Applications` and `~/Applications` |
| **Deep** | `mac-app-inspector --deep` | Recursive scan + `/System/Applications` + `/Library/Applications` + iOS-on-Mac wrapper bundles (`WrappedBundle` / `Wrapper/`) |

Flags: `-d`, `--deep`, `--full` (same as deep), `-h`, `--help`.

## Requirements

- **macOS** 12+ (reads local `.app` bundles)
- **Rust** 1.70+ ([rustup](https://rustup.rs/))

**Runtime dependencies:** none — stdlib only, no external crates.

## Install & build

```bash
cargo build --release
```

Binary: `target/release/mac-app-inspector`

```bash
# optional: install to ~/.cargo/bin
cargo install --path .
```

## Usage

```bash
# default — quick scan of user Applications folders
./target/release/mac-app-inspector

# full scan — Utilities, system apps, iOS wrappers
./target/release/mac-app-inspector --deep

# help
./target/release/mac-app-inspector --help
```

During development:

```bash
cargo run --release
cargo run --release -- --deep
```

### Example output (shallow)

```
╔══════════════════════════════════════════════╗
║   macOS App Architecture Inspector  v0.3.0   ║
╚══════════════════════════════════════════════╝

Scanning /Applications and ~/Applications (top level) …
Tip: use --deep for Utilities, system apps, and iOS wrappers.

◆ Universal (Intel + Apple Silicon)  (21 apps)
──────────────────────────────────────────────────────
    1.  ◆  Safari          Universal
    ...

○ Intel only (x86_64)  (2 apps)
──────────────────────────────────────────────────────
    1.  ○  LegacyApp       Intel

══════════════════════════════════════════════════════
  Summary   34 apps analysed · 0 error(s) · 14.2ms
──────────────────────────────────────────────────────
  ◆ Universal       ████████████░░░░░░░░   21  (61%)
  ● Apple Silicon   ██████░░░░░░░░░░░░░░   11  (32%)
  ○ Intel           █░░░░░░░░░░░░░░░░░░░    2  ( 5%)
  ? Unknown         ░░░░░░░░░░░░░░░░░░░░    0  ( 0%)
══════════════════════════════════════════════════════
```

### Deep scan extras

- Shows **file path** under each app name
- Summary line: `N bundles found · M analysed · K error(s)`
- Resolves App Store / iOS-on-Mac wrappers (e.g. apps with `Wrapper/Inner.app` instead of `Contents/`)

Focus on the **Intel only** section — those apps need an update before a future macOS upgrade.

## Project structure

```
src/
├── main.rs           # entry: CLI → scan → report
├── cli/              # argument parsing
├── scan/             # shallow & deep scanners
├── bundle/           # .app resolution & analysis
├── macho/            # Mach-O / FAT header parser
├── models/           # Arch, AppInfo, ScanResult
├── report/           # terminal output
└── utils/            # ANSI colours, sorting
```

## How it works

1. Discovers `.app` bundles (shallow or recursive, depending on mode).
2. Resolves wrapper shells to the inner bundle when needed (`WrappedBundle` symlink or `Wrapper/*.app`).
3. Finds the main executable via `Info.plist` → `CFBundleExecutable` (fallback: first file in `Contents/MacOS`).
4. Reads the first 4 KB and parses Mach-O magic / FAT header / CPU type.
5. Groups results and prints a colour-coded summary with progress bars.

Read-only — no network, no system modifications.

## Limitations

- No custom scan paths via CLI yet (fixed directories per mode).
- Does not inspect plug-ins, extensions, or nested helpers inside standard bundles.
- Apps opened with **Open using Rosetta** still report as Universal if the binary is universal.
- Protected directories may appear in the **Scan errors** section.

## Tests

```bash
cargo test
```

## License

MIT — see [LICENSE](LICENSE).

## Contributing

Issues and PRs welcome. Ideas for future versions:

- Custom scan paths (`--path`)
- JSON / CSV export for MDM fleet audits

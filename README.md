# Log Lens

[![Rust build status](https://github.com/shalex88/log-lens/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/shalex88/log-lens/actions/workflows/ci.yml?query=branch%3Amain)

A Rust desktop viewer for large local logs on Windows and Linux. [Download the latest release](https://github.com/shalex88/log-lens/releases/latest) · [Changelog](CHANGELOG.md)

- **Windows x64** — Extract the ZIP and run `log-lens.exe`.
- **Linux x86-64** — Extract the tarball and run `./log-lens`. The build targets Ubuntu 24.04.

## Quick start

Open or drop a log into the window. To inspect copied text, click **Paste** or press **Ctrl+V** outside a text field. Log Lens keeps the pasted log in memory until you open another log or close the app. Use **Ctrl+S** to save it as a session.

- **Ctrl+F** searches text or regex. Select text first to search for it. **Esc** clears the selection and Find.
- **Filters** highlight, hide or invert matches. Save checked filters as reusable sets.
- **All**, **Matches** and **Context** control which lines you see.
- **Ctrl+B** bookmarks a line. Teal dots mark bookmarks beside the scrollbar.
- **Ctrl+S** saves a portable `.loglens` session with the full log, filters, bookmarks and current view. Reopen it without the original file.

## Build from source

Use Rust 1.95 or later. On Linux, install the Wayland, XKB and OpenGL development packages.

```sh
cargo build --locked --release
cargo test --locked
```

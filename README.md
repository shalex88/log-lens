# LogLens

[![Rust build status](https://github.com/shalex88/log-lens/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/shalex88/log-lens/actions/workflows/ci.yml?query=branch%3Amain)

A Rust desktop viewer for large local logs on Windows and Linux. [Download the latest release](https://github.com/shalex88/log-lens/releases/latest) · [Changelog](CHANGELOG.md)

- **Windows x64** — Extract the ZIP and run `log-lens.exe`.
- **Linux x86-64** — Extract the tarball and run `./log-lens`. The build targets Ubuntu 24.04.

On Ubuntu, put the executable where you want to keep it. In the empty viewer, click **Enable Pin to Dock** to create a launcher for that path. Right-click LogLens in the dock and select **Pin to Dock**.

## Quick start

Open or drop a log into the window. To inspect copied text, click **Paste** or press **Ctrl+V** outside a text field. LogLens keeps the pasted log in memory until you open another log or close the app. Use **Ctrl+S** to save it as a session.

- **Ctrl+F** searches text or regex. Select text first to search for it. **Esc** clears the selection and Find.
- **Filters** highlight, hide or invert matches. Save checked filters as reusable sets.
- **Saved sets** use the pencil to rename a set. Enable a set and click **Update** to save every checked filter in list order.
- **All**, **Matches** and **Context** control which lines you see.
- **Ctrl+B** bookmarks a line. Teal dots mark bookmarks beside the scrollbar.
- **Ctrl+S** saves a portable `.loglens` session with the full log, filters, bookmarks and current view. Reopen it without the original file.

## Build from source

Use Rust 1.95 or later. On Linux, install the Wayland, XKB and OpenGL development packages.

```sh
cargo build --locked --release
cargo test --locked
```

## Icon credit

The toolbar uses the unmodified Logs icon from [Ubuntu Yaru](https://github.com/ubuntu/yaru), © 2018 Sam Hewitt, licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).

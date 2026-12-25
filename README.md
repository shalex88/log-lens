# Log Lens

A desktop viewer for local text logs on Linux and Windows.

## Build and run

Install Rust 1.95 or newer. On Windows use a working Rust toolchain with its linker. On Linux install the Wayland, XKB and OpenGL development packages and a desktop file portal.

```sh
cargo build --locked
cargo run --locked
cargo test --locked
cargo build --locked --release
```

The executable is in `target/release` by default. The build matrix runs formatting, Clippy, tests and the release build on Linux and Windows.

## Using the viewer

Open a file with the picker, drop a single file onto the window or pass a path with `cargo run --locked -- test.log`. Add a text or regex rule in Filters, then choose All, Matches or Context. The first matching rule supplies the color. Hover over the row for the full list of matching rules. Save a named set to reuse it with other files.

Search covers the visible lines. Go to an original line number or select a bookmark to reveal a hidden line in All. The appearance selector offers Light, Dark and System. Themes, filter sets and bookmarks persist locally.

| Shortcut | Action |
| --- | --- |
| Ctrl+O | Open a file |
| Ctrl+F | Focus search |
| F3 / Shift+F3 | Next / previous occurrence |
| Ctrl+G | Focus the line number field |
| Ctrl+B | Toggle the selected line's bookmark |

## Verification

The first release was tested on Windows with Rust 1.101.0 and Ubuntu 26.04 under WSL with Rust 1.99.1. Both passed `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` (22 tests) and `cargo build --locked --release`. Both release binaries opened a desktop window with the local sample.

| Capability | Result on both platforms |
| --- | --- |
| Log viewing | 464 sample lines. The generated 1 GiB file reached line 10,000,000. Canceling a scan preserved the view. |
| Filtering | The case-insensitive error and fail rules yielded 16 distinct matches, including four overlaps. Two lines of context on each side gave 36 visible rows. |
| Navigation | Four error hits, with separate checks for wrapping, jumping to hidden lines, bookmark restoration and changed files. |

The sample kept its original SHA-256 hash. The large-file test measured 0.64 seconds to index and 91.3 MiB peak RSS on Linux, and 1.05 seconds and 139.8 MiB peak working set on Windows. These are single local runs of the release test harness with egui frames.

To repeat the acceptance checks, run the following from the project root. The first requires the supplied sample. The second creates a temporary 1 GiB log.

```sh
cargo test --release --locked --bin log-lens -- sample_log --ignored --nocapture
cargo test --release --locked --bin log-lens -- large_log --ignored --nocapture
```

## Development

The [OpenSpec change](openspec/changes/add-desktop-log-viewer/tasks.md) tracks the implementation increments. The optional local sample `test.log` is excluded from version control and packaging.

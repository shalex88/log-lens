# Log Lens

A desktop viewer for local text logs on Linux and Windows.

## Download

Get the latest 64-bit build from [GitHub Releases](https://github.com/shalex88/log-lens/releases/latest).

- **Windows** — Extract the ZIP and open `log-lens.exe`.
- **Linux** — Extract the `.tar.gz` archive and run `./log-lens` in the extracted directory. The build targets Ubuntu 24.04 and requires a graphical desktop with OpenGL and a file chooser portal.

To check the download, compare its SHA-256 hash against the matching filename in `SHA256SUMS`. Use `Get-FileHash <filename>` in PowerShell or `sha256sum <filename>` on Linux.

## Publishing a release

Update the version in `Cargo.toml` and `Cargo.lock`, commit the changes and push a matching tag such as `v1.0.0`. GitHub Actions publishes the two archives and checksums after both builds pass.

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

Open a file with the picker, drop a single file onto the window or pass a path with `cargo run --locked -- test.log`. Click **+ Add** in Filters to start a rule with the current **Find in view** text, **Regex** and **Match case** settings. Edit the pattern or enable Regex before choosing Apply, then switch between All, Matches and Context. Check **Hide matching lines** to exclude a pattern from every view, including surrounding context and search. Hiding takes priority over highlighting. Disable the rule to restore the lines. The first matching highlight rule supplies the full line background. Use the pencil or trash icon at the right end of a filter row to edit or remove it. Drag the dotted handle beside a rule to change its priority. The same colors appear beside the vertical scrollbar, including for offscreen lines. Hover over the row for the full list of matching rules. Save a named set to reuse it with other files.

Check **Invert match** to apply a filter to lines that lack the pattern. For example, an inverted `CPU` filter highlights lines without `CPU`. Also check **Hide matching lines** to keep only lines containing `CPU`. Inversion works with text and regex, respects Match case and appears as `NOT` in the filter list.

Under **Saved sets** at the bottom of the sidebar, enter a name and choose **Save** to include only checked filters. The filter and set lists scroll independently. Each member shows its set names on the right. Use the checkbox beside a set to toggle it alongside other filters. Re-enabling a set restores its individual selections. Clicking the set name loads that set alone.

After editing a set, use the **Update** icon to save its checked members in their current order or the **Reset** arrow to restore its last saved state. Both icons are gray when the set has no changes. Use the trash icon to delete the saved set. Use **Save** with a new name to include checked filters from across the list.

**Export** suggests a filename such as `Web-set.json` for the Web set. **Export all** writes all saved sets to one version 1 JSON file. Import validates each rule and asks before replacing existing names.

Drag across text in a log line and press **Ctrl+F** to search for that exact text. This switches to literal search and keeps Match case. Find in view searches for literal text by default. Enable **Regex** to search with a regular expression such as `status=5\d{2}`. Each line is searched independently. Hover over **Invalid regex** for details if the expression is incomplete. Find highlights every nonempty occurrence in the current view. Yellow highlights mark matches and orange marks the current hit. Ticks beside the scrollbar show matching rows throughout the view, including offscreen results. Teal dots beside the scrollbar mark bookmarked lines in the current view, including offscreen lines. Bookmarks outside the view stay in the Bookmarks menu. Select one to reveal it in All unless a hiding filter excludes it. The appearance selector offers Light, Dark and System. Themes and named filter sets persist locally. Bookmarks stay in memory until you save a session.

### Portable sessions

Choose **Save session…** or press **Ctrl+S** to create a single `.loglens` file. It contains a full copy of the log, including hidden lines, plus bookmarks, the applied filters and their referenced set definitions. The file also preserves the selected source line and the current **All**, **Matches** or **Context** view, including both Context counts.

Use **Open…**, drag the session into Log Lens, or pass its path on the command line. The original log is optional after saving. Set changes inside a session stay with that session. Save again to keep changes. Opening a raw log starts with no bookmarks.

| Shortcut | Action |
| --- | --- |
| Ctrl+O | Open a log or session |
| Ctrl+S | Save a portable session |
| Ctrl+C | Copy selected text to the system clipboard |
| Ctrl+F | Search selected log text, or focus Find in view if nothing is selected |
| F3 / Shift+F3 | Next / previous occurrence |
| Ctrl+G | Focus the line number field |
| Ctrl+B | Toggle the selected line's bookmark |

## Verification

The current build was tested on Windows with Rust 1.101.0 and Ubuntu 26.04 under WSL with Rust 1.99.1. Both passed `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` (60 tests) and `cargo build --locked --release`. Both release binaries opened a desktop window with the local sample.

| Capability | Result on both platforms |
| --- | --- |
| Log viewing | 464 sample lines. The generated 1 GiB file reached line 10,000,000. Canceling a scan preserved the view. |
| Filtering | The case-insensitive error and fail rules yielded 16 distinct matches, including four overlaps. Two lines of context on each side gave 36 visible rows. Hiding case-sensitive CPU matches left 453 of 464 lines. |
| Navigation | Four error hits, with separate checks for wrapping, jumping to hidden lines and restoring bookmarks from portable sessions. |

Both platforms saved and reopened the sample and a 1 GiB session. The sample kept its original SHA-256 hash. The large-file test measured 0.74 seconds to index and 92.7 MiB peak RSS on Linux, and 0.93 seconds and 142.2 MiB peak working set on Windows. These are single local runs of the release test harness with egui frames.

To repeat the acceptance checks, run the following from the project root. The first requires the supplied sample. The second creates a temporary 1 GiB log.

```sh
cargo test --release --locked --bin log-lens -- sample_log --ignored --nocapture
cargo test --release --locked --bin log-lens -- large_log --ignored --nocapture
```

## Development

OpenSpec tracks the [initial viewer](openspec/changes/archive/2026-12-25-add-desktop-log-viewer/tasks.md), [filter and search improvements](openspec/changes/archive/2026-12-25-improve-filter-and-search-workflow/tasks.md), [filter markers](openspec/changes/archive/2026-12-25-show-filter-scrollbar-markers/tasks.md), [search-to-filter copying](openspec/changes/archive/2026-12-25-prefill-filter-from-find/tasks.md), [hiding lines](openspec/changes/archive/2026-12-25-hide-matching-lines/tasks.md), [regex search](openspec/changes/archive/2026-12-25-regex-find-in-view/tasks.md), [finding selected text](openspec/changes/archive/2026-12-25-find-selected-text/tasks.md) and [copying selected text](openspec/changes/archive/2026-12-25-copy-selected-log-text/tasks.md). The optional local sample `test.log` is excluded from version control and packaging.

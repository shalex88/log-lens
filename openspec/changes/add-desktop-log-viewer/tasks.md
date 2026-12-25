# Tasks

## 1. Rust project and test inputs

- [x] 1.1 In the application workspace, use Superpowers to plan the approved change and initialize a Rust library and desktop binary. Document build and run commands and verify them with a Windows and Linux build matrix.
- [x] 1.2 Establish local, read-only checks against the supplied test.log. Verify 464 source lines and four case-insensitive error occurrences. Use synthetic fixtures for automated tests and keep the supplied log out of published artifacts.

## 2. File access and background work

- [x] 2.1 Write failing tests for empty files, UTF-8 BOM, invalid sequences, mixed endings, blank lines and unterminated text. Implement indexed reads and verify exact decoded lines and source numbers.
- [x] 2.2 Implement background indexing, progress, cancellation and revision checks. Test failed and canceled replacement loads, late results and detected file truncation.
- [x] 2.3 Build the desktop shell with file picker, drag and drop, virtualized rows and a fixed line gutter. Verify opening a Unicode path, navigating to the final row and scrolling across long lines.

## 3. Filtering

- [x] 3.1 Test and implement literal and regex matching, case sensitivity, enablement and rule priority. Verify that invalid edits preserve the last accepted results.
- [x] 3.2 Implement All, Matches and Context projections. Test clipped and overlapping ranges, empty results, disabled rules and source-to-visible row mapping.
- [x] 3.3 Connect the rule editor and view controls to cancellable scans. Verify that rapid edits publish only the latest results and that changing rule order updates color without duplicating rows.
- [x] 3.4 Implement versioned local filter sets with overwrite confirmation and validated loading. Test a restart, reuse on a second log and recovery from corrupt settings.

## 4. Navigation and appearance

- [x] 4.1 Implement visible-only search with occurrence counts, highlights, next and previous navigation and wrapping. Test multiple hits on a line and changes to the active view.
- [x] 4.2 Add source line jumps and bookmark controls. Test invalid jumps, hidden targets, ordered bookmarks and restoring bookmarks only for the same file version.
- [x] 4.3 Implement Light, Dark and System appearance with persisted preferences. Verify switching during a search, restarting, following desktop changes and readable filter accents in both palettes.
- [x] 4.4 Document keyboard shortcuts and test focus handling for opening, searching, jumping and bookmarking while a filter editor is active.

## 5. Cross-platform acceptance

- [x] 5.1 Open test.log on Linux and Windows and enable case-insensitive literal filters for error and fail in that order. Verify 16 distinct matches, four overlaps using the first color, 36 visible lines with two lines of context on each side and four error search hits. Verify the original file hash is unchanged.
- [x] 5.2 Generate a 1 GiB UTF-8 log with 10 million lines. On both platforms, record indexing time and peak memory, check responsiveness and cancellation during scans and verify direct navigation to line 10000000.
- [x] 5.3 Run cargo fmt --check, cargo clippy --all-targets -- -D warnings, cargo test and cargo build --release on both platforms. Launch both release builds and record the results against the three capability specs.

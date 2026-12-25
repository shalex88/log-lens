# Log Lens Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Track the steps in the OpenSpec tasks file.

**Goal:** Build an interactive desktop viewer for large local logs on Windows and Linux.

**Architecture:** A Rust library owns source offsets, filters, projections, search and local settings. The desktop binary submits cancellable jobs and paints only the visible rows. Keep file data local and preserve the previous successful view until a replacement succeeds.

**Tech Stack:** Rust 2024, eframe, egui, rfd, regex, BLAKE3, serde and tempfile.

**Spec:** [Design](../../../openspec/changes/add-desktop-log-viewer/design.md) and [tracked tasks](../../../openspec/changes/add-desktop-log-viewer/tasks.md).

## Global Constraints

- The desktop app SHALL open one local file at a time through a file picker or single-file drop.
- File contents SHALL remain local and read-only.
- The viewer SHALL support a 1 GiB UTF-8 log with 10 million lines on both platforms.
- The viewer SHALL offer Light, Dark and System appearance on Linux and Windows.

## Review Focus

- A final newline must not create a phantom row.
- An older worker result must not undo a canceled load.
- Reordering overlapping filters must preserve the count.
- A hidden search hit must advance to a visible occurrence.
- Replacing a file at the same path must not reapply its old bookmarks.

## Increments

Use the corresponding OpenSpec checkboxes as the ledger. For each behavior write the test, run it red, implement the smallest change and run the full Rust suite. Record evidence before marking the task done.

### 1. Build and sample

- [x] Create Cargo.toml, src/lib.rs, src/main.rs and a Linux and Windows Cargo matrix. Verify with cargo build and cargo test.
- [x] Check the supplied test.log locally for 464 lines and four case-insensitive error occurrences. Keep it out of version control and packaging.

### 2. File viewing

- [x] In src/log.rs, exercise Log::open and Log::line with empty input, mixed endings and malformed UTF-8. Assert the three rows of the BOM sample equal ["a", "", "b"]. Verify a trailing newline adds no row.
- [x] In src/worker.rs, test stale and canceled results with different revisions. Confirm a failed open preserves the old view and truncation invalidates the old index.
- [x] In src/app.rs, use native file selection and a virtualized log pane. Check last-row access, horizontal overflow and Unicode paths.

### 3. Filters and projections

- [x] In src/filter.rs, compile ordered rules and test literal escaping, case sensitivity, invalid edits and overlap precedence. Verify a match on lines 1 and 3 produces the range 1 through 5 with two lines of context.
- [x] Connect the rule editor to the worker. Test cancellation and rapid revisions.
- [x] In src/settings.rs, verify named set round trips and invalid data recovery before connecting the saved sets UI.

### 4. Navigation and themes

- [x] In src/search.rs, count visible occurrences and test both wrap directions. Verify two hits on one line, then hide that line and advance to the next visible hit.
- [x] Select source lines in src/app.rs and restore bookmarks using the path and content digest. Test invalid jumps and replacement at an unchanged path.
- [x] Persist theme selection. Test switching during an active search and keyboard shortcuts while editing a rule.

### 5. Acceptance

- [x] Run the sample check on both platforms. Verify 16 distinct matches, four overlaps and 36 context rows.
- [x] Exercise a generated 1 GiB file with 10 million lines. Record memory, timing, cancellation and final-row access.
- [x] Run formatting, Clippy, tests and release builds and launch the resulting binaries on both platforms.

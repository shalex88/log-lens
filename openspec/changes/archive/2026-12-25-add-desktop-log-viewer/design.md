# Design

## Context

The log-lens workspace contains the supplied test.log sample and has no application code yet. The project's `openspec/` directory holds this design and the three behavior contracts. See [the proposal](proposal.md) for the scope.

## Goals / Non-Goals

**Goals**

- Keep navigation responsive while the application indexes, filters and searches a large file.
- Share the same line, match and navigation semantics across both desktop platforms.
- Make the current view, active rules and original location visible at a glance.

**Non-Goals**

- A service, browser runtime or plugin system.
- Editing files or maintaining a live index of a growing source.

## Decisions

### Desktop interface

Use Rust with [eframe](https://docs.rs/eframe/latest/eframe/) and egui, a native file picker through [rfd](https://docs.rs/rfd/latest/rfd/) and a headless library for the analysis logic. A system webview would offer flexible typography but require a second frontend stack and a boundary for transferring log text. Separate platform toolkits would duplicate interaction logic.

The toolbar holds Open, the file name, the view selector and search. A collapsible sidebar contains the rule editor and saved sets. A fixed gutter shows source numbers and bookmark toggles beside a monospaced text pane. A status bar shows visible, matched and total lines, with progress and Cancel during scans. Use labeled controls and keyboard shortcuts for Open, Find, Next, Previous, Go to line and Bookmark. Keep color cues legible alongside text labels.

Expose Light, Dark and System in the toolbar. Apply the selected egui palette to the entire window, including dialogs, row selection and search highlights. Use filter colors as accents alongside rule text so arbitrary colors cannot obscure the log. Keep theme state independent of analysis jobs so changing appearance requires only a repaint. System follows the desktop setting when available and falls back to Light.

### File access and indexing

Use buffered reads on a worker to build a vector of 64-bit source offsets with an end sentinel. Compute a content digest in the same pass. Ten million offsets require about 76 MiB. Retrieve visible rows by offset and cache a bounded window of decoded text. Use [virtualized rows](https://docs.rs/egui/latest/egui/containers/scroll_area/struct.ScrollArea.html) with fixed line height and horizontal scrolling. Map large scroll positions to integer row indices to avoid precision loss at the end of a large log.

Keeping every line as a String would grow memory with file size. Memory mapping could reduce copies but complicates safe access to a file that another process can truncate. Buffered I/O also allows cancellation between chunks.

### Rules and view projection

Compile the active rules once per edit with the Rust [regex crate](https://docs.rs/regex/latest/regex/). Escape literal patterns and apply the same case handling to both modes. Report unsupported expressions in the editor. Store sorted source indices for matching lines and derive merged, clipped intervals for Context. Keep cumulative interval lengths for lookup by visible row. All uses direct indexing. This avoids copying text or expanding every context range into a separate list of rows.

Evaluate rule labels for visible rows from the same compiled rules. Maintain the current source selection across view changes when possible. A visible match count always refers to distinct source lines.

### Asynchronous work and search

Use a background worker with typed requests, progress events and a cancellation token. Give each job a file identity and revision of its inputs. Accept only the latest applicable result. Keep the last completed view usable during a replacement load or filter scan. A synchronous scan would block input and repainting.

Search the visible source ranges for non-overlapping literal occurrences. Keep per-line counts and cumulative totals for hit navigation. Resolve the selected occurrence on demand. This bounds memory by line count even for a frequent single-character query. Invalidate search results when the query or view changes.

### Local persistence

Save the theme preference, versioned named rule sets and bookmarks in the platform's per-user application data directory. Use a validated, atomic replacement for each update. Key bookmarks by canonical path and a BLAKE3 digest of the original bytes. File size and modification time alone could attach a bookmark to a different event after rotation. Store line numbers and identity metadata without log text.

## Risks / Trade-offs

- A file can change during a scan → Compare file identity, size and modification metadata before and after scans and on subsequent reads. Invalidate stale results when a change is detected.
- Dense matches and long lines can increase memory use → Keep only offsets, indices, counts and a bounded text cache. Measure peak memory and check that the final rows remain reachable on both platforms.
- A newer edit can overtake a running job → Test cancellation and out-of-order completion using controlled worker results.
- Linux file picker backends and rendering drivers vary → Test native file opening and rendering on a Linux desktop and on Windows before release.

## Migration Plan

Ship an initial desktop build for each platform. There is no prior application data to migrate. Removing the binaries leaves the original logs intact and preserves saved settings for a later reinstall.

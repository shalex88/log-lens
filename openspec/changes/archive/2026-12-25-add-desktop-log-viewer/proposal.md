# Proposal

## Why

When a failure spans thousands of log lines, a single search makes it hard to compare related events and see what led up to them. Log Lens will let someone narrow a large file to the lines they care about, inspect the surrounding events and return to the same investigation on Linux or Windows.

## What Changes

- Open a local text log from the desktop, browse it by original line number and jump directly to a line.
- Combine color-coded literal and regular expression filters. Show all lines, matching lines alone or matches with a configurable number of surrounding lines.
- Search within the current view, move between hits and bookmark important lines for later comparison.
- Save and reload named filter sets across sessions. Restore bookmarks for the same unchanged file.
- Choose Light, Dark or System appearance and retain that preference across sessions.
- Keep the first release focused on one file at a time. Live tailing, merging multiple logs, remote sources and format-specific parsers are outside this change.

## Capabilities

### New Capabilities

- `log-viewing` — Open, index and navigate a local text file while preserving source line numbers.
- `line-filtering` — Compose, preview and reuse colored filters and control how much context appears.
- `log-navigation` — Find text in the current view and revisit bookmarked source lines.

### Modified Capabilities

None. This is the first release.

## Impact

The existing log-lens workspace will host a Rust desktop application with a shared analysis engine and platform-specific builds. The application will read logs locally and store filter sets, theme preferences and bookmark metadata in the user's application data directory. The project's `openspec/` directory holds the specifications and change history.

# Changelog

## v1.1.0

- **Portable sessions** — Press Ctrl+S to save the full log, applied filters, referenced sets, bookmarks and selected line in one `.loglens` file. Reopen it without the original log. All, Matches and Context restore their settings, including both Context counts.
- **Bookmark storage** — Bookmarks now persist only in saved sessions. Opening a raw log starts with no bookmarks. Teal dots beside the scrollbar show bookmarked lines in the current view, including offscreen lines.
- **Inverted filters** — Invert a text or regex filter to highlight lines without a match. Combine it with Hide matching lines to keep only matches.
- **Filter sets** — Toggle sets independently, save only checked filters and see set names on member rows. Update saves changes and Reset restores the saved set. Single-set exports suggest `<name>-set.json`.
- **Sidebar** — Edit and Remove icons sit beside each filter. Saved sets stay at the bottom and scroll independently.

[Compare with v1.0.0](https://github.com/shalex88/log-lens/compare/v1.0.0...v1.1.0)

## v1.0.0

[Initial Windows and Linux release](https://github.com/shalex88/log-lens/releases/tag/v1.0.0).

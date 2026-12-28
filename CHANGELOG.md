# Changelog

## v1.3.0

- **Rename saved sets** — Click the pencil next to a set, type a new name and press Enter. The set keeps its filters and activation state. Press Esc to cancel.
- **Update a set** — Enable the set and click its save icon to replace its contents with every checked filter in list order. This includes standalone filters and filters from other enabled sets. The tooltip shows how many filters will be saved. Other saved sets keep their definitions.

[Compare with v1.2.5](https://github.com/shalex88/log-lens/compare/v1.2.5...v1.3.0)

## v1.2.5

- **Pin to Dock on Ubuntu** — Extract LogLens to a permanent location and run it. In the empty viewer, click **Enable Pin to Dock** to create a launcher, then right-click LogLens and choose **Pin to Dock**. If you already have a launcher, you can pin it directly.
- **Toolbar icon** — The Logs icon now appears beside the name and version on Linux and Windows. The original [Ubuntu Yaru](https://github.com/ubuntu/yaru) icon is © 2018 Sam Hewitt, licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).

[Compare with v1.2.4](https://github.com/shalex88/log-lens/compare/v1.2.4...v1.2.5)

## v1.2.4

- **Drag and drop on Ubuntu** — LogLens now uses XWayland when available so you can drop a single log or `.loglens` session onto the window. On Wayland-only desktops, use Open to choose a file.

[Compare with v1.2.3](https://github.com/shalex88/log-lens/compare/v1.2.3...v1.2.4)

## v1.2.3

- **LogLens** — The window title and toolbar now use the name LogLens. The toolbar shows the running version directly below the name. Your saved themes and filter sets carry over.

[Compare with v1.2.2](https://github.com/shalex88/log-lens/compare/v1.2.2...v1.2.3)

## v1.2.2

- **Clear Find with Esc** — Press Esc to clear selected log text and Find in view together. This cancels any pending search and removes highlights and scrollbar markers while keeping your current line, filters and search options. If a menu is open, Esc closes it first.

[Compare with v1.2.1](https://github.com/shalex88/log-lens/compare/v1.2.1...v1.2.2)

## v1.2.1

- **System theme on Ubuntu** — Log Lens now reads the GNOME appearance setting at startup. If Ubuntu is already in dark mode, System opens in Dark immediately and follows later desktop changes. Manual Light and Dark choices take priority.

[Compare with v1.2.0](https://github.com/shalex88/log-lens/compare/v1.2.0...v1.2.1)

## v1.2.0

- **Clipboard logs** — Click Paste or press Ctrl+V outside a text field to open copied text as a read-only log. Search, filter and bookmark lines as you would in a file. Pasting into Find or a filter editor still edits that field.
- **Portable sessions** — Press Ctrl+S to save the pasted log and your investigation in a `.loglens` file. You can reopen it after the clipboard changes.

[Compare with v1.1.0](https://github.com/shalex88/log-lens/compare/v1.1.0...v1.2.0)

## v1.1.0

- **Portable sessions** — Press Ctrl+S to save the full log, applied filters, referenced sets, bookmarks and selected line in one `.loglens` file. Reopen it without the original log. All, Matches and Context restore their settings, including both Context counts.
- **Bookmark storage** — Bookmarks now persist only in saved sessions. Opening a raw log starts with no bookmarks. Teal dots beside the scrollbar show bookmarked lines in the current view, including offscreen lines.
- **Inverted filters** — Invert a text or regex filter to highlight lines without a match. Combine it with Hide matching lines to keep only matches.
- **Filter sets** — Toggle sets independently, save only checked filters and see set names on member rows. Update saves changes and Reset restores the saved set. Single-set exports suggest `<name>-set.json`.
- **Sidebar** — Edit and Remove icons sit beside each filter. Saved sets stay at the bottom and scroll independently.

[Compare with v1.0.0](https://github.com/shalex88/log-lens/compare/v1.0.0...v1.1.0)

## v1.0.0

[Initial Windows and Linux release](https://github.com/shalex88/log-lens/releases/tag/v1.0.0).

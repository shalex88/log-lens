# Log navigation

## Purpose

Let people locate a specific event, compare distant lines and return to an investigation after restarting the app.

## ADDED Requirements

### Requirement: Search the current view
The viewer SHALL support literal substring search with optional case sensitivity. It SHALL highlight the current occurrence, report its position and the total occurrence count, and navigate forward and backward through visible lines. Search SHALL preserve the active filters and view mode.

#### Scenario: Search visible context
- **WHEN** the user searches for `retry` in Context and two occurrences are visible on one line while another is hidden
- **THEN** the result count is two and Next moves between the two visible occurrences
- **AND** moving past the last occurrence wraps to the first and reports the wrap

#### Scenario: Change the view
- **WHEN** a filter change hides the current hit
- **THEN** the search updates its count and selects the next visible hit or reports no matches

### Requirement: Jump to a source line
The viewer SHALL let users enter an original line number and select that line. If the target is hidden, it SHALL switch to All while keeping filter settings. Invalid targets SHALL leave the view and selection intact.

#### Scenario: Jump from Matches
- **WHEN** the user enters a valid source line number hidden by Matches
- **THEN** All opens at that line with the filters still enabled

#### Scenario: Out of range
- **WHEN** the user enters 0 or a number above the line count
- **THEN** the viewer identifies the valid range and preserves the current location

### Requirement: Bookmark lines
The viewer SHALL let users toggle a bookmark on a source line, list all bookmarks in source order and jump to any bookmark using the same visibility rules as a line jump. Bookmarks SHALL remain attached to their source lines across filter changes.

#### Scenario: Revisit a hidden bookmark
- **WHEN** the user bookmarks line 42, switches to Matches where line 42 is hidden and selects the bookmark
- **THEN** the viewer switches to All and selects line 42
- **AND** toggling the bookmark again removes it from the list

### Requirement: Restore bookmarks safely
The app SHALL store bookmarks locally and restore them only when the same file path and file contents match the saved version. It SHALL explain when saved bookmarks belong to a different version of that file.

#### Scenario: Reopen the same file
- **WHEN** the user restarts the app and opens the unchanged file
- **THEN** the saved bookmarks appear at their original line numbers

#### Scenario: Replace a log at the same path
- **WHEN** the user opens a file whose contents changed since the bookmarks were saved
- **THEN** the app explains that the log changed and leaves those bookmarks unapplied

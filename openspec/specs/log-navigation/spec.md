# Log navigation

## Purpose

Let people locate a specific event, compare distant lines and return to an investigation after restarting the app.

## Requirements

### Requirement: Search the current view
The viewer SHALL support literal substring search by default and optional regular expressions, both with a Match case setting. Regex searches SHALL use the filter syntax and count nonempty matches within individual lines. It SHALL highlight every occurrence in the current view, distinguish the current occurrence, report its position and the total occurrence count, and navigate forward and backward through visible lines. Search SHALL preserve the active filters and view mode.

#### Scenario: Search visible context
- **WHEN** the user searches for `retry` in Context and two occurrences are visible on one line while another is hidden
- **THEN** the result count is two and Next moves between the two visible occurrences
- **AND** moving past the last occurrence wraps to the first and reports the wrap

#### Scenario: Change the view
- **WHEN** a filter change hides the current hit
- **THEN** the search updates its count and selects the next visible hit or reports no matches

#### Scenario: Multiple matches in a colored line
- **WHEN** a visible filtered line contains multiple search hits
- **THEN** each hit is highlighted against the filter background and the selected hit is visually distinct

#### Scenario: Regex in a filtered view
- **WHEN** the user enables Regex and searches for `status=5[0-9]{2}`
- **THEN** visible occurrences such as `status=503` and `status=500` are highlighted, counted and navigable
- **AND** matching lines appear on the search track and excluded lines stay hidden

#### Scenario: Invalid expression
- **WHEN** an incomplete expression such as `[` is entered in Regex mode
- **THEN** the viewer shows an error and clears stale search results
- **AND** correcting the expression or switching to literal mode restarts the search

### Requirement: Jump to a source line
The viewer SHALL let users enter an original line number and select that line. If Matches or Context omits an otherwise visible target, it SHALL switch to All while keeping filter settings. An excluded target SHALL keep the current location and explain the exclusion. Invalid targets SHALL leave the view and selection intact.

#### Scenario: Jump from Matches
- **WHEN** the user enters a valid source line number hidden by Matches
- **THEN** All opens at that line with the filters still enabled

#### Scenario: Out of range
- **WHEN** the user enters 0 or a number above the line count
- **THEN** the viewer identifies the valid range and preserves the current location

#### Scenario: Jump to an excluded bookmark
- **WHEN** a user jumps to a source line or bookmark excluded by a hiding filter
- **THEN** the viewer explains that a filter hides the line and retains the current selection and view

### Requirement: Bookmark lines
The viewer SHALL let users toggle a bookmark on a source line, list all bookmarks in source order and jump to any bookmark using the same visibility rules as a line jump. Bookmarks SHALL remain attached to their source lines across filter changes.

#### Scenario: Revisit a hidden bookmark
- **WHEN** the user bookmarks line 42, switches to Matches where line 42 is hidden and selects the bookmark
- **THEN** the viewer switches to All and selects line 42
- **AND** toggling the bookmark again removes it from the list

### Requirement: Restore bookmarks safely
The viewer SHALL keep bookmarks in memory and persist them only in manually saved portable sessions. Opening a raw log SHALL start with no bookmarks. The viewer SHALL ignore legacy bookmark entries in settings and omit them from future writes.

#### Scenario: Reopen the same file
- **WHEN** a user bookmarks a line and reopens the raw file
- **THEN** no bookmarks are restored and the bookmark action has written no settings

#### Scenario: Replace a log at the same path
- **WHEN** a raw log is replaced at the same path
- **THEN** the viewer starts with no bookmarks for the replacement

#### Scenario: Reopen a session
- **WHEN** a user opens a saved portable session
- **THEN** the saved bookmarks apply to the embedded log at their original line numbers

### Requirement: Search positions beside the scrollbar
Find in view SHALL show the distribution of matching lines beside the vertical scrollbar, including offscreen rows. Markers SHALL use the displayed order in the current projection and distinguish the active hit. Clearing the query SHALL remove markers and highlights.

#### Scenario: Filtered positions
- **WHEN** a search matches the first and last rows of a filtered view
- **THEN** the markers appear at the top and bottom of the track regardless of the original line numbers

### Requirement: Find selected text
The viewer SHALL support dragging across text within one visible log line and visibly marking the selection. Ctrl+F SHALL copy the selected text into Find in view, use literal mode, retain Match case, focus the field and search the active view. Without selected log text, Ctrl+F SHALL focus the field with the existing query and options intact. Escape SHALL clear the log text selection and Find in view while preserving the current line, filters and search options.

#### Scenario: Use a selection as a query
- **WHEN** the user selects `[CPU.1]` in a line and presses Ctrl+F
- **THEN** the search field contains `[CPU.1]` and the viewer highlights its literal occurrences in the active view

#### Scenario: Reverse selection after horizontal scrolling
- **WHEN** the user drags from right to left across Unicode text on a horizontally scrolled line
- **THEN** Ctrl+F uses the selected characters in source order

#### Scenario: Clear the selection
- **WHEN** the user clicks a row without dragging or opens a different file
- **THEN** the previous selection is cleared and Ctrl+F retains the existing search text

#### Scenario: Clear Find after using a selection
- **WHEN** the user selects log text, presses Ctrl+F and then presses Escape
- **THEN** the Find field is empty, focus leaves the field and the selection, hit count, highlights and search markers disappear
- **AND** any pending search is canceled and cannot restore the results

#### Scenario: Clear a selection in the log pane
- **WHEN** the user presses Escape with selected log text and an existing query
- **THEN** both the selected text and query are cleared

#### Scenario: Dismiss an open popup
- **WHEN** the user presses Escape with a menu open
- **THEN** the menu closes and the existing query and selection remain

### Requirement: Copy selected log text
Ctrl+C SHALL copy the exact selected text from a log line to the system clipboard on Windows and Linux, preserving the selection and current search. When an editor has focus, its own text selection SHALL take precedence. With no selected text the shortcut SHALL leave the clipboard intact.

#### Scenario: Copy part of a line
- **WHEN** the user selects `[CPU.é]` within a line and presses Ctrl+C
- **THEN** pasting into another application yields only `[CPU.é]` and Ctrl+F can still use the selection

#### Scenario: Copy from a focused editor
- **WHEN** the user selects text in Find in view while a log selection exists and presses Ctrl+C
- **THEN** the copied text comes from the editor

### Requirement: Bookmark positions beside the scrollbar
The viewer SHALL mark bookmarked rows beside the vertical scrollbar in the current view, including offscreen rows. Bookmark markers SHALL remain distinguishable from filter and search markers in both themes.

#### Scenario: Overlapping markers
- **WHEN** a bookmarked row matches a filter and a search
- **THEN** all three markers appear at that row's position

#### Scenario: Change the view
- **WHEN** the user switches between All, Matches and Context or hides lines
- **THEN** markers follow the displayed rows and omit excluded bookmarks
- **AND** returning to a view that includes a bookmarked row restores its marker

#### Scenario: Remove a bookmark
- **WHEN** the user toggles a bookmark off
- **THEN** its marker disappears and the other markers remain

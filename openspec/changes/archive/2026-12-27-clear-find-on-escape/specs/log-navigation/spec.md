## MODIFIED Requirements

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

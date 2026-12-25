# Log navigation

## ADDED Requirements

### Requirement: Find selected text
The viewer SHALL support dragging across text within one visible log line and visibly marking the selection. Ctrl+F SHALL copy the selected text into Find in view, use literal mode, retain Match case, focus the field and search the active view. Without selected log text, Ctrl+F SHALL focus the field with the existing query and options intact.

#### Scenario: Use a selection as a query
- **WHEN** the user selects `[CPU.1]` in a line and presses Ctrl+F
- **THEN** the search field contains `[CPU.1]` and the viewer highlights its literal occurrences in the active view

#### Scenario: Reverse selection after horizontal scrolling
- **WHEN** the user drags from right to left across Unicode text on a horizontally scrolled line
- **THEN** Ctrl+F uses the selected characters in source order

#### Scenario: Clear the selection
- **WHEN** the user clicks a row without dragging or opens a different file
- **THEN** the previous selection is cleared and Ctrl+F retains the existing search text

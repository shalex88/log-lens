# Log navigation

## MODIFIED Requirements

### Requirement: Search the current view
The viewer SHALL support literal substring search with optional case sensitivity. It SHALL highlight every occurrence in the current view, distinguish the current occurrence, report its position and the total occurrence count, and navigate forward and backward through visible lines. Search SHALL preserve the active filters and view mode.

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

## ADDED Requirements

### Requirement: Search positions beside the scrollbar
Find in view SHALL show the distribution of matching lines beside the vertical scrollbar, including offscreen rows. Markers SHALL use the displayed order in the current projection and distinguish the active hit. Clearing the query SHALL remove markers and highlights.

#### Scenario: Filtered positions
- **WHEN** a search matches the first and last rows of a filtered view
- **THEN** the markers appear at the top and bottom of the track regardless of the original line numbers

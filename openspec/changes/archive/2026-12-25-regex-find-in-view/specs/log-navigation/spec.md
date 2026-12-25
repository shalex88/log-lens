# Log navigation

## MODIFIED Requirements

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

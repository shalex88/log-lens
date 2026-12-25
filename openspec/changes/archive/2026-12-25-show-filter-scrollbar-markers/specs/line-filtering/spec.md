# Line filtering

## ADDED Requirements

### Requirement: Filter positions beside the scrollbar
The viewer SHALL show enabled filter matches beside the vertical scrollbar, including offscreen lines. Markers SHALL use the current view's row positions and the first matching filter's color. The viewer SHALL keep search markers independently visible.

#### Scenario: Filtered distribution
- **WHEN** two enabled filters match distant lines in All, Matches or Context
- **THEN** each matching line is marked at its relative position in that view
- **AND** surrounding lines without a match have no filter marker

#### Scenario: Priority and visibility
- **WHEN** overlapping filters are reordered or disabled
- **THEN** marker colors follow the new priority and disabled rules contribute no markers

#### Scenario: Search and filters together
- **WHEN** the user searches for a term on a filtered line
- **THEN** the filter color and search hit both appear beside the scrollbar
- **AND** clearing the query removes only the search markers

# Spec Delta

## ADDED Requirements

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

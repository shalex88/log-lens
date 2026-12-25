# Log navigation

## MODIFIED Requirements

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

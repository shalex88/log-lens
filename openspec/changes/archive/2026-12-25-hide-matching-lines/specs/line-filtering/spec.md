# Line filtering

## MODIFIED Requirements

### Requirement: Identify matches
A line SHALL match if any enabled highlighting filter matches it and no enabled hiding filter matches it. The viewer SHALL paint the full width of each matching line with the first matching filter's background color in list order, keeping foreground text legible. It SHALL show the number of distinct matching lines and identify the matching rules by text as well as color.

#### Scenario: Overlapping filters
- **WHEN** two enabled rules match the same line
- **THEN** the line contributes one match and uses the first rule's color
- **AND** changing their order updates the color while preserving the match count

#### Scenario: Selected match
- **WHEN** a matching line is selected or hovered in either theme
- **THEN** its background remains the filter color and a separate indicator identifies selection

### Requirement: Switch views
The viewer SHALL offer All, Matches and Context modes. All SHALL show every non-excluded line, Matches only matching lines and Context each match with a configurable number of lines before and after it. Context SHALL default to two lines on each side, merge overlapping ranges and clip them to file boundaries. All modes SHALL preserve source order and numbering. With only hiding filters enabled the viewer SHALL use All.

#### Scenario: Overlapping context near the start
- **WHEN** lines 1 and 3 match in a ten-line file and the user selects Context with two lines on each side
- **THEN** the viewer shows lines 1 through 5 once each and marks only lines 1 and 3 as matches

#### Scenario: No active filters
- **WHEN** the last active filter is disabled
- **THEN** the viewer returns to All and shows every line without match markings

#### Scenario: No results
- **WHEN** enabled filters match no lines in Matches or Context
- **THEN** the viewer shows zero matches and offers a return to All

### Requirement: Reuse named filter sets
The viewer SHALL save, load and delete named sets locally across sessions. A set SHALL preserve rule order, patterns, modes, case settings, enabled states, hide settings and colors. Loading SHALL replace the active rules after validation. Overwriting a saved name SHALL require confirmation.

#### Scenario: Apply a set to another log
- **WHEN** the user saves a set, restarts the app and loads it on a different log
- **THEN** the restored rules run against the new log with their saved settings

#### Scenario: Damaged set
- **WHEN** the user loads an unreadable set or a set containing an invalid rule
- **THEN** the app reports the error and retains the current rules and results

## ADDED Requirements

### Requirement: Hide matching lines
Each filter SHALL offer a Hide matching lines option for literal and regex patterns. An enabled hiding filter SHALL exclude its matches from every view, including context, search, counts of highlighted matches and scrollbar markers. Hiding SHALL take precedence regardless of rule order. New and legacy filters SHALL default to highlighting.

#### Scenario: Exclude noisy lines
- **WHEN** a user enables a hiding filter for `debug` and a highlighting filter for `error`
- **THEN** a line containing both terms is excluded even if the highlighting rule is first
- **AND** disabling the hiding filter restores the line

#### Scenario: Context around a match
- **WHEN** a hidden line falls between two displayed lines in Context
- **THEN** the viewer omits it and preserves the original numbers of the surrounding lines

#### Scenario: Transfer a hiding rule
- **WHEN** a saved set containing a hiding rule is exported and imported
- **THEN** loading the set applies the same exclusions

# Line filtering

## MODIFIED Requirements

### Requirement: Compose filters
The viewer SHALL let users add, edit, enable, disable, reorder by dragging and remove filters. Each filter SHALL support a nonempty literal substring or regular expression, a case sensitivity setting and a color. New filters SHALL default to case-insensitive literal matching.

#### Scenario: Combine literal and regex filters
- **WHEN** the user enables a literal filter for `error` and a regex filter for `status=5[0-9]{2}`
- **THEN** both `ERROR retrying` and `status=503` match
- **AND** disabling the literal filter leaves only the status match

#### Scenario: Invalid edit
- **WHEN** a user enters an empty pattern or an invalid expression such as `[`
- **THEN** the editor identifies the problem and retains the last valid results

#### Scenario: Drag a filter to a new priority
- **WHEN** the user drags a filter between two other rules
- **THEN** an insertion indicator shows where the rule will land and dropping it moves that rule into the indicated position
- **AND** the other rules keep their relative order and a canceled drag leaves the order intact

### Requirement: Identify matches
A line SHALL match if any enabled filter matches it. The viewer SHALL paint the full width of each matching line with the first matching filter's background color in list order, keeping foreground text legible. It SHALL show the number of distinct matching lines and identify the matching rules by text as well as color.

#### Scenario: Overlapping filters
- **WHEN** two enabled rules match the same line
- **THEN** the line contributes one match and uses the first rule's color
- **AND** changing their order updates the color while preserving the match count

#### Scenario: Selected match
- **WHEN** a matching line is selected or hovered in either theme
- **THEN** its background remains the filter color and a separate indicator identifies selection

### Requirement: Reuse named filter sets
The viewer SHALL save, load and delete named sets locally across sessions. A set SHALL preserve rule order, patterns, modes, case settings, enabled states and colors. Loading SHALL replace the active rules after validation. Overwriting a saved name SHALL require confirmation.

#### Scenario: Apply a set to another log
- **WHEN** the user saves a set, restarts the app and loads it on a different log
- **THEN** the restored rules run against the new log with their saved settings

#### Scenario: Damaged set
- **WHEN** the user loads an unreadable set or a set containing an invalid rule
- **THEN** the app reports the error and retains the current rules and results

## ADDED Requirements

### Requirement: Exchange filter sets
The viewer SHALL export one named filter set or all saved sets to a versioned JSON file and import them from a chosen file. Import SHALL validate the entire file before saving, retain unrelated sets and ask before replacing conflicting names. Export SHALL include only names and filter definitions.

#### Scenario: Transfer sets between installations
- **WHEN** the user exports a set, imports it elsewhere and loads it
- **THEN** all patterns, colors, options, enabled states and rule order are restored

#### Scenario: Invalid or conflicting import
- **WHEN** a file contains an invalid rule or the user declines a replacement
- **THEN** the saved sets and active rules remain intact

# Line filtering

## Purpose

Help investigators isolate related events, compare their context and reuse the same rules across logs.

## ADDED Requirements

### Requirement: Compose filters
The viewer SHALL let users add, edit, enable, disable, reorder and remove filters. Each filter SHALL support a nonempty literal substring or regular expression, a case sensitivity setting and a color. New filters SHALL default to case-insensitive literal matching.

#### Scenario: Combine literal and regex filters
- **WHEN** the user enables a literal filter for `error` and a regex filter for `status=5[0-9]{2}`
- **THEN** both `ERROR retrying` and `status=503` match
- **AND** disabling the literal filter leaves only the status match

#### Scenario: Invalid edit
- **WHEN** a user enters an empty pattern or an invalid expression such as `[`
- **THEN** the editor identifies the problem and retains the last valid results

### Requirement: Identify matches
A line SHALL match if any enabled filter matches it. The viewer SHALL mark each matching line once using the first matching filter's color in list order. It SHALL show the number of distinct matching lines and identify the matching rules by text as well as color.

#### Scenario: Overlapping filters
- **WHEN** two enabled rules match the same line
- **THEN** the line contributes one match and uses the first rule's color
- **AND** changing their order updates the color while preserving the match count

### Requirement: Switch views
The viewer SHALL offer All, Matches and Context modes. All SHALL show every line, Matches only matching lines and Context each match with a configurable number of lines before and after it. Context SHALL default to two lines on each side, merge overlapping ranges and clip them to file boundaries. All modes SHALL preserve source order and numbering.

#### Scenario: Overlapping context near the start
- **WHEN** lines 1 and 3 match in a ten-line file and the user selects Context with two lines on each side
- **THEN** the viewer shows lines 1 through 5 once each and marks only lines 1 and 3 as matches

#### Scenario: No active filters
- **WHEN** the last active filter is disabled
- **THEN** the viewer returns to All and shows every line without match markings

#### Scenario: No results
- **WHEN** enabled filters match no lines in Matches or Context
- **THEN** the viewer shows zero matches and offers a return to All

### Requirement: Keep filtering responsive
The viewer SHALL indicate progress on long scans and let the user cancel them. Only results for the current file and latest accepted filter settings SHALL become active. Cancellation SHALL restore the last completed settings and results.

#### Scenario: Rapid edits
- **WHEN** the user changes a filter while a previous scan is running
- **THEN** the previous scan cannot overwrite the newer results even if it finishes last

### Requirement: Reuse named filter sets
The viewer SHALL save, load and delete named sets locally across sessions. A set SHALL preserve rule order, patterns, modes, case settings, enabled states and colors. Loading SHALL replace the active rules after validation. Overwriting a saved name SHALL require confirmation.

#### Scenario: Apply a set to another log
- **WHEN** the user saves a set, restarts the app and loads it on a different log
- **THEN** the restored rules run against the new log with their saved settings

#### Scenario: Damaged set
- **WHEN** the user loads an unreadable set or a set containing an invalid rule
- **THEN** the app reports the error and retains the current rules and results

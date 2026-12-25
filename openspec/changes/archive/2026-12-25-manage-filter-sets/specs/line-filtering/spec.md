# Spec Delta

## MODIFIED Requirements

### Requirement: Reuse named filter sets
The viewer SHALL save, load and delete named sets locally. Saving SHALL include only checked filters in their current order and preserve their options and colors. The viewer SHALL show set names on member rows and provide a checkbox per saved set. Selecting the name SHALL load that set alone. Replacing a saved name SHALL require explicit confirmation.

#### Scenario: Apply a set to another log
- **WHEN** the user saves a set, restarts the app and loads it on a different log
- **THEN** the restored rules run against the new log with their saved settings

#### Scenario: Damaged set
- **WHEN** the user loads an unreadable set or a set containing an invalid rule
- **THEN** the app reports the error and retains the current rules and results

#### Scenario: Save a selection
- **WHEN** the user saves a named set with checked and unchecked filters
- **THEN** only checked filters become members and show the new name
- **AND** Save is unavailable when no filter is checked

#### Scenario: Toggle a set
- **WHEN** the user checks a saved set
- **THEN** its filters become available alongside other sets and standalone filters
- **AND** unchecking it suspends its members while preserving their individual choices for reactivation
- **AND** shared filters remain eligible through other enabled sets

#### Scenario: Update a set
- **WHEN** the user applies an edit to a member
- **THEN** the viewer offers Update for that set without changing the stored definition
- **AND** choosing Update saves only its checked members in their current order

#### Scenario: Cancel a scan
- **WHEN** a user cancels filtering after changing set activation or membership
- **THEN** the last completed filters, set labels and checkbox states return

### Requirement: Exchange filter sets
The viewer SHALL export one named filter set or all saved sets to a versioned JSON file and import them from a chosen file. Import SHALL validate the entire file before saving, retain unrelated sets and ask before replacing conflicting names. Export SHALL include only names and filter definitions. A single set export SHALL suggest the set name followed by `-set.json`, replacing characters invalid in filenames with underscores.

#### Scenario: Transfer sets between installations
- **WHEN** the user exports a set, imports it elsewhere and loads it
- **THEN** all patterns, colors, options, enabled states and rule order are restored

#### Scenario: Invalid or conflicting import
- **WHEN** a file contains an invalid rule or the user declines a replacement
- **THEN** the saved sets and active rules remain intact

#### Scenario: Default export filename
- **WHEN** the user exports the set named Web
- **THEN** the save dialog proposes `Web-set.json`

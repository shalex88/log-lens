## MODIFIED Requirements

### Requirement: Reuse named filter sets
The viewer SHALL save, load, rename and delete named sets locally. Saving SHALL include only checked filters in their current order and preserve their options and colors. The viewer SHALL align set names at the right edge of each member’s details row and provide a checkbox per saved set. Selecting the name SHALL load that set alone. Replacing a saved name SHALL require explicit confirmation.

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

#### Scenario: Rename a set
- **WHEN** the user clicks the pencil beside a saved set and enters a unique name
- **THEN** the viewer updates the name and all membership labels while preserving the saved rules, active filters and set activation
- **AND** the change applies only to the current session or local collection

#### Scenario: Reject an invalid name
- **WHEN** the user enters a blank name or a name already used by another set
- **THEN** the viewer keeps the original sets and allows a correction or cancellation

#### Scenario: Update a set
- **WHEN** the checked filters differ from an enabled saved set, including when a new standalone filter is checked
- **THEN** the viewer enables the Update icon for that set without changing the stored definition
- **AND** choosing Update saves all checked filters in their current order, including filters shared with other active sets
- **AND** the other saved definitions are preserved and Update is unavailable when there are no checked filters or filtering is pending

#### Scenario: Cancel a scan
- **WHEN** a user cancels filtering after changing set activation or membership
- **THEN** the last completed filters, set labels and checkbox states return

#### Scenario: Scan membership
- **WHEN** rows have different pattern options or set names
- **THEN** the membership labels share the right edge and long names truncate within the available space

#### Scenario: Keep saved sets in reach
- **WHEN** the user adds filters or resizes the window
- **THEN** the entire Saved sets section stays anchored to the bottom of the sidebar
- **AND** overflowing filters and saved sets can be scrolled independently

#### Scenario: Set actions
- **WHEN** a saved set is listed
- **THEN** the row always displays an Update icon and the same trash icon as filter rows
- **AND** the Update icon is gray and inactive without a saveable change
- **AND** clicking the trash icon deletes the saved set

#### Scenario: Reset a set
- **WHEN** the user chooses Reset for a changed set
- **THEN** its saved members, order, settings and checkboxes are restored without writing to disk
- **AND** other sets and standalone filters retain their edits
- **AND** Reset becomes inactive until the set changes again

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

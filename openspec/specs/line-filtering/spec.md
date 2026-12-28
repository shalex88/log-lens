# Line filtering

## Purpose

Help investigators isolate related events, compare their context and reuse the same rules across logs.

## Requirements

### Requirement: Compose filters
Users SHALL be able to add, edit, enable, disable, drag to reorder and remove filters. Each row SHALL show right-aligned Edit and Remove icons with tooltips beside its pattern. Filters SHALL support nonempty literal text or regex, case sensitivity and color. New filters SHALL default to literal matching. + Add SHALL copy the Find in view text, even when empty, and the Regex and Match case settings into the draft.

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

#### Scenario: Reuse a search
- **WHEN** the user enters `CPU` in Find in view, enables Match case and clicks + Add
- **THEN** the new filter editor shows `CPU` with Match case enabled and Regex disabled
- **AND** editing or canceling the draft leaves the search unchanged

#### Scenario: Empty search
- **WHEN** the user clears Find in view and clicks + Add
- **THEN** the new filter starts with an empty pattern and the same Match case selection as Find in view

#### Scenario: Reuse a regex search
- **WHEN** the user clicks + Add with Regex enabled in Find in view
- **THEN** the draft preserves the expression and both search options

#### Scenario: Inline actions
- **WHEN** the user views a filter with a long pattern in the narrow sidebar
- **THEN** the pattern truncates and both action icons remain aligned on the right of its row
- **AND** clicking the pencil opens the editor and clicking the trash icon removes that filter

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

### Requirement: Keep filtering responsive
The viewer SHALL indicate progress on long scans and let the user cancel them. Only results for the current file and latest accepted filter settings SHALL become active. Cancellation SHALL restore the last completed settings and results.

#### Scenario: Rapid edits
- **WHEN** the user changes a filter while a previous scan is running
- **THEN** the previous scan cannot overwrite the newer results even if it finishes last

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

### Requirement: Invert an individual filter
The viewer SHALL offer Invert match for each filter. When enabled, a rule SHALL match lines where its literal or regular expression pattern is absent, respecting Match case. The viewer SHALL indicate inversion in the filter list and matching row tooltips. New filters and saved filters without the option SHALL default to ordinary matching. Saved and transferred sets SHALL preserve the option.

#### Scenario: Highlight lines without a word
- **WHEN** the user inverts a case-insensitive highlighting filter for `CPU`
- **THEN** lines containing neither `CPU` nor a case variant receive its highlight and scrollbar marker

#### Scenario: Keep only lines matching a regex
- **WHEN** a user enables both Invert match and Hide matching lines on a case-sensitive regex
- **THEN** only lines matching that expression remain eligible for display and search

#### Scenario: Reuse an inverted filter
- **WHEN** a user exports, imports and loads an inverted filter
- **THEN** the filter retains its inverted behavior and action

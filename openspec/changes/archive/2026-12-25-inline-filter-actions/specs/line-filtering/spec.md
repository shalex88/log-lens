# Spec Delta

## MODIFIED Requirements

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

# Spec Delta

## ADDED Requirements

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

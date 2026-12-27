## MODIFIED Requirements

### Requirement: Theme selection
The viewer SHALL offer Light, Dark and System appearance on Linux and Windows. It SHALL remember the selection across restarts. System SHALL follow the desktop preference when available and otherwise use Light. Theme changes SHALL preserve the current view, selection, filters and search.

#### Scenario: Switch themes during an investigation
- **WHEN** the user switches from Light to Dark while viewing a filtered log with a selected search result
- **THEN** the controls, log pane and dialogs use the dark palette immediately
- **AND** the selected line, match colors, readable text and search position are preserved

#### Scenario: Restore the preference
- **WHEN** the user selects Light or Dark and restarts the viewer
- **THEN** the chosen theme is active before opening a file

#### Scenario: Follow the desktop
- **WHEN** the user selects System and the desktop reports a change in appearance
- **THEN** the viewer adopts the reported theme

#### Scenario: Follow GNOME on Linux
- **WHEN** the window backend supplies no theme and GNOME reports `prefer-dark` at startup or during use
- **THEN** System displays Dark
- **AND** System returns to Light when GNOME reports `default` or `prefer-light`

#### Scenario: Start with an unchanged desktop preference
- **WHEN** Log Lens starts in System mode on Ubuntu with dark appearance already selected
- **AND** the GNOME monitor has yet to report a change
- **THEN** the viewer reads the current preference and displays Dark without requiring a desktop change

#### Scenario: Respect a manual choice
- **WHEN** the desktop changes appearance on Linux or Windows while Light or Dark is selected
- **THEN** the viewer retains the selected appearance until the user chooses System

## MODIFIED Requirements

### Requirement: Application name and version
The viewer SHALL use LogLens as its window title and toolbar name. The toolbar SHALL show the running package version directly below the name and the Yaru Logs icon to the left of both labels.

#### Scenario: Identify the running build
- **WHEN** the viewer opens on Linux or Windows at the minimum window size
- **THEN** the icon, name and version are visible together and the toolbar controls fit beside them

#### Scenario: Keep existing preferences
- **WHEN** a user upgrades from a build with the previous display name
- **THEN** the viewer loads the existing theme and saved filter sets

#### Scenario: Use either appearance
- **WHEN** the user switches between Light and Dark
- **THEN** the toolbar displays the same full-color icon without requiring a desktop icon theme

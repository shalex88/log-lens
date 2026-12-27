## ADDED Requirements

### Requirement: Application name and version
The viewer SHALL use LogLens as its window title and toolbar name. The toolbar SHALL show the running package version directly below the name.

#### Scenario: Identify the running build
- **WHEN** the viewer opens on Linux or Windows at the minimum window size
- **THEN** the name and version are visible together and the toolbar controls fit beside them

#### Scenario: Keep existing preferences
- **WHEN** a user upgrades from a build with the previous display name
- **THEN** the viewer loads the existing theme and saved filter sets

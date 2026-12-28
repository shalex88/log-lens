## ADDED Requirements

### Requirement: Enable Pin to Dock
The Linux viewer SHALL offer to create a per-user desktop launcher when the empty viewer opens without one. The launcher SHALL identify LogLens and start the running executable. The viewer SHALL leave the final pinning action to the user.

#### Scenario: Register on Ubuntu
- **WHEN** a user selects Enable Pin to Dock
- **THEN** the viewer creates LogLens.desktop in the user's applications directory and explains how to pin it
- **AND** paths containing spaces and Unicode characters launch correctly

#### Scenario: Preserve an existing launcher
- **WHEN** the user already has a LogLens desktop entry or another process creates it during setup
- **THEN** the viewer preserves the existing file

#### Scenario: Retry after an error
- **WHEN** the launcher cannot be written
- **THEN** the viewer reports the failure and lets the user retry

#### Scenario: Start on Windows
- **WHEN** the user opens the viewer on Windows
- **THEN** the Linux launcher option is absent

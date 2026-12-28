## MODIFIED Requirements

### Requirement: Open a local file
The desktop app SHALL open one local file at a time through a file picker or single-file drop. It SHALL display the file name, source line numbers starting at 1 and the total line count after indexing. File contents SHALL remain local and read-only.

#### Scenario: Open a file on either platform
- **WHEN** the user opens a readable log with spaces and Unicode characters in its path on Linux or Windows
- **THEN** the viewer shows its first line and identifies the file without modifying it

#### Scenario: Unreadable replacement
- **WHEN** the user opens a missing or unreadable file while viewing another log
- **THEN** the app explains the failure and preserves the previous view

#### Scenario: Drop a file on Ubuntu
- **WHEN** a user drops a single local log from the file manager onto LogLens in an Ubuntu Wayland session with XWayland available
- **THEN** the viewer opens the file and shows its name and contents

#### Scenario: Start with only Wayland available
- **WHEN** a Linux desktop has no accessible X11 display
- **THEN** the viewer can start with native Wayland and open a file with the picker

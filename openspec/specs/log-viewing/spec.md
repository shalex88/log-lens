# Log viewing

## Purpose

Let people inspect large local text logs on Linux and Windows while retaining the original line numbers.

## Requirements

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

### Requirement: Decode text consistently
The viewer SHALL interpret UTF-8 with an optional initial byte order mark, replace malformed sequences with U+FFFD and recognize LF and CRLF endings. It SHALL retain empty lines and the final unterminated line. A final terminator SHALL add no extra line.

#### Scenario: Mixed endings
- **WHEN** the input contains a UTF-8 byte order mark followed by `a\r\n\nb`
- **THEN** lines 1 through 3 contain `a`, an empty string and `b` respectively

#### Scenario: Empty file
- **WHEN** the user opens a zero-byte file
- **THEN** the viewer shows zero lines and an empty-file message

### Requirement: Browse large logs
The viewer SHALL support a 1 GiB UTF-8 log with 10 million lines on both platforms. Indexing SHALL report progress, allow cancellation and keep the window responsive. The user SHALL be able to scroll vertically and horizontally to inspect complete lines.

#### Scenario: Jump to the end of a large file
- **WHEN** the reference log finishes indexing and the user jumps to line 10000000
- **THEN** the final line is visible with its original number and complete text available by horizontal scrolling

#### Scenario: Cancel a load
- **WHEN** the user cancels indexing a replacement file
- **THEN** the previous view remains available and late results from the canceled load cannot replace it

### Requirement: Handle source changes
The viewer SHALL treat each open as a fixed version of the file. On detecting a change during indexing or reading, it SHALL flag the version as stale, stop using its offsets and offer a fresh open.

#### Scenario: File is truncated
- **WHEN** the file is truncated and the viewer detects the change while reading a line
- **THEN** it reports that the file changed and offers to reopen it without displaying a line under an obsolete number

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
- **WHEN** LogLens starts in System mode on Ubuntu with dark appearance already selected
- **AND** the GNOME monitor has yet to report a change
- **THEN** the viewer reads the current preference and displays Dark without requiring a desktop change

#### Scenario: Respect a manual choice
- **WHEN** the desktop changes appearance on Linux or Windows while Light or Dark is selected
- **THEN** the viewer retains the selected appearance until the user chooses System

### Requirement: Open clipboard text
On Linux and Windows the viewer SHALL open a read-only snapshot of clipboard text through Paste or Ctrl+V outside a focused editor. It SHALL identify the source as Clipboard and apply the same indexing, decoding, navigation, filtering, search, selection and bookmark behavior as a local log.

#### Scenario: Paste a log
- **WHEN** the user pastes `a\r\n\nb` into the viewer
- **THEN** the viewer shows three numbered lines including the blank second line
- **AND** later clipboard changes leave the log intact

#### Scenario: Paste into an editor
- **WHEN** the user presses Ctrl+V in Find or a filter editor
- **THEN** the editor receives the text and the current log remains open

#### Scenario: Unavailable text or canceled load
- **WHEN** the clipboard contains no readable text or the user cancels indexing
- **THEN** the current investigation remains available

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

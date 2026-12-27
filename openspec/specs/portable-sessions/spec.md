# portable-sessions Specification

## Purpose

Carry a complete log investigation between Windows and Linux in a single user-selected file.

## Requirements

### Requirement: Save a portable session
The viewer SHALL provide Save session and Ctrl+S for an open log. The resulting .loglens file SHALL contain the original bytes, applied filters in order, membership and activation states, referenced set definitions, bookmarks, view and selected line. The viewer SHALL preserve the source and publish only a complete snapshot.

#### Scenario: Save a large log
- **WHEN** the user saves a large log
- **THEN** the viewer streams its bytes with progress and keeps the window responsive

#### Scenario: Save fails
- **WHEN** the source changes or the destination cannot be written
- **THEN** the original file and any previous session at the destination remain intact

### Requirement: Open a portable session
The viewer SHALL accept a .loglens file through Open, single-file drop and the command line. It SHALL validate the file and apply its state before replacing the current view. Session sets SHALL remain separate from local saved sets.

#### Scenario: Move a session
- **WHEN** the user moves the session to another computer without the source log
- **THEN** it restores the embedded log and working state without needing the original file

#### Scenario: Invalid session
- **WHEN** a session is truncated, damaged or unsupported
- **THEN** the viewer reports the error and preserves the previous investigation

#### Scenario: Update a session
- **WHEN** the user edits a reopened session and saves it to the same path
- **THEN** the new state replaces the previous session and the current log stays readable

#### Scenario: Restore the active view
- **WHEN** a session saved in All, Matches or Context is reopened
- **THEN** the same view and selected source line are restored, including the before and after counts for Context

### Requirement: Save a clipboard investigation
The viewer SHALL allow a pasted log to be saved as a portable session on Linux and Windows with its text and investigation state.

#### Scenario: Reopen a pasted log
- **WHEN** the user saves a pasted log with bookmarks and opens the session after changing the clipboard
- **THEN** the saved text and bookmarks are restored and the snapshot identifies Clipboard as its source

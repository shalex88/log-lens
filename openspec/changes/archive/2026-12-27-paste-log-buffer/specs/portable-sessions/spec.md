## ADDED Requirements

### Requirement: Save a clipboard investigation
The viewer SHALL allow a pasted log to be saved as a portable session on Linux and Windows with its text and investigation state.

#### Scenario: Reopen a pasted log
- **WHEN** the user saves a pasted log with bookmarks and opens the session after changing the clipboard
- **THEN** the saved text and bookmarks are restored and the snapshot identifies Clipboard as its source

## ADDED Requirements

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

# Spec Delta

## MODIFIED Requirements

### Requirement: Restore bookmarks safely
The viewer SHALL keep bookmarks in memory and persist them only in manually saved portable sessions. Opening a raw log SHALL start with no bookmarks. The viewer SHALL ignore legacy bookmark entries in settings and omit them from future writes.

#### Scenario: Reopen the same file
- **WHEN** a user bookmarks a line and reopens the raw file
- **THEN** no bookmarks are restored and the bookmark action has written no settings

#### Scenario: Replace a log at the same path
- **WHEN** a raw log is replaced at the same path
- **THEN** the viewer starts with no bookmarks for the replacement

#### Scenario: Reopen a session
- **WHEN** a user opens a saved portable session
- **THEN** the saved bookmarks apply to the embedded log at their original line numbers

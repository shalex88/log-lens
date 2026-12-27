## Why

People often have logs in a terminal or a message. They need to inspect copied text without first creating a file.

## What Changes

- Open clipboard text with Paste or Ctrl+V and identify the source as Clipboard.
- Keep the pasted log in memory and support the existing investigation tools and portable sessions.
- Preserve normal editor paste behavior. Live clipboard monitoring and editing log content are out of scope.

## Capabilities

### Modified Capabilities

- `log-viewing` gains clipboard input.
- `portable-sessions` supports saving a pasted log.

## Impact

The Rust viewer, log indexing and session handling change on Linux and Windows.

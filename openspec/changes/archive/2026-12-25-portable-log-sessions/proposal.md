# Proposal

## Why

An investigation should travel with its log. Automatic bookmark storage accumulates entries for unrelated files.

## What Changes

Save a portable session on demand. Reopen it independently of the original log. Keep bookmarks in memory until the user saves a session.

## Capabilities

### New Capabilities

- `portable-sessions` — Save and reopen a single file containing the log and working state.

### Modified Capabilities

- `log-navigation` — Restore bookmarks from explicit session saves.

## Impact

Windows and Linux gain session support through the toolbar, picker, file drop and command line. Existing themes and named sets remain readable.

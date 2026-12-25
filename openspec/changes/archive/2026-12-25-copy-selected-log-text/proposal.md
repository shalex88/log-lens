# Proposal

## Why

A user who has selected part of a log line should be able to paste it into another application without retyping it.

## What Changes

Ctrl+C copies selected log text to the system clipboard and preserves the selection.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `log-navigation` — Copy the current text selection.

## Impact

Enable the desktop clipboard backend on Windows and Linux and reuse the existing selection logic.

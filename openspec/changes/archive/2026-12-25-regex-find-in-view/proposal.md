# Proposal

## Why

A single expression can find related events such as several HTTP error codes without creating a filter for each code.

## What Changes

Add an optional Regex checkbox to Find in view. Search results use the current view and case setting. New filters inherit the selected search mode.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `log-navigation` — Support regular expressions in the current view.
- `line-filtering` — Copy search mode into new filter drafts.

## Impact

The desktop search controls and background search worker use the existing Rust regex compiler on Windows and Linux.

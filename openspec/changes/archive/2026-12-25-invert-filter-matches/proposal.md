# Proposal

## Why

Users need to isolate lines that lack a term or keep only lines that contain it.

## What Changes

Add an Invert match checkbox to each filter and show its state in the filter list and row tooltips.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `line-filtering` — Reverse the match result for an individual rule.

## Impact

Filter evaluation, the editor and saved sets change on Windows and Linux. Find in view continues to search the visible lines.

# Proposal

## Why

Rerunning a tag workflow uses its original revision. Older release runs cannot pick up fixes from the default branch.

## What Changes

Allow a manual check of a published release from the current workflow. Read release notes from the checked-out tag.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-releases` — Verify existing release notes and downloads.

## Impact

The GitHub Actions workflow gains a read-only check for an existing tag.

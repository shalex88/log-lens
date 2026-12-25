# Proposal

## Why

Repeated diagnostic messages can obscure the events a user is investigating. A filter can remove those lines from the view while preserving source numbering.

## What Changes

- Offer **Hide matching lines** for literal and regex filters.
- Apply exclusions in every view, including context around highlighted lines.
- Preserve the option across saved sets and JSON transfers.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `line-filtering` — Exclude matching lines from the visible projection.
- `log-navigation` — Respect exclusions when jumping to lines and bookmarks.

## Impact

The Rust filter engine, desktop editor, navigation and saved sets change on Linux and Windows. Older sets default to highlighting.

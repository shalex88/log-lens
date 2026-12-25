# Proposal

## Why

Filter colors are hard to spot in a narrow gutter, and changing priority one step at a time interrupts an investigation. Users need to share filter sets and see where search results fall throughout a log.

## What Changes

- Paint matching rows across the full width with the first matching filter's background color.
- Drag filters into priority order with an insertion indicator.
- Import and export named sets through JSON files, including a way to export all saved sets.
- Highlight all Find in view occurrences and mark their positions beside the vertical scrollbar.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `line-filtering` — Row backgrounds, drag ordering and portable filter sets.
- `log-navigation` — Search highlights and scrollbar markers throughout the current view.

## Impact

The Rust desktop viewer, filter set serialization and search rendering change on Linux and Windows. Existing local settings remain readable.

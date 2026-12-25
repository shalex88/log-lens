# Proposal

## Why

A filter can match lines far outside the current page. Showing their positions by color helps users find clusters of related events while browsing a large log.

## What Changes

Show enabled filter matches beside the vertical scrollbar across the current view. Keep search hits visible in their own track.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `line-filtering` — Show the distribution of matching lines using the same colors and precedence as the log pane.

## Impact

The filter scan retains match positions by rule. The desktop renderer uses the current view to place the markers on Linux and Windows.

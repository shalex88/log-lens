# Design

## Context

The viewer already maps a cursor range to source text for Ctrl+F. The current desktop build omits native clipboard integration.

## Goals / Non-Goals

Copy the selected substring without changing the log, selection or query. Keep copying within a single line.

## Decisions

- Enable eframe's clipboard feature and use its native copy event. This uses the same platform integration as text input controls.
- Share selection extraction between Ctrl+C and Ctrl+F. Only Ctrl+F consumes the range.
- Give the selected row focus when dragging. Let focused editors handle their own copy events.

## Risks / Trade-offs

- Stale selection could override an editor's copy → Check focus before sending a clipboard command.

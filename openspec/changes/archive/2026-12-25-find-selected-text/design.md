# Design

## Context

The viewer paints virtualized rows with egui galleys. Ctrl+F currently focuses the search field.

## Goals / Non-Goals

Support a single-line selection without editing the log or using the clipboard.

## Decisions

- Use the painted galley to map pointer positions into character cursors. Store a cursor range and the original line number. Use the same origin for selection and painting to account for scrolling.
- Paint a selection outline over search highlights. Keep row clicks and the bookmark gutter independent.
- Use the existing search worker after replacing the query. Choose literal mode so a selected identifier containing punctuation is searchable as written.

## Risks / Trade-offs

- Stale selection after changing files or views → Clear the range when rebuilding the projection.
- Byte offsets can split Unicode characters → Slice using egui character cursors.

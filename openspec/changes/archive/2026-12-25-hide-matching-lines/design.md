# Design

## Context

Filter scans build a sorted union and per-rule marker positions. Search and navigation use the resulting source projection.

## Goals / Non-Goals

Keep hidden lines out of the projection without modifying the source file or changing original line numbers.

## Decisions

- Compile exclusions separately and test them before highlight rules. This keeps priority independent of drag order.
- Record excluded line numbers during the existing cancellable scan. Subtract them from merged view ranges so context cannot reintroduce a hidden line. This avoids rescanning text when changing views.
- Default the new Boolean to false when reading older JSON. Existing filter definitions retain their colors.

## Risks / Trade-offs

- A hidden bookmark may be unreachable → Explain the exclusion before changing selection.
- Many excluded lines can split ranges → Use sorted positions and skip exclusions outside each range.

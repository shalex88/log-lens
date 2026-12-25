# Design

## Context

The viewer compiles filter patterns once and uses the resulting matches for highlighting, exclusions and markers.

## Goals / Non-Goals

Support inversion for both filter actions and pattern modes. Search inversion is outside the scope.

## Decisions

Store a default-false boolean on each filter. Apply it to the compiled pattern's boolean result before highlight and hide rules combine. This keeps case handling and expression validation in the existing compiler.

## Risks / Trade-offs

An inverted rule can match most of a log. Use the existing scan and marker aggregation. Older sets default to ordinary matching.

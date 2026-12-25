# Design

## Context

Set actions currently use text buttons and Update occupies a separate line.

## Goals / Non-Goals

Keep actions visible at fixed positions. Set storage and export behavior are outside the scope.

## Decisions

Use the existing icon button and trash drawing. Draw a save icon for Update and disable it until the existing update conditions are satisfied. Reserve icon space before laying out the set name.

## Risks / Trade-offs

Provide tooltips and accessible names for icon actions. Reset replaces only the selected set's working rules. Split modified shared rows when needed to preserve other sets' edits.

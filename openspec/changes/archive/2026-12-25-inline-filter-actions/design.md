# Design

## Context

Filter names can be long and the sidebar can be resized.

## Goals / Non-Goals

Keep both actions visible on the same line as the pattern. Changes to filter behavior are outside the scope.

## Decisions

Reserve a fixed area on the right before laying out the pattern. Draw icons with egui primitives for consistent rendering and use tooltips for the action names.

## Risks / Trade-offs

Long patterns may truncate earlier. Keep the full pattern available through the existing button.

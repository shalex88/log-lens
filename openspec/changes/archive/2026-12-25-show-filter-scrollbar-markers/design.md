# Design

## Context

Search already projects sorted source lines onto a pixel track beside the scrollbar. Filter scans currently retain only the union of matching lines.

## Goals / Non-Goals

Show filter positions across the active view without new file reads during rendering or changes to saved sets.

## Decisions

Retain ordered source positions per enabled rule during the existing background scan. Move those lists with the rules so priority changes need no rescan. Use the existing search projection for both tracks. Paint the highest-priority color when multiple matches share a pixel. The search track remains independent.

## Risks / Trade-offs

- Dense matches → Skip repeated pixels by binary search and limit drawing to the track height.
- Overlapping matches → Retain the rule memberships needed to update colors after reordering.

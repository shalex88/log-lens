# Design

## Context

Bookmarks use source line numbers. The current projection maps these to visible rows.

## Goals / Non-Goals

Show offscreen and on-screen bookmarks without obscuring other markers. Bookmark storage and navigation are outside the scope.

## Decisions

Position teal dots using the same row mapping as search hits, with a separate track next to the scrollbar. Reserve its width only when at least one bookmark is in the view.

## Risks / Trade-offs

Dense bookmarks can share a pixel. Draw one dot per occupied position and clamp the endpoints to the track.

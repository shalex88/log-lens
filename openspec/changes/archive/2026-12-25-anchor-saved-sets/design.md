# Design

## Context

The filter list, editor and saved set controls share a scrolling region.

## Goals / Non-Goals

Keep set controls at the bottom as the filter list grows. Changes to set operations are outside the scope.

## Decisions

Use a bottom panel that fits its content up to a height limit. Scroll the filter list and the saved sets independently when they overflow.

## Risks / Trade-offs

Small windows need space for both areas. Limit the set panel height so that filters remain reachable.

# Design

## Context

A loaded set currently becomes an ordinary list of filters, losing its source name. Scans may be canceled or superseded.

## Goals / Non-Goals

Support independent set toggles, checked-only saves and explicit updates. The portable file format stays at version 1.

## Decisions

Keep memberships beside the working filters and move them together through reordering and pending scans. An enabled set makes its checked members eligible for matching. A shared row remains active while any of its sets is enabled. The set name button retains its exclusive load action. Compare working members with the saved definition to offer Update. Persist before assigning new memberships.

## Risks / Trade-offs

A canceled scan must restore the previous checkboxes and memberships. Importing a replacement must preserve current filters while removing stale associations. Long names need truncation and hover text.

# Design

## Context

Find in view already uses the literal form of the filter compiler and a background scan over the current projection.

## Goals / Non-Goals

Reuse the filter syntax and preserve the existing search workflow. Keep matching within individual visible lines.

## Decisions

- Pass the query and options together to the worker. Use the same pattern for the filter draft. Keep literal search as the default.
- Use one iterator for counting and painting matches, skipping empty spans that cannot be highlighted. Store counts per source line as before.
- Clear search results and report syntax errors beside the controls. Start a new scan on any option change.

## Risks / Trade-offs

- A partial expression may be invalid while editing → Report a concise error and clear it on the next edit.
- A pattern can match at every boundary → Ignore zero-length matches in the count, highlights and navigation.

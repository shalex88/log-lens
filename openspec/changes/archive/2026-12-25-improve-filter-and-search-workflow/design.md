# Design

## Context

The viewer already uses a virtualized row renderer, a custom vertical scrollbar and asynchronous search with cumulative counts.

## Goals / Non-Goals

Keep color priority and search navigation predictable. Exchange filters independently from personal application data. Preserve existing settings and the current log format.

## Decisions

- Resolve the first matching rule once per displayed row. Use the exact RGB fill with a contrasting foreground and a selection outline. A transparent tint would change the chosen color across themes.
- Use an egui drag handle and a drop indicator between rules. Apply the move only on release. Recompile priority without rescanning the file when the set of enabled patterns is unchanged.
- Use an explicit versioned document for named sets. Reuse local rule validation and atomic writing. Exporting the full settings file would expose bookmarks and paths.
- Use the existing search expression to highlight all matches in each rendered row. Keep a compact index of hit rows for a scrollbar overview. Coalesce marks at the same track pixel to keep painting proportional to screen height.

## Risks / Trade-offs

- Arbitrary colors can reduce readability → Choose foreground by luminance and give the current hit a distinct fill.
- Imported names can collide → Confirm replacement and commit the entire validated collection in one write.
- Dense hits can overwhelm rendering → Bound marker count by track height and draw highlights only for rendered text.

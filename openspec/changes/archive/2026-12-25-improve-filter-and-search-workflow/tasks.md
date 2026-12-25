# Tasks

## 1. Filter appearance and ordering

- [x] 1.1 Test and implement full-width row fills, contrasting text and selection outlines. Check the first matching rule in both themes.
- [x] 1.2 Replace Up and Down with drag ordering. Test insertion, cancellation, stable order and immediate priority changes without a rescan.

## 2. Set exchange

- [x] 2.1 Validate and atomically import and export named sets. Test single and multiple sets, conflicting names, invalid files and preservation of unrelated settings.
- [x] 2.2 Add file pickers and replacement confirmation to Saved sets. Verify import, export and cancellation and document the format.

## 3. Find in view

- [x] 3.1 Highlight every occurrence in rendered rows. Test repeated and Unicode hits, case sensitivity, current hit emphasis and query clearing.
- [x] 3.2 Show the hit distribution alongside the scrollbar. Test filtered positions, offscreen hits and dense search results.

## 4. Verification

- [x] 4.1 Check both themes and all four interactions. Run formatting, Clippy, tests and release builds on Windows and Linux, including the supplied sample and large-file acceptance checks.

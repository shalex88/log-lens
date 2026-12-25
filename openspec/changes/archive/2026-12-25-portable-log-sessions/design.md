# Design

## Context

Log Lens indexes byte offsets and reads rows on demand. Saved sets and working filter rows have separate state.

## Goals / Non-Goals

Preserve the log bytes, filters, referenced sets, bookmarks, view and selection in one file. Avoid a per-file cache or automatic session saves. Search history and unrelated settings are outside the scope.

## Decisions

Use a versioned header, bounded JSON metadata and the original log bytes. Stream the bytes and check integrity on save and load. Index the embedded data directly with an offset. Write through a temporary file beside the destination and replace it only after validation. Scope restored set definitions to the session.

## Risks / Trade-offs

A snapshot requires disk space for the complete log. Reject invalid or incomplete sessions before replacing the current view. An old settings file may include bookmarks. Ignore those entries and omit them from subsequent writes.

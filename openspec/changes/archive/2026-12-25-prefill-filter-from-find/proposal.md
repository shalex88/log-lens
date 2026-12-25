# Proposal

## Why

A search often identifies a term worth keeping as a filter. Reusing that text avoids typing it twice.

## What Changes

Selecting **+ Add** starts an editable literal filter with the current **Find in view** text and its case setting. An empty search starts a blank filter with the current case setting.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `line-filtering` — Initialize the new filter draft from the current search.

## Impact

The Linux and Windows desktop filter editor uses a copy of the search when creating a draft.

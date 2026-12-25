# Design

## Context

The workflow publishes both platforms with the same generic installation notes.

## Goals / Non-Goals

Publish version-specific changes alongside the downloads. No application changes are needed.

## Decisions

Use the v1.1.0 changelog entry as the annotated tag message. Publish the tag notes through GitHub CLI and link the Rust workflow badge to the main branch checks.

## Risks / Trade-offs

Check the tag annotation before publishing and verify both downloads against SHA256SUMS.

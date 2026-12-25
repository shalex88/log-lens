# Design

## Context

The v1.1.0 publishing job could not read the annotated tag. Both builds succeeded and the archives were published manually.

## Goals / Non-Goals

Verify a published tag using the corrected workflow. Changing published tags or artifacts is outside the scope.

## Decisions

Check out the tag for both paths and read its message into a notes file. Publish on successful tag builds. On manual dispatch, compare the existing release notes and validate its two archives against the published checksums.

## Risks / Trade-offs

Require a published release for manual verification and keep publishing restricted to tag pushes.

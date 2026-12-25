# Design

## Context

The existing GitHub Actions matrix builds and tests Log Lens on Windows and Linux.

## Goals / Non-Goals

Provide a portable archive for each x86-64 desktop platform. Installers and automatic updates are outside the scope.

## Decisions

Use the existing matrix for version tags, checking the tag against the Cargo package version. Package only the executable. Publish after both jobs succeed with write access limited to the publishing job. Use a ZIP for Windows and a compressed tar archive for Linux to preserve executable permissions.

## Risks / Trade-offs

The Linux build depends on the runner's system libraries. Pin Ubuntu 24.04 for a consistent baseline and document the desktop requirements.

# desktop-releases Specification

## Purpose

Users can download and verify a ready-to-run Log Lens build for their desktop.

## Requirements

### Requirement: Portable desktop builds
A successful version tag SHALL publish Windows and Linux x86-64 archives with SHA-256 checksums on GitHub Releases.

#### Scenario: Download a Windows build
- **WHEN** a user extracts the Windows ZIP
- **THEN** they can start Log Lens using the included executable

#### Scenario: Download a Linux build
- **WHEN** a user extracts the Linux tarball on a compatible desktop
- **THEN** the included viewer has executable permissions

#### Scenario: Publish release notes
- **WHEN** a matching annotated tag includes version-specific release notes
- **THEN** the release page shows those notes alongside the downloads

### Requirement: Release checks
The workflow SHALL publish only after both platform builds and checks pass for a tag matching the Cargo package version.

#### Scenario: Failed build or version mismatch
- **WHEN** a platform check fails or the tag differs from the package version
- **THEN** the workflow stops before publication

#### Scenario: Ordinary development
- **WHEN** a branch is pushed or a pull request is opened
- **THEN** the workflow runs checks without publishing a release

### Requirement: Verify a published release
The release workflow SHALL support a manual verification of an existing version tag from the default branch without publishing changes.

#### Scenario: Check a published tag
- **WHEN** the user starts the workflow for an existing annotated release
- **THEN** the workflow checks the published notes against the tag and verifies the Windows and Linux archive checksums

#### Scenario: Missing or inconsistent release
- **WHEN** the tag, release notes, archive or checksum is missing or inconsistent
- **THEN** the verification fails without changing the release

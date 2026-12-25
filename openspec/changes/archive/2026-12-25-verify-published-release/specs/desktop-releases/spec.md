# Spec Delta

## ADDED Requirements

### Requirement: Verify a published release
The release workflow SHALL support a manual verification of an existing version tag from the default branch without publishing changes.

#### Scenario: Check a published tag
- **WHEN** the user starts the workflow for an existing annotated release
- **THEN** the workflow checks the published notes against the tag and verifies the Windows and Linux archive checksums

#### Scenario: Missing or inconsistent release
- **WHEN** the tag, release notes, archive or checksum is missing or inconsistent
- **THEN** the verification fails without changing the release

# Spec Delta

## MODIFIED Requirements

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

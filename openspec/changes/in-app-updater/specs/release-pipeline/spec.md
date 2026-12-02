## ADDED Requirements

### Requirement: Signed release builds
Pushing a `v*` tag SHALL build signed Windows (NSIS) and Linux (deb, rpm, AppImage) packages and a `latest.json` manifest into a draft GitHub release.

#### Scenario: Tag pushed
- **WHEN** a tag matching the app version is pushed
- **THEN** a draft release holds the packages, their signatures, and `latest.json`
- **AND** clients see the update only after the maintainer publishes the draft

### Requirement: Release checks
The release workflow SHALL stop before building when the tag, `package.json`, `tauri.conf.json`, and `Cargo.toml` versions differ, or when the updater public key is missing or malformed.

#### Scenario: Version mismatch
- **WHEN** the tag is `v1.2.0` and the app version is `1.1.0`
- **THEN** the workflow fails and names the mismatch

### Requirement: Contributor builds need no key
A local `tauri build` SHALL succeed without the signing key.

#### Scenario: Building without the key
- **WHEN** a contributor runs the documented production build
- **THEN** the packages are built without update signatures

## Why

Users have no way to learn that a new version exists, and updating means finding the GitHub release by hand. Releases are also built by hand and unsigned, and the app version (`0.1.0`) does not match the published release (`v1.0.0`), so no version comparison can be trusted today.

## What Changes

- Add the Tauri updater: the app reads `latest.json` from the latest GitHub release, tells the user when a newer version exists, and downloads, verifies, and installs it when the user asks.
- Show the update in a window banner, a tray menu item, and a new "Updates" group in Settings with a "Check for updates" switch.
- Add a GitHub Actions workflow that builds signed Windows and Linux packages plus `latest.json` into a draft release when a `v*` tag is pushed.
- Raise the app version to `1.1.0` and check that the release tag matches it.

## Capabilities

### New Capabilities
- `app-updates`: checking for, announcing, and installing new versions.
- `release-pipeline`: building signed release packages and the update manifest.

### Modified Capabilities
- `main-window`: the Settings view gains an Updates group.
- `system-tray-and-autostart`: the tray menu shows an update item when one is available.

## Impact

- New dependency: `tauri-plugin-updater` 2.14.
- New Rust modules: `domain/update.rs`, `application/update.rs`, `infrastructure/updater.rs`, `interface/update.rs`.
- New Tauri commands: `get_update_status`, `check_for_updates`, `install_update`, `dismiss_update`. New event: `update-status-changed`. New setting: `update_check_enabled`.
- Network: one HTTPS request to GitHub at startup and daily, which the user can turn off.
- The maintainer must create the signing key and add it as GitHub secrets before the first release.

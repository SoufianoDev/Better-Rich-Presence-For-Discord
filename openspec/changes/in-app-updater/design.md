## Context

The only published release, `v1.0.0`, holds a bare `better-rich-presence.exe` whose source version is `0.1.0`. There is no CI and no signing key. The app runs mostly in the tray and is often started at login, before the network is up.

## Goals / Non-Goals

**Goals:**
- Tell the user about a new version and install it with one click on Windows and Linux.
- Install only packages signed with the project key.
- Produce the packages and manifest from a pushed tag.

**Non-Goals:**
- Silent installation without the user asking.
- Beta channels, delta updates, or macOS.
- Notifying copies of `v1.0.0`, which have no update check.

## Approaches

1. **Notify and open the download page.** Needs no signing, but the user installs by hand.
2. **Tauri updater (chosen by the maintainer).** One-click install with signature checks; needs a signing key and a release workflow.
3. **Download and replace the executable ourselves.** Rejected: unsigned, and does not fit installed or Linux packages.

## Decisions

- **Drive the plugin from Rust, not JavaScript.** The tray and the daily check run while the window is hidden, and no updater permission has to be granted to the webview.
- **Clean Architecture.** `domain/update.rs` holds the status and its rules; `application/update.rs` holds the use case and the ports (`UpdateSource`, `UpdateNotifier`, `DismissedVersionStore`); `infrastructure/updater.rs` adapts the plugin and the store; `interface/update.rs` holds commands and events.
- **Static manifest** at `releases/latest/download/latest.json`. GitHub's `latest` skips drafts and pre-releases, so publishing the draft is what rolls an update out. It also avoids the GitHub API rate limit.
- **Schedule:** 15 seconds after startup, then every 24 hours. A failed or disabled check is retried after one hour, so starting before the network is up does not cost a day. Development builds never check on their own.
- **Automatic check failures are only logged.** A manual check shows its failure.
- **One operation at a time.** A second check or install while one is running is ignored.
- **Later** stores the dismissed version under its own key in `settings.json`, so saving Settings cannot overwrite it. The tray item and Settings still offer the update; the tray item brings the banner back.
- **`createUpdaterArtifacts` lives in `tauri.release.conf.json`**, used only by the workflow. In the main config it would make every contributor build fail without the private key.
- **`requireSignedVersion` is on**, so a manifest cannot pair a new version number with an older signed package. No earlier signed releases exist to break.
- **The public key is committed; the private key never is.** `scripts/check-release.mjs` fails the workflow when the key is missing, when versions differ, or when the tag does not match.
- **Portable Windows copies** update by running the NSIS installer, which installs into the user profile. The portable file is left where it is; `windows-autostart` already prefers the installed copy.

## Risks / Trade-offs

- [Losing the private key means existing installs can never update] → documented in `docs/Releasing.md`: back up the key and its password.
- [Windows ends the process when the installer starts] → Discord clears the activity when its IPC connection closes; settings are saved on change, not on exit.
- [deb and rpm updates ask for the administrator password] → expected; a cancelled prompt is shown as a failed install.
- [A request to GitHub on startup] → it carries no user data and can be turned off in Settings.

## Migration Plan

The maintainer generates the key, sets the public key and the two secrets, then pushes `v1.1.0` and publishes the draft. People on `v1.0.0` install `v1.1.0` by hand once. To roll back, unpublish the release; clients then read the previous `latest.json`.

# Security and privacy status

This repository is a fork under active review. It is **not ready for public distribution** until the release blockers below are resolved.

## Changes in this fork

- Discord Rich Presence continues to use the local Discord desktop IPC connection.
- The application no longer calls Discord's undocumented `/api/v9/oauth2/applications/{id}/rpc` endpoint to look up application metadata.
- The upstream Application ID was removed from the working tree and app catalog. Users must enter an Application ID for an app they own. It remains in process memory only and is excluded from the settings file, logs, and source.
- Browser activity is derived from the foreground browser window title. Page titles are not included in the published activity: ordinary browsing is shown as `Browsing the web`, and a recognized Discord Web title is shown as `Using Discord Web`. Browser tab titles are also redacted from local application logs.
- The Claude Code hook receiver accepts JSON requests only and rejects requests carrying a browser `Origin` header. It still has no per-install authentication token, so a local process running as the same user can forge events.
- The Claude Code chat title is hidden by default.
- The updater feed points to this fork, not the upstream author's releases. Automatic update checks are disabled by default.
- The Tauri application identifier is unique to this fork, so its local app data and installation identity do not collide with the upstream application.

## Release blockers

1. **Discord Application ID policy:** the source no longer bundles the upstream ID. Each user supplies an ID assigned to an application they own, and the value is not persisted. The upstream repository's [Issue #5](https://github.com/Joao-Camilo-Mallmann/Better-Rich-Presence-For-Discord/issues/5) is still unanswered, and Discord has not confirmed in writing that this tool's intended RPC use is permitted. Do not claim policy approval or guarantee that enforcement action is impossible.
2. **Updater signing key:** the updater public key is still the upstream key. It must be replaced with a key controlled by this fork before signed releases or automatic updates are enabled. The current default disables automatic checks.
3. **Local Claude Code hook:** its HTTP listener binds to `127.0.0.1`, requires `application/json`, and rejects browser-originated requests. It still has no per-install authentication token, so another local process running as the same user may submit fake hook events. This remains a local integrity risk and must be addressed before public distribution.

## Audit scope

The review so far covered the Rust Discord/RPC path, browser title handling, per-session Application ID handling, update configuration, Claude Code hook binding, autostart defaults, package scripts, and the release workflow. No Discord user token, browser cookie, or session-token flow was identified in those reviewed paths. This is not a guarantee that every dependency or every unreviewed file is free of vulnerabilities.

Do not use this document as a guarantee against Discord account enforcement. Only Discord can confirm policy interpretation for a particular Application ID and distribution model.

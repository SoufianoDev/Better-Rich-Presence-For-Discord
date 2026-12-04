# Security and privacy status

This repository is a fork under active review. It is **not ready for public distribution** until the release blockers below are resolved.

## Changes in this fork

- Desktop Mode continues to use Discord's local desktop IPC connection. An optional Browser Mode routes activity through the companion browser extension and Native Messaging host.
- The application no longer calls Discord's undocumented `/api/v9/oauth2/applications/{id}/rpc` endpoint to look up application metadata.
- The upstream Application ID was removed from the working tree and app catalog. Users must enter an Application ID for an app they own. It remains in process memory only and is excluded from the settings file, logs, and source.
- Ordinary browser-window detection continues to use the foreground window title and redacts page titles from logs. Browser Mode is a separate, opt-in integration that publishes through the selected Discord Web tab; its account labels are user-entered and are not verified by Discord.
- The Claude Code hook receiver accepts JSON requests only and rejects requests carrying a browser `Origin` header. It still has no per-install authentication token, so a local process running as the same user can forge events.
- The Claude Code chat title is hidden by default.
- The updater feed points to this fork, not the upstream author's releases. Automatic update checks are disabled by default.
- Browser Mode uses Discord Web's undocumented internal activity dispatcher. It is experimental and may break after web-client updates. The extension does not read session tokens, cookies, local storage, message contents, or browsing history.
- The Tauri application identifier is unique to this fork, so its local app data and installation identity do not collide with the upstream application.

## Release blockers

1. **Discord Application ID policy:** the fork's built-in Application ID is injected at build time from the `DISCORD_CLIENT_ID` repository secret; users can optionally set their own ID, which is saved locally. Discord has not confirmed in writing that this tool's intended RPC use is permitted. Do not claim policy approval or guarantee that enforcement action is impossible.
2. **Updater signing key:** the updater public key is still the upstream key. It must be replaced with a key controlled by this fork before signed releases or automatic updates are enabled. The current default disables automatic checks.
3. **Local Claude Code hook:** its HTTP listener binds to `127.0.0.1`, requires `application/json`, and rejects browser-originated requests. It still has no per-install authentication token, so another local process running as the same user may submit fake hook events. This remains a local integrity risk and must be addressed before public distribution.

4. **Browser Mode compatibility:** the web adapter relies on undocumented Discord Web internals. It must remain clearly marked experimental until live browser tests pass across supported browsers and Discord updates.

## Audit scope

The review so far covered the Rust Discord/RPC path, browser title handling, per-session Application ID handling, update configuration, Claude Code hook binding, autostart defaults, package scripts, and the release workflow. No Discord user token, browser cookie, or session-token flow was identified in the reviewed paths. The extension's Browser Mode protocol deliberately carries only tab lifecycle metadata, a user-assigned account label, and activity payloads. This is not a guarantee that every dependency or every unreviewed file is free of vulnerabilities.

Do not use this document as a guarantee against Discord account enforcement. Only Discord can confirm policy interpretation for a particular Application ID and distribution model.

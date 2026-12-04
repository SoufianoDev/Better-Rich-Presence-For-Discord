# Browser Mode

Status: experimental implementation in progress. Browser Mode publishes through the official Discord desktop RPC transport using Discord Web tab/account context supplied by the companion extension. It is not release-ready until it passes real browser end-to-end tests.

## Why Browser Mode needs the extension

Discord's RPC transport talks to the Discord Desktop client. It cannot discover Discord Web tabs, read the signed-in Web account, or follow the Web tab's title. Browser Mode therefore uses a context-only extension:

[Discord Web Rich Presence Extension](https://github.com/SoufianoDev/Discord-Web-Rich-Presence-Extension)

The extension does not receive or inject activity. It reports which Discord Web tab is selected, which numeric account is signed in, and the tab title. The desktop app builds the activity and publishes it through Discord RPC.

## Architecture

```text
Better Rich Presence
  ├─ BrowserBridge (loopback TCP + per-install secret)
  │    └─ Native Messaging host (same desktop executable)
  │         └─ Browser extension background
  │              └─ selected Discord Web tab (account + title)
  └─ Discord RPC (SET_ACTIVITY)
       └─ Discord Desktop client
```

The native host is not a separate user-facing Bridge application. It is a mode of the desktop executable, launched by Chrome-family browsers or Firefox through the Native Messaging protocol. It authenticates to the desktop app with the per-install secret.

Supported targets: Chrome, Edge, Brave, Vivaldi, and Firefox on Linux and Windows. The app registers host manifests for detected browser profiles. Chromium host manifests whitelist the extension's fixed ID; Firefox whitelists its fixed add-on ID. macOS Native Messaging registration is not implemented.

## Publishing and account matching

Discord RPC Rich Presence is delivered by the running Discord Desktop client. It cannot address a different Discord Web account. Browser Mode therefore compares the selected Web account's numeric user ID with the Desktop client's `READY.user.id`:

- `true`: the activity is published as `Discord Web` with the selected tab title.
- `false`: the accounts differ. Publishing is blocked, activity is cleared, and the UI explains the mismatch.
- `unknown`: the Desktop account is not available yet. Publishing is blocked until both IDs are known.

Connected to the extension is never treated as "Live on Discord". The band requires both a verified account match and a live Discord RPC connection.

## Account and tab selection

The user selects a Discord Web tab from the extension popup, which shows the signed-in Discord account. The extension reads the numeric user ID, display name, username, and avatar hash from Discord Web's in-memory UserStore through a read-only probe. The numeric ID is used for account matching; names and the avatar are presentation only.

When the selected tab closes or navigates away from discord.com, the extension invalidates the target. It only fails over to another open tab with the same numeric Discord user ID. The desktop app holds one active Browser Mode target across connected browsers and only fails over to another browser target with the same numeric account ID.

The extension does not read Discord tokens, cookies, authentication headers, message contents, page local storage, or browsing history. The identity probe reads only `id`, `username`, `globalName`, and `avatar` from the in-memory user object.

## Platform caveats

- Native Messaging registration is currently implemented on Linux and Windows only. macOS registration is not implemented.
- Firefox packaged as Snap or Flatpak is strictly confined. The browser may not be able to locate the host manifest or launch the executable unless Mozilla's WebExtensions XDG portal or Native Messaging proxy is installed and available on D-Bus. See [Mozilla's documentation](https://firefox-source-docs.mozilla.org/toolkit/components/extensions/webextensions/native-messaging-portal-design.html).

## Transport and privacy

- Native Messaging uses the browser's standard length-prefixed JSON framing.
- The app stores a random per-install secret in its user configuration directory with owner-only permissions on Unix.
- Native Messaging manifests whitelist the exact extension ID; wildcard origins are not used.
- The extension is restricted to `https://discord.com/*`.
- Account IDs, names, titles, and avatar URLs are validated and bounded before use.
- Browser Mode and Desktop Mode are mutually exclusive. Switching modes clears the previous activity before the new source can publish.
- The bridge protocol is versioned and includes a handshake, request/message IDs, heartbeats, stale-session pruning, and shutdown.

## Validation status

The extension's CI checks its protocol, manifest permissions, JavaScript syntax, and Chromium/Firefox packaging. The desktop CI checks the Linux frontend, Rust formatting/tests, and AppImage packaging.

A passing CI build does not test Discord's live clients. Real browser tests are still required for each browser, including login, activity rendering, timestamp display, tab close/failover, extension restart, app restart, account mismatch, and transport switching. Windows Native Messaging and browser GUI testing are also still required before calling Browser Mode stable.

## Official and implementation references

- [Discord RPC documentation](https://discord.com/developers/docs/topics/rpc)
- [Discord Rich Presence overview](https://discord.com/developers/docs/rich-presence/overview)
- [Chrome Native Messaging](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging)
- [Firefox Native Messaging](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/Native_messaging)

## Host startup and restart behavior

The Native Messaging host waits for the desktop app's authenticated loopback listener and re-reads the per-install configuration while retrying. This handles the browser starting before the desktop app and the desktop app restarting with a new port/token. If the host process exits, the extension retries by persistent browser alarms with bounded backoff.

# Browser Mode

Status: experimental implementation in progress. The extension and desktop Native Messaging transport are present, but Browser Mode is not yet considered release-ready until it passes real browser end-to-end tests.

## Why the desktop RPC transport is not enough

The existing Discord RPC connection talks to Discord Desktop. It cannot discover Discord Web tabs, choose a browser account, or publish directly to a browser session. Browser Mode therefore uses the companion extension:

[Discord Web Rich Presence Extension](https://github.com/SoufianoDev/Discord-Web-Rich-Presence-Extension)

## Architecture

```text
Better Rich Presence
  └─ BrowserBridge (loopback TCP + per-install secret)
       └─ Native Messaging host (same desktop executable)
            └─ Browser extension background
                 └─ selected Discord Web tab
                      └─ LOCAL_ACTIVITY_UPDATE dispatcher
```

The native host is not a separate user-facing Bridge application. It is a mode of the desktop executable, launched by Chrome-family browsers or Firefox through the Native Messaging protocol.

Supported targets: Chrome, Edge, Brave, Vivaldi, and Firefox on Linux and Windows. The app registers host manifests for detected browser profiles. Chromium host manifests whitelist the extension's fixed ID; Firefox whitelists its fixed add-on ID. macOS Native Messaging registration is not implemented.

## Discord Web integration limitation

Discord does not provide a public Rich Presence API for arbitrary browser extensions. The extension locates Discord Web's internal Webpack module cache and dispatches `LOCAL_ACTIVITY_UPDATE`, following the broad approach used by community projects such as [Vencord's arRPC client](https://github.com/Vendicated/Vencord/blob/main/src/plugins/arRPC.web/index.tsx).

This interface is undocumented and can change without notice. The adapter fails closed when it cannot find the required dispatcher. Do not add token extraction, cookie access, local-storage access, or message scraping as a fallback.

## Account and tab selection

The user selects a Discord Web tab from a list showing the signed-in Discord account. The extension reads the numeric user ID and display name from Discord Web’s in-memory UserStore. The numeric ID is used for account matching; the display name is presentation only.

When the selected tab closes or navigates away from discord.com, the extension chooses another open tab with the same Discord user ID. It never switches to a different account. The desktop app holds one active Browser Mode target across connected browsers and only fails over to another browser target with the same numeric account ID.

The extension does not read Discord usernames, account IDs, cookies, tokens, message contents, local storage, or browsing history.

## Platform caveats

- Native Messaging registration is currently implemented on Linux and Windows only. macOS registration is not implemented.
- Firefox packaged as Snap or Flatpak is strictly confined. The browser may not be able to locate the host manifest or launch the executable unless Mozilla's WebExtensions XDG portal or Native Messaging proxy is installed and available on D-Bus. See [Mozilla's documentation](https://firefox-source-docs.mozilla.org/toolkit/components/extensions/webextensions/native-messaging-portal-design.html).

## Transport and privacy

- Native Messaging uses the browser's standard length-prefixed JSON framing.
- The app stores a random per-install secret in its user configuration directory with owner-only permissions on Unix.
- Native Messaging manifests whitelist the exact extension ID; wildcard origins are not used.
- The extension is restricted to `https://discord.com/*`.
- Activity strings and Application IDs are validated; images must use HTTPS.
- Browser Mode and Desktop Mode are mutually exclusive. The app clears the previous transport before switching.

## Validation status

The extension's CI checks its protocol, manifest permissions, JavaScript syntax, and Chromium/Firefox packaging. The desktop CI checks the Linux frontend, Rust formatting/tests, and AppImage packaging.

A passing CI build does not test Discord's live web-client internals. Real browser tests are still required for each browser, including login, activity rendering, timestamp display, tab close/failover, extension restart, app restart, and transport switching. Windows Native Messaging and browser GUI testing are also still required before calling Browser Mode stable.

## Official and implementation references

- [Discord RPC documentation](https://discord.com/developers/docs/topics/rpc)
- [Chrome Native Messaging](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging)
- [Firefox Native Messaging](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/Native_messaging)
- [Vencord arRPC web adapter](https://github.com/Vendicated/Vencord/blob/main/src/plugins/arRPC.web/index.tsx)

## Host startup and restart behavior

The Native Messaging host waits for the desktop app's authenticated loopback listener and re-reads the per-install configuration while retrying. This handles the browser starting before the desktop app and the desktop app restarting with a new port/token. If the host process exits, the extension retries by persistent browser alarms with bounded backoff.

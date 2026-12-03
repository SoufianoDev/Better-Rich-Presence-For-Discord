# HANDOFF

## Current branch

- Repository: `SoufianoDev/Better-Rich-Presence-For-Discord`
- Active follow-up branch: `feat/persistent-discord-application-id`
- Pull request: [#3](https://github.com/SoufianoDev/Better-Rich-Presence-For-Discord/pull/3)
- Base branch: `main`
- PR #3 is intentionally left open; do not merge it without explicit approval.
- This is a fork of the MIT-licensed Better Rich Presence project by João Camilo Mallmann. Keep the upstream MIT copyright and license notice.

## Implemented

- Desktop Mode and Browser Mode use mutually exclusive activity transports. Desktop Mode uses Discord Desktop IPC; Browser Mode routes activity to one selected Discord Web tab through the companion extension.
- The desktop executable includes the Native Messaging host. It registers exact extension origins for detected Chrome, Edge, Brave, Vivaldi, and Firefox profiles, then authenticates the host over loopback TCP with a per-install random token stored with owner-only permissions on Unix.
- The companion [Discord Web Rich Presence Extension](https://github.com/SoufianoDev/Discord-Web-Rich-Presence-Extension) discovers Discord Web tabs, reads the signed-in user ID and display name from Discord Web’s in-memory UserStore, persists the selected target, and supports same-account failover.
- The extension uses Discord Web's undocumented Webpack/Flux activity dispatcher and asset resolver. This integration is experimental and may break when Discord changes its client; it must never fall back to reading tokens, cookies, local storage, messages, or browsing history.
- Native Messaging uses length-prefixed JSON framing. The desktop host validates message sizes and protocol versions; the app validates activity fields before forwarding.
- The upstream Application ID was removed from the bundled catalog and Rust defaults. The fork uses its own build-time Application ID when configured; a user's custom Application ID is stored in settings.
- Browser page titles and Claude chat titles are hidden by default.
- The fork has its own Tauri application identifier and updater feed. Automatic update checks are disabled by default.

## Browser Mode validation and limitations

- CI verifies Rust formatting/tests, the Linux AppImage, extension protocol tests, restricted permissions, JavaScript syntax, and generated Chromium/Firefox packages.
- The Native Messaging host now waits for the desktop app and re-reads its configuration while reconnecting. The extension retries an exited host with persistent alarms and bounded backoff.
- CI does not verify the undocumented Discord Web dispatcher against a live logged-in session. Still required: presence rendering, asset rendering, timestamp behavior, tab-close failover, multi-browser failover, extension/background restart, desktop-app restart, Desktop/Browser transport switching, and Windows browser runtime testing.
- Native Messaging registration is implemented on Linux and Windows only. Firefox Snap/Flatpak may need Mozilla's Native Messaging portal/proxy; macOS is not implemented.
- Account matching and failover use the numeric Discord user ID, not the display name. The extension verifies the selected ID before publishing and invalidates the target if the Discord session changes.

## Linux activity detection follow-up (PR #2)

- Default rules remain limited to the reserved Claude Code entry. Supported apps are suggested from the live process picker only while their processes are running; do not seed every catalog editor into a user's rules.
- GNOME Wayland first probes the existing focused-window backends. If neither is available, the app requests the official GNOME Extensions installation through the Shell D-Bus `InstallRemoteExtension` method for `focused-window-dbus@flexagoon.com`.
- GNOME's native confirmation prompt is mandatory. The app does not sideload or silently enable Shell code. After acceptance, it polls the D-Bus request and retries backend detection. A decline is remembered for the current app run and leaves the process-rule fallback active.
- D-Bus calls use `busctl` when available and `gdbus` as a fallback for non-systemd distributions.
- Other existing Linux backends (Hyprland, Sway, X11 and GNOME Window Calls) remain in place. The process picker filters the app's own PID and known desktop services, crash handlers and renderer helpers. Do not add device-vendor-specific exclusions based only on software installed on one developer's machine.
- Vim and Neovim are catalog editors with title parsing support. Linux-specific Vim executable names (`gvim`, `vim.basic`, `vim.tiny`, `vim.nox`, `vim.gtk3`) are included in the app catalog and resolve to the Vim display name/icon in the live process picker. The focused-window detector can map a foreground Vim/Neovim process group inside a terminal back to the terminal window, but fails closed when the terminal server has multiple PTYs and the active tab cannot be identified unambiguously. They are not pre-added as rules when they are not running.
- If the extension is already installed but disabled, the app calls GNOME Shell's `EnableExtension` D-Bus method rather than asking the user to toggle it manually.
- The GNOME remote install flow is based on the official GNOME Shell D-Bus API and the Focused Window D-Bus extension listed on extensions.gnome.org. The user must approve the native GNOME dialog; this cannot be bypassed safely or officially.

## Security review and release blockers

- Reviewed the Discord RPC path, updater configuration, Tauri capabilities, browser title handling, Claude Code localhost hook, autostart, key network/process/filesystem paths, and frontend entry points. No Discord user-token, cookie, OAuth-user-session, or self-bot flow was found in the reviewed code paths. This is a scoped review, not a guarantee that every dependency or file is vulnerability-free.
- The Claude Code HTTP hook binds to `127.0.0.1`, requires JSON, and rejects requests with an `Origin` header. It still has no per-install authentication token; another local process running as the same user can spoof events.
- The updater public key is still inherited from upstream. Do not publish signed releases until a fork-owned key is configured and verified end to end.
- `RELEASE_BLOCKED.md` is intentional. The release workflow fails while it exists.
- Upstream [Issue #5](https://github.com/Joao-Camilo-Mallmann/Better-Rich-Presence-For-Discord/issues/5) about the original hard-coded Application ID remains unanswered. Do not claim Discord has approved this fork or guarantee that account enforcement is impossible.

## Validation

Run the combined checks once after the final source changes:

```sh
bun install --frozen-lockfile
bun run build
cd src-tauri
cargo fmt --all --check
cargo test --locked
```

The GitHub Actions workflow `.github/workflows/verify.yml` runs the frontend build and Rust checks on this branch.

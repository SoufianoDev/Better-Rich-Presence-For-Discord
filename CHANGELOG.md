# Changelog

## 1.1.0

Everything that changed since [v1.0.0](https://github.com/Joao-Camilo-Mallmann/Better-Rich-Presence-For-Discord/releases/tag/v1.0.0).

### New

- **Linux support.** Focused-window, running-app, and idle detection on X11, GNOME Wayland, Hyprland, and Sway, with a process-scan fallback. Ships as `.deb`, `.rpm`, and `.AppImage`, with a tray menu and login autostart. Settings shows the detection backends in use and a setup hint when detection is degraded.
- **Claude Code integration.** One-click connect in Settings installs local HTTP hooks (loopback only). The presence shows the chat title, model, and git branch, supports several chats with session pinning, and expires on its own when a session ends.
- **In-app updates.** The app checks GitHub for a newer signed release 15 seconds after startup and every 24 hours, then offers **Update now** in a banner, the tray menu, and Settings. Automatic checks can be turned off.
- **Presence mode selector.** Choose between Dynamic (follow the focused app) and Priority list in the Apps view. Claude Code is an entry in the priority list.
- **Programming language badges.** Editor presences show the workspace and a language icon for the open file.
- **Browser detection.** Browsers that share an executable with their upstream (Helium, Opera GX, Tor Browser, LibreWolf, Chromium) are told apart by window title and executable path. Safari and more executable aliases were added.
- **System tray.** A tray icon with status and quick actions, and start minimized with `--minimized`.

### Improved

- **Discord shows what the preview shows.** The app name goes in the details line, member lists read "Playing <app>", and large images always resolve to a catalog icon instead of a blank.
- **Full-color icons.** Every catalog icon was regenerated from theSVG with variants that stay readable on dark backgrounds. The catalog grew from 286 to 294 apps.
- **Reorganized main window.** New status band, toggles, and a cleaner Apps, Dashboard, and Settings layout.
- **Faster UI.** React 19.3 with the React Compiler on Vite 8; renders over the same scripted interactions dropped from 107 to 41.
- **Readable logs.** Structured, colored backend logs filtered by environment variables.

### Fixed

- Idle thresholds above one minute never triggered, on every OS.
- Retry threads leaked while Discord was closed; exactly one client is kept alive now, and the Discord user is reported again after a reconnect.
- Opening the app's own window cleared the Discord presence.
- Window titles that only repeat the process name were shown as the activity.
- Windows autostart could register a development build and open a blank window at sign-in.
- The segmented control became unreachable by keyboard when no option matched.

### Project

- Released under the MIT License, with a contributor guide.
- New landing page built around real app screenshots, plus seven guides under `/guides/`.
- The Iconify dependency was removed; `icon_url` in `apps.json` is the single icon source.
- Release workflow that builds signed Windows and Linux packages into a draft GitHub release.

### Upgrading from 1.0.0

Version 1.0.0 has no update check. Install 1.1.0 by hand once; later versions arrive through the in-app update.

# Proposal

## Why

Focusing the Better Rich Presence window clears the user's Discord status. Activity detection hides the app's own window, and the watcher reports that as "no active window", so the engine clears the presence immediately; returning to the previous app then waits for the settle delay and often for the rate limit as well. Opening the app to look at the Status Preview therefore wipes the very thing the user came to see.

## What Changes

- While the app's own window has focus, the watcher keeps the last reported application instead of reporting that no window is active. No event is sent to the engine, so the presence and the Status Preview stay as they were.
- The Linux detector and the Windows watcher distinguish "our own window is focused" from "no window is focused".
- A real loss of focus (no window, desktop, lock screen) still clears the presence as before.
- In Max Priority Mode the running rule app is otherwise re-reported with a title taken from another of its windows (or its process name) while the app's own window has focus; the last reported window is kept in that case too. A different rule app is still reported, so a higher-priority rule can take over.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `linux-activity-detection`: the "Self exclusion" requirement now keeps the previously reported application while the app's own window has focus, instead of reporting no focused window.
- `presence-display`: adds a requirement that the presence is kept while the app's own window has focus, on every platform.

## Impact

- `src-tauri/src/domain/window_focus.rs` (new): pure rule that decides whether the last reported window is kept.
- `src-tauri/src/services/watcher.rs`: applies the rule in the polling loop; Windows helper that tells whether the foreground window belongs to this process.
- `src-tauri/src/services/linux/mod.rs`: window identification returns whether the focused window is the app's own; the detector exposes that for the current tick.
- No change to the engine, Tauri commands, events, payloads, settings, or the frontend.

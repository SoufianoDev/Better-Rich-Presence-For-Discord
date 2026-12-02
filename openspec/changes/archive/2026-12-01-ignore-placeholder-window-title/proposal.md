# Proposal

## Why

When activity detection cannot read a real window title (Linux process-scan fallback on GNOME Wayland without a focus extension, Windows Max Priority mode without a visible window) it reports the process name as the title. The engine parses that placeholder as real content, so an editor shows `Visual Studio Code · code` / `Working on code` and other apps show the process name as their activity. The process name is not a workspace, a file, or a title, and the result misleads the user into thinking detection works.

## What Changes

- A window title that only repeats the detected process name (case-insensitive, ignoring a trailing `.exe`) is treated as if no title was available when the presence is built.
- Editors and IDEs in that situation show the app name alone with the generic activity line, with no workspace, file, or language badge.
- Apps outside the catalog show `Active` instead of the process name as `state`.
- Rule templates render `{title}` as empty text instead of the process name.
- Browser forks are identified from their executable path instead of being mistaken for the browser named by the placeholder title.
- Activity detection itself is unchanged: adapters keep reporting the process name as the title, so window-change tracking and logs stay as they are.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `presence-display`: adds a requirement that a title repeating the process name is ignored when building generated and rule presences.

## Impact

- `src-tauri/src/domain/presence.rs`: new pure rule that decides whether a title carries information.
- `src-tauri/src/services/engine.rs`: applies the rule once, where a detection event becomes the engine's window snapshot.
- No change to Tauri commands, events, payloads, settings, or the frontend.

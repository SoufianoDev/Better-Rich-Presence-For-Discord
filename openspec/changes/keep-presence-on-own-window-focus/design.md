# Design

## Context

See `proposal.md` for the motivation. Both detectors already filter the app's own window, but they return the same `None` as for "nothing focused": `LinuxDetector::identify` returns `None` for the own PID or own process name, and `win32::get_foreground_window_info` returns `None` for the own executable name. The watcher turns any `None` into an empty `WindowChanged` event, which the engine treats as "no active app".

Another change in flight edits `services/engine.rs`, so this change must stay out of that file.

## Goals / Non-Goals

**Goals:**

- Tell "own window focused" apart from "no window focused" in the detectors.
- Keep the last reported application in the watcher while the own window has focus.

**Non-Goals:**

- A grace period before clearing on a real loss of focus (overview, desktop, lock screen).
- Any change to the engine or to how presences are built.

## Decisions

### The watcher keeps the last window; the engine is not told

The decision is a pure rule, `domain::window_focus::keeps_last_window(own_window_focused, last_process, observed_process)`: keep the last window when the own window has focus, something was reported before, and the tick observed either nothing or the same process. The same-process case covers Max Priority Mode, where the detector cannot see the rule app's focused window and falls back to another window's title or the process name; a different process is still reported so a higher-priority rule can take over. When the rule says keep, the watcher skips the tick: no event, and `last_process_name` / `last_exe_path` / `last_window_title` stay as they are. Returning to the same window then produces no event either, so the presence and its timestamp continue untouched; a different window produces the normal `WindowChanged`.

Alternative considered: send a new "own window focused" event and let the engine decide. Rejected: it changes the engine and the event contract for a case where the engine has nothing to do.

### Linux: identification returns a three-way result

`identify` becomes a free function returning `App(DetectedWindow)`, `Own`, or `Unknown`, so it can be unit-tested without building a detector (which probes D-Bus). `backend_foreground` rewrites an `own_window_focused` flag on every query (it is also cleared in `tick()`), and the watcher reads it through `LinuxDetector::own_window_focused()`. The process-scan fallback never sets it, since it has no focus information.

### Windows: a separate foreground-PID check

`win32::own_window_focused()` compares the foreground window's PID with `std::process::id()`, so `get_foreground_window_info` and `get_priority_window_info` keep their signatures. `get_foreground_window_info` gets the same PID check before its name-based filter, which also skips the process refresh for our own window.

## Risks / Trade-offs

- [The previous application closes while the app's own window has focus; the presence keeps showing it] → It corrects itself on the next focus change. Accepted: the alternative is the status disappearing whenever the app is opened.
- [On Windows the foreground window is queried twice per tick; focus can move between the two calls] → At worst one tick reports the wrong state and the next tick corrects it.
- [The Windows helper cannot be compiled on the Linux development machine] → It reuses the exact Win32 calls already used in `get_foreground_window_info`; verify with a Windows build before release.

# Tasks

## 1. Detectors

- [x] 1.1 Linux: make window identification a free function returning `App` / `Own` / `Unknown`, with unit tests for own PID, own process name, unknown window, and a regular app; verify with `cargo test identify_`
- [x] 1.2 Linux: record `Own` per tick in `LinuxDetector` and expose `own_window_focused()`; verify `cargo test` in `src-tauri/` passes
- [x] 1.3 Windows: add `win32::own_window_focused()` comparing the foreground window's PID with the current process, and the same PID check in `get_foreground_window_info`; verify by code review against the calls in `get_foreground_window_info` (no Windows toolchain on the development machine)

## 2. Watcher

- [x] 2.0 Add the pure rule `domain::window_focus::keeps_last_window` with unit tests for nothing observed, same app observed, different app observed, own window not focused, and nothing reported yet; verify with `cargo test window_focus`
- [x] 2.1 Skip the tick (no event, last window kept) when the rule says keep, with one debug line per stretch; verify in the running app that focusing the app window logs no `No active window detected` / `Clearing presence`

## 3. Verification

- [x] 3.1 Run `cargo test` in `src-tauri/` and confirm it passes
- [ ] 3.2 Manual check on Linux: focus an editor, focus the app window, return to the editor; the log shows no clear and no new settle for the same window
- [ ] 3.3 Manual check on Windows: same steps on a Windows build

## 4. Documentation

- [x] 4.1 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise) — added `window_focus.rs` to the migration-status list of `domain/` files

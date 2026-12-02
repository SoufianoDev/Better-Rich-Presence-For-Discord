# Design

## Context

See proposal.md for the motivation. Two adapters produce the placeholder today:

- Linux `LinuxDetector::foreground_window` and `priority_window` (`src-tauri/src/services/linux/mod.rs`) set `title` to the process name when no backend can supply one.
- Windows `win32::get_priority_window_info` (`src-tauri/src/services/watcher.rs`) falls back to the selected process name when no window is found.

The engine receives the title through `EngineEvent::WindowChanged`, stores it in a `WindowSnapshot`, and reads it from there for browser-fork disambiguation (`resolve_window_effective_name`) and for `extract_editor_context`, `build_presence_from_rule`, and `build_fallback_presence` inside `PresenceEngine::resolve_window_presence`.

## Goals / Non-Goals

**Goals:**

- One rule, in one place, that covers both platforms and every presence builder.
- A pure function that is unit-tested without Tauri or a desktop session.

**Non-Goals:**

- Changing what the detection adapters report, or the `linux-activity-detection` spec.
- Detecting the open file or language without a window title.
- Changing the text shown for genuinely bare titles (for example `Visual Studio Code` with no folder open).

## Decisions

### Normalize in the engine, not in the adapters

`meaningful_window_title(process_name, window_title) -> &str` lives in `src-tauri/src/domain/presence.rs` and returns `""` when the title only repeats the process name. The engine applies it in `WindowSnapshot::from_detection`, the single place where a detection event becomes a snapshot, using the raw detected process name (not the effective name after alias and browser-fork resolution, because the adapters build the placeholder from the raw name). Every reader of the snapshot then sees the normalized title: the presence builders, the window label, and browser-fork disambiguation, where a placeholder such as `chromium` would otherwise win over the executable path and hide a fork.

Alternative considered: normalize inside `resolve_window_presence` only. Rejected because `resolve_window_effective_name` reads the same title, and each new reader would have to remember the rule.

Alternative considered: make the adapters send an empty title. Rejected because it touches two OS-specific adapters and the `linux-activity-detection` spec, changes the watcher's change detection and debug logs, and leaves the engine exposed to any future adapter that repeats the convention.

Alternative considered: special-case editors inside `parse_editor_title`. Rejected because the parser does not know the process name, and the same defect shows for catalog-less apps and `{title}` templates.

### Comparison rule

Both values are trimmed, a trailing `.exe` is removed case-insensitively, and the remainders are compared case-insensitively. An empty process name never matches, so a real title is never dropped when the process is unknown. The domain function does its own normalization instead of importing `normalize_process_name` from `services/engine.rs`, because `domain/` must not depend on `services/`.

## Risks / Trade-offs

- [A real window whose whole title equals its process name, such as Zed with a project named `zed` and no file open, loses its workspace line] → Accepted: the case is rare, and showing the app name alone is still correct.
- [`{file}` in a custom rule keeps its existing no-title text (`No file open` for editors, `Active` otherwise)] → Unchanged behavior for bare titles; out of scope here.

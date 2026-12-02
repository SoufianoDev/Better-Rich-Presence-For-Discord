# Tasks

## 1. Domain Rule

- [x] 1.1 Add `meaningful_window_title(process_name, window_title)` to `src-tauri/src/domain/presence.rs`, returning `""` when the title only repeats the process name (trimmed, case-insensitive, ignoring a trailing `.exe`); verified by unit tests in the same file covering `code`/`code`, `Code.exe`/`code.exe`, a real title, an empty title, and an empty process name

## 2. Engine Integration

- [x] 2.1 Add `WindowSnapshot::from_detection` in `src-tauri/src/services/engine.rs`, applying `meaningful_window_title` with the raw detected process name, and build the snapshot through it when a `WindowChanged` event arrives; verified by engine unit tests for the editor, catalog-less app, `{title}` rule, browser-fork, and real-title scenarios in the spec delta

## 3. Verification

- [x] 3.1 Run `cargo test --manifest-path src-tauri/Cargo.toml` and confirm it passes
- [x] 3.2 Run `openspec validate "ignore-placeholder-window-title"` and confirm it passes

## 4. Documentation

- [x] 4.1 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise) — N/A: no convention, workflow, or reference doc changed

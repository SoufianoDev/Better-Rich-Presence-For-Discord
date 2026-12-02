# Tasks

## 1. Domain Rule

- [x] 1.1 Make `claude_code_takes_precedence` in `src-tauri/src/domain/claude_code.rs` take the presence mode and add the Claude Code host list; verified by unit tests written first for focused editor, browser, unlisted app, Claude desktop, terminal below and above the entry, disabled entry, missing entry, no app in focus, and no detection, plus the unchanged Priority list cases

## 2. Engine

- [x] 2.1 Pass `priority_mode_enabled` from `shown_claude_session` in `src-tauri/src/services/engine.rs`
- [x] 2.2 Drop a queued Claude Code update when a window presence takes over
- [x] 2.3 Keep the override flag while idle so an ended session is not restored on resume

## 3. User-facing Text

- [x] 3.1 Update the mode line in `src/pages/Apps.tsx` and the "Show active sessions" help in `src/pages/Settings.tsx`
- [x] 3.2 Update the Dynamic mode and "Show active sessions" statements in `public/guides/claude-code-discord-status/index.html`

## 4. Verification

- [x] 4.1 Run `cargo test --manifest-path src-tauri/Cargo.toml` and confirm it passes
- [x] 4.2 Run `bun run compiler:check` and `npm run build` and confirm they pass
- [x] 4.3 Run `openspec validate "dynamic-mode-claude-code-focus"` and confirm it passes
- [ ] 4.4 Manual check in the running app: in Dynamic mode with a live session, focus a browser, then the Claude app, and confirm Discord follows

## 5. Documentation

- [x] 5.1 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise) — N/A: no convention, workflow, or reference doc changed

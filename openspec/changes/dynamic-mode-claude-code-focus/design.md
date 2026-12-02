# Design

## Context

`claude_code_takes_precedence(rules, window_app)` ranks a Claude Code session against the app window detection selected. In Priority list mode that app is the highest-ranked running app, so list order is the right comparison. In Dynamic mode it is the focused app, and the same comparison overrides focus.

## Goals / Non-Goals

**Goals:** Dynamic follows focus even while Claude Code runs; Claude Code still appears while the user is in it.

**Non-Goals:** changing Priority list mode, the settings schema, or detecting which terminal tab runs Claude Code.

## Decisions

- **Hosts are the Claude desktop app and terminals.** Hook events do not identify a window, so the focused process name is the only signal. Alternative considered: show Claude Code in Dynamic only when its own window is focused; rejected because the CLI has no window and would never appear.
- **Editors are not hosts.** Claude Code may run in an editor's integrated terminal, but the window in focus is the editor, and treating editors as hosts would replace the editor presence whenever any session is alive. Users who prefer Claude Code there can use Priority list mode.
- **List order still applies to terminals** in Dynamic mode, so a terminal ranked above Claude Code wins as before.
- **No window reported yet keeps the session visible** in both modes, so Claude Code works where window detection is unavailable (some Wayland desktops). Once detection works, "no app in focus" in Dynamic shows no session.
- **Pending Claude Code updates are dropped on leaving.** Hook events arrive constantly, so one is nearly always queued; flushing it would restart the 15-second window and delay the focused app.
- **The override flag survives while idle.** Clearing it without replacing the saved pre-idle presence made the ended session return on resume; keeping it sends resume through the window restore path.

## Risks / Trade-offs

- [A terminal outside the host list shows itself instead of Claude Code] → the list covers the common Windows, macOS, and Linux terminals and is one constant.
- [A focused terminal shows Claude Code even if the session runs elsewhere] → same as before, now limited to terminals and the Claude app.
- [On the Linux process-scan fallback the "focused" app is a guess] → the session may be hidden behind a guessed app, consistent with how Dynamic already behaves there.

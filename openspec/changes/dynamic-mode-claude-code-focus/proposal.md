# Proposal

## Why

In Dynamic mode Discord should show the app in focus, but an active Claude Code session stays on Discord whatever window the user switches to. The precedence rule only looks at the Claude Code entry's position in the Apps list, never at the presence mode. The entry is created near the top of the list, and apps without a rule can never be ranked above it, so the presence looks stuck on Claude Code.

## What Changes

- In Dynamic mode a Claude Code session is shown only while the focused window can host Claude Code: the Claude desktop app or a terminal. Any other focused app, including editors and apps without a rule, shows its own presence.
- Within Dynamic mode the Apps list still decides between Claude Code and a terminal ranked above it, and a disabled Claude Code entry still never shows.
- Priority list mode is unchanged.
- When the user leaves Claude Code for another app, a queued Claude Code update is dropped so it cannot delay that app by another rate-limit window.
- A session that ends or expires while the user is idle no longer comes back when they return.
- Settings help, Apps text, and the Claude Code guide describe the new behavior.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `claude-code-integration`: precedence depends on the presence mode.
- `main-window`: the Presence mode selector defines how Dynamic treats Claude Code sessions.

## Impact

- `src-tauri/src/domain/claude_code.rs`: precedence rule and the list of Claude Code hosts.
- `src-tauri/src/services/engine.rs`: passes the mode; pending and idle handling.
- `src/pages/Apps.tsx`, `src/pages/Settings.tsx`: text only.
- `public/guides/claude-code-discord-status/index.html`: text only.
- No change to Tauri commands, events, payloads, or stored settings.

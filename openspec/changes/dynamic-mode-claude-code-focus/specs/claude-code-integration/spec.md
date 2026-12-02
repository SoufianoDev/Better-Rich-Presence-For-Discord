## MODIFIED Requirements

### Requirement: Session tracking, precedence, and auto-expiry
The system SHALL track concurrent Claude Code sessions by `session_id` and restore normal app detection when sessions end, expire, or integration is disabled. Whether the most recently active session replaces the window presence SHALL depend on the presence mode. In Priority list mode it SHALL follow the position of the Claude Code entry (`process_name` `claude_code`) in the Apps priority list. In Dynamic mode the session SHALL be shown only while the focused app can host Claude Code (the Claude desktop app or a terminal) and has no enabled rule ranked above the Claude Code entry. In both modes a disabled entry SHALL never show a session, and an enabled entry SHALL show one while window detection has not reported any window.

#### Scenario: Active session overrides window detection
- **WHEN** Priority list mode is selected, `claude_code_enabled` is `true`, a Claude Code session is active, and the app selected by window detection has no enabled rule ranked above the Claude Code entry
- **THEN** the engine publishes the Claude Code presence (`details: "Claude Code"`, `large_image` resolved to `claude.png`, `large_text: "Claude Code"`, `timestamp` set to session start)

#### Scenario: Higher-ranked app wins over Claude Code
- **WHEN** Priority list mode is selected, a Claude Code session is active, and the selected window app is `code` whose enabled rule is ranked above the Claude Code entry
- **THEN** the engine publishes the Visual Studio Code window presence
- **AND** when the selected window app changes to an app ranked below the Claude Code entry, the Claude Code presence is published again

#### Scenario: Dynamic mode follows focus away from Claude Code
- **WHEN** Dynamic mode is selected, a Claude Code session is active, the Claude Code entry is first in the Apps list, and the user focuses Firefox, Visual Studio Code, or an app with no rule
- **THEN** the engine publishes that app's window presence
- **AND** later hook events of the session do not replace it, and an update of the session still queued by the rate limit is dropped

#### Scenario: Dynamic mode shows Claude Code in its host
- **WHEN** Dynamic mode is selected, a Claude Code session is active, and the user focuses the Claude desktop app or a terminal with no enabled rule ranked above the Claude Code entry
- **THEN** the engine publishes the Claude Code presence

#### Scenario: Dynamic mode with no app in focus
- **WHEN** Dynamic mode is selected, a Claude Code session is active, and window detection reports that no app is in focus
- **THEN** the Claude Code presence is not published

#### Scenario: Mode switched during a session
- **WHEN** the user switches from Priority list to Dynamic while a Claude Code session is shown and Firefox is the app in focus
- **THEN** the engine replaces the Claude Code presence with the window presence without waiting for another hook event

#### Scenario: Session ends while idle
- **WHEN** the last Claude Code session ends or expires while the user is idle, and the user becomes active again
- **THEN** the engine restores the window presence, not the ended session

#### Scenario: Disabled Claude Code entry
- **WHEN** the Claude Code entry in the Apps list is disabled
- **THEN** Claude Code sessions never replace the window presence

#### Scenario: Claude Code entry is created
- **WHEN** the app starts and the saved Apps list has no Claude Code entry and no rule for the Claude Code CLI process (`claude`, `claude.exe`, `claude-code`, `claude-code.exe`)
- **THEN** an enabled Claude Code entry is inserted at position 1

#### Scenario: Existing Claude rule becomes the Claude Code entry
- **WHEN** the app starts and the saved Apps list has a rule for process `claude` at position 2, disabled or enabled
- **THEN** that rule is replaced in place by the Claude Code entry, keeping position 2 and its enabled state

#### Scenario: Session end restores desktop window presence
- **WHEN** a `SessionEnd` event closes the last active Claude Code session
- **THEN** the engine immediately restores presence from the latest cached window snapshot

#### Scenario: Inactivity auto-expiry
- **WHEN** a waiting Claude Code session receives no hook events for `claude_code_timeout_minutes` (default 5 minutes), or an in-flight session receives no events for the safety timeout (`max(timeout * 2, 15)` minutes)
- **THEN** the engine prunes the expired session and restores the latest cached window presence

#### Scenario: Disabling in Settings restores window detection
- **WHEN** the user turns off `claude_code_enabled` while a Claude Code session is active
- **THEN** the engine immediately restores normal window-based presence

#### Scenario: Rapid hook bursts do not stall the engine
- **WHEN** multiple hook events arrive within Discord's 15-second rate-limit window
- **THEN** the engine coalesces pending updates without blocking its event loop and publishes the latest state once the rate-limit window elapses

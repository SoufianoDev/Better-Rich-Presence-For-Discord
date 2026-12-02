## MODIFIED Requirements

### Requirement: Windows startup registry entry formatting and MSConfig respect
When Windows login autostart is enabled, the `HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Run` entry named `"Better Rich Presence"` SHALL store a double-quoted executable path followed by `--minimized`, and SHALL preserve any user-disabled state recorded in `StartupApproved\Run` (MSConfig / Task Manager Startup Apps). Which executable is registered is defined by the `windows-autostart` capability.

#### Scenario: Path with spaces is quoted
- **WHEN** autostart is synchronized for `C:\Users\Example User\AppData\Local\Better Rich Presence\better-rich-presence.exe`
- **THEN** the `Run` value equals `"C:\Users\Example User\AppData\Local\Better Rich Presence\better-rich-presence.exe" --minimized`

#### Scenario: Disabled in MSConfig or Task Manager
- **WHEN** the user has disabled `"Better Rich Presence"` in Task Manager Startup Apps or MSConfig (`StartupApproved\Run`)
- **THEN** synchronizing autostart does not overwrite or re-enable `StartupApproved\Run`

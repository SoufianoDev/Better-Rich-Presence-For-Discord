## MODIFIED Requirements

### Requirement: Settings view
The Settings view SHALL group settings under Startup, Claude Code, When you're away, Timing, Updates and Activity detection, with a plain-language label and help text for each setting. Idle time and idle message are shown only while idle detection is on. The presence mode is not set here.

#### Scenario: Idle detection off
- **WHEN** idle detection is off
- **THEN** the idle time and idle message fields are hidden

#### Scenario: Updates group
- **WHEN** the user opens the Updates group
- **THEN** it shows the running version, the update state, a "Check now" or "Update now" button, and the "Check for updates" switch

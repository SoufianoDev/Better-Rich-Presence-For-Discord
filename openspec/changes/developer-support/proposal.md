## Why

Better Rich Presence is developed by its original maintainer and contributors. Users currently have no consistent place in the desktop app to discover the people and repositories behind the project.

A support request should not favor Browser Mode or interrupt users. It should recognize the original maintainer and contributors in a balanced, optional way.

## What Changes

- Add a permanent Support the Developers section to Settings.
- Identify João Camilo Mallmann as the original creator and maintainer.
- Identify SoufianoDev as a contributor and Browser Mode developer.
- Link to both developer profiles, the original desktop repository, and the companion extension repository.
- Show a small, non-modal reminder only after three separate application sessions successfully connect to Discord.
- Offer Maybe later (snooze for 30 days) and Don't show again (permanent dismissal).
- Keep the reminder and all support links optional.
- Store usage counters and reminder preferences locally; do not inspect or verify GitHub follows or stars.

## Capabilities

### New Capabilities
- `developer-support`: developer credits, repository links, and optional support reminder.

## Impact

- Backend settings: add local usage count, snooze timestamp, and permanent-dismissal state.
- Frontend: Settings support section, a small reminder component, and session-count tracking.
- No GitHub authentication, telemetry, or remote account checks are added.

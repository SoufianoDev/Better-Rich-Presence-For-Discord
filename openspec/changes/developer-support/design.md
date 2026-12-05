## Context

The desktop application persists user settings through the existing Tauri settings store. The UI already has a Settings page with grouped sections. No GitHub account connection is present or needed for this feature.

## Goals

- Give the original maintainer and contributors fair, accurate recognition.
- Make support links easy to find at any time.
- Ask for support only after the application has delivered successful use.
- Avoid modal interruptions and repeated prompts.

## Decisions

- **Permanent Settings section.** Add a Support the Developers group with two contributor entries and links to each profile and the relevant repositories.
- **Accurate roles.** João is the original creator and maintainer. SoufianoDev is a contributor and Browser Mode developer.
- **Count successful sessions locally.** Increment a local counter at most once per app process, and only after Discord RPC reports a successful connection while sharing is enabled.
- **Show after three sessions.** The reminder is eligible after three successful app sessions, not after three renders or reconnect attempts.
- **Use a non-modal reminder.** Display a compact card in the Now view so it does not block work.
- **Snooze for 30 days.** Maybe later stores a local Unix-millisecond timestamp. Don't show again sets a permanent local dismissal flag.
- **No verification or telemetry.** Do not sign in to GitHub, inspect stars/follows, or send usage data to an external service.
- **Keep links neutral.** Provide direct links to developer profiles and repositories. Do not make a star or follow a condition of use.

## Risks / Trade-offs

- [A user may run the app for a long time] → count one successful connection per process, not every reconnect, so the threshold reflects distinct sessions.
- [A clock change can affect snoozing] → use a local timestamp only for reminder timing; the permanent section remains available.
- [Settings are edited in another component] → keep support fields out of the generic editable-key list so saving unrelated settings cannot overwrite usage state.

## Non-Goals

- Requiring or verifying GitHub follows or stars.
- Showing contributor statistics or profile avatars.
- Collecting analytics or usage telemetry.
- Displaying a modal support prompt.

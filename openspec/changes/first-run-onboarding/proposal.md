## Why

New users currently enter the main application without a guided introduction to the Discord connection or the built-in Application ID. The existing custom Application ID setting is useful, but users may mistake it for a mandatory setup step or assume they must create their own Discord application before using the app.

The application should preserve the upstream desktop-first experience: official releases work with the Application ID configured by the project at build time, while configuring a personal Application ID remains optional.

## What Changes

- Add a first-run guide shown only when a fresh installation has no saved application settings.
- Explain what Better Rich Presence does and that Discord Desktop must be running and signed in for the current RPC integration.
- Explain that official releases already include the fork's built-in Discord Application ID and require no Developer Portal setup.
- Explain that users may optionally configure an Application ID they own in Settings.
- Include a concise walkthrough for finding an Application ID in Discord Developer Portal without requesting a Bot Token, Client Secret, password, or account token.
- Preserve existing installations without showing onboarding after an update.
- Keep Desktop Mode as the default; onboarding does not request Browser Mode setup.

## Capabilities

### New Capabilities
- `application-onboarding`: first-run introduction and optional Application ID guidance.

### Modified Capabilities
- `main-window`: display a blocking, dismissible first-run guide over the main application until the user completes or skips it.

## Impact

- Frontend: `src/App.tsx`, new `src/components/FirstRunGuide.tsx`, and `src/types.ts`.
- Backend settings: add a backward-compatible onboarding completion flag in `src-tauri/src/models/types.rs`.
- Documentation: clarify the built-in and personal Application ID behavior in `README.md`.
- No change to Discord RPC transport, Application ID build-time injection, Browser Mode, or extension behavior.

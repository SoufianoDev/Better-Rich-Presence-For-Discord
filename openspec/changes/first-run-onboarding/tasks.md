## 1. OpenSpec

- [x] 1.1 Add the proposal, design, and capability delta for first-run onboarding
- [x] 1.2 Define backward-compatible behavior for existing settings

## 2. Backend settings

- [x] 2.1 Add a persisted `onboarding_completed` setting with a fresh-install default of `false`
- [x] 2.2 Treat the missing field in existing valid settings as completed
- [x] 2.3 Add serialization/default regression tests

## 3. Frontend onboarding

- [x] 3.1 Add the accessible four-step `FirstRunGuide` dialog
- [x] 3.2 Explain Discord Desktop requirements and the built-in Application ID
- [x] 3.3 Explain optional personal Application ID setup and link to Developer Portal
- [x] 3.4 Save completion and skip actions through the existing settings update flow
- [x] 3.5 Keep Desktop Mode selected and do not initiate Browser Mode setup

## 4. Documentation

- [x] 4.1 Clarify in README that official fork releases use the fork's built-in Application ID and that a personal ID is optional
- [x] 4.2 Confirmed `docs/Releasing.md` already documents that local builds without a built-in ID require a personal ID

## 5. Verification

- [x] 5.1 Run Rust unit tests for settings defaults and legacy deserialization (GitHub Actions)
- [x] 5.2 Run `bun run build` (GitHub Actions)
- [x] 5.3 Run `bun run compiler:check` (GitHub Actions)
- [ ] 5.4 Manually verify fresh-install onboarding, skip, completion, and upgrade migration
- [x] 5.5 Run the relevant GitHub Actions checks on Ubuntu and Windows

## 6. Documentation

- [x] 6.1 N/A — no repository conventions or workflows changed

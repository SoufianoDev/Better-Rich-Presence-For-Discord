## 1. OpenSpec

- [x] 1.1 Add the proposal, design, and capability delta for first-run onboarding
- [x] 1.2 Define backward-compatible behavior for existing settings

## 2. Backend settings

- [ ] 2.1 Add a persisted `onboarding_completed` setting with a fresh-install default of `false`
- [ ] 2.2 Treat the missing field in existing valid settings as completed
- [ ] 2.3 Add serialization/default regression tests

## 3. Frontend onboarding

- [ ] 3.1 Add the accessible four-step `FirstRunGuide` dialog
- [ ] 3.2 Explain Discord Desktop requirements and the built-in Application ID
- [ ] 3.3 Explain optional personal Application ID setup and link to Developer Portal
- [ ] 3.4 Save completion and skip actions through the existing settings update flow
- [ ] 3.5 Keep Desktop Mode selected and do not initiate Browser Mode setup

## 4. Documentation

- [ ] 4.1 Clarify in README that official fork releases use the fork's built-in Application ID and that a personal ID is optional
- [ ] 4.2 Ensure local development build guidance remains accurate

## 5. Verification

- [ ] 5.1 Run Rust unit tests for settings defaults and legacy deserialization
- [ ] 5.2 Run `npm run build`
- [ ] 5.3 Run `npm run compiler:check`
- [ ] 5.4 Manually verify fresh-install onboarding, skip, completion, and upgrade migration
- [ ] 5.5 Run the relevant GitHub Actions checks

## 6. Documentation

- [ ] 6.1 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise)

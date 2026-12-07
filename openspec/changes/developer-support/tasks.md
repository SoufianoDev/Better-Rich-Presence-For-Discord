## 1. OpenSpec

- [x] 1.1 Add the proposal, design, and capability delta
- [x] 1.2 Specify non-modal and optional reminder behavior

## 2. Backend settings

- [x] 2.1 Persist successful connected-session count
- [x] 2.2 Persist the 30-day reminder snooze timestamp
- [x] 2.3 Persist permanent reminder dismissal
- [x] 2.4 Add defaults and legacy-settings regression tests

## 3. Settings support section

- [x] 3.1 Add João's profile and original repository links
- [x] 3.2 Add SoufianoDev's profile and extension repository links
- [x] 3.3 Use accurate and balanced contributor role descriptions

## 4. Optional reminder

- [x] 4.1 Count at most one successful Discord connection per app process
- [x] 4.2 Show a compact reminder after three successful sessions
- [x] 4.3 Implement 30-day Maybe later snooze
- [x] 4.4 Implement permanent Don't show again dismissal
- [x] 4.5 Keep the reminder non-modal and optional

## 5. Verification

- [x] 5.1 Run Rust tests and legacy settings deserialization tests
- [x] 5.2 Run `bun run build`
- [x] 5.3 Run `bun run compiler:check`
- [x] 5.4 Run the GitHub Actions verification workflow
- [ ] 5.5 Manually verify the reminder threshold, session counting, snooze, and dismissal behavior against [docs/SupportReminderManualVerification.md](../../../docs/SupportReminderManualVerification.md)

## 6. Documentation

- [x] 6.1 Add a reproducible manual verification checklist for session counting, reminder persistence, and developer credits

## 1. OpenSpec

- [x] 1.1 Add the proposal, design, and capability delta
- [x] 1.2 Specify non-modal and optional reminder behavior

## 2. Backend settings

- [ ] 2.1 Persist successful connected-session count
- [ ] 2.2 Persist the 30-day reminder snooze timestamp
- [ ] 2.3 Persist permanent reminder dismissal
- [ ] 2.4 Add defaults and legacy-settings regression tests

## 3. Settings support section

- [ ] 3.1 Add João's profile and original repository links
- [ ] 3.2 Add SoufianoDev's profile and extension repository links
- [ ] 3.3 Use accurate and balanced contributor role descriptions

## 4. Optional reminder

- [ ] 4.1 Count at most one successful Discord connection per app process
- [ ] 4.2 Show a compact reminder after three successful sessions
- [ ] 4.3 Implement 30-day Maybe later snooze
- [ ] 4.4 Implement permanent Don't show again dismissal
- [ ] 4.5 Keep the reminder non-modal and optional

## 5. Verification

- [ ] 5.1 Run Rust tests and legacy settings deserialization tests
- [ ] 5.2 Run `bun run build`
- [ ] 5.3 Run `bun run compiler:check`
- [ ] 5.4 Run the GitHub Actions verification workflow
- [ ] 5.5 Manually verify the reminder threshold and dismissal behavior

## 6. Documentation

- [ ] 6.1 Update `.agents/AGENTS.md` if conventions or workflows changed (mark N/A otherwise)

## 1. OpenSpec

- [x] 1.1 Add the Browser Mode activation proposal, design, and capability delta
- [x] 1.2 Specify the distinction between browser registration and extension connection

## 2. Settings and status

- [ ] 2.1 Persist the Browser Mode warning acknowledgement
- [ ] 2.2 Expose a refresh operation from the Browser Bridge status hook
- [ ] 2.3 Keep Browser Mode disabled until a live extension connection exists

## 3. Frontend flow

- [ ] 3.1 Add the experimental warning dialog
- [ ] 3.2 Add the extension-not-detected setup dialog
- [ ] 3.3 Add browser-specific installation and troubleshooting instructions
- [ ] 3.4 Add Check again and Continue actions
- [ ] 3.5 Keep Desktop Mode selected on cancellation
- [ ] 3.6 Use Browser Mode naming consistently

## 4. Documentation

- [ ] 4.1 Replace the outdated Beta label with the status supported by current end-to-end test evidence
- [ ] 4.2 Document the current Discord Desktop RPC dependency and same-account requirement

## 5. Verification

- [ ] 5.1 Run Rust tests and verify legacy settings migration
- [ ] 5.2 Run `npm run build`
- [ ] 5.3 Run `npm run compiler:check`
- [ ] 5.4 Test warning acceptance, decline, and persistence
- [ ] 5.5 Test extension connection, disconnected states, and retry
- [ ] 5.6 Test Desktop Mode is unaffected

## 6. Documentation

- [ ] 6.1 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise)

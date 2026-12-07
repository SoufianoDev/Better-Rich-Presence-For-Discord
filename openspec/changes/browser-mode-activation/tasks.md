## 1. OpenSpec

- [x] 1.1 Add the Browser Mode activation proposal, design, and capability delta
- [x] 1.2 Specify the distinction between browser registration and extension connection

## 2. Settings and status

- [x] 2.1 Persist the Browser Mode warning acknowledgement
- [x] 2.2 Expose a refresh operation from the Browser Bridge status hook
- [x] 2.3 Keep Browser Mode disabled until a live extension connection exists

## 3. Frontend flow

- [x] 3.1 Add the experimental warning dialog
- [x] 3.2 Add the extension-not-detected setup dialog
- [x] 3.3 Add browser-specific installation and troubleshooting instructions
- [x] 3.4 Add Check again and Continue actions
- [x] 3.5 Keep Desktop Mode selected on cancellation
- [x] 3.6 Use Browser Mode naming consistently
- [x] 3.7 Require a selected Discord Web tab, live Desktop RPC connection, and verified matching account before activation

## 4. Documentation

- [x] 4.1 Replace the outdated Beta label with the status supported by current end-to-end test evidence
- [x] 4.2 Document the current Discord Desktop RPC dependency and same-account requirement

## 5. Verification

- [x] 5.1 Run Rust tests and verify legacy settings migration (GitHub Actions)
- [x] 5.2 Run `bun run build` (GitHub Actions)
- [x] 5.3 Run `bun run compiler:check` (GitHub Actions)
- [ ] 5.4 Test warning acceptance, decline, and persistence
- [ ] 5.5 Test extension connection, disconnected states, and retry
- [ ] 5.6 Test Desktop Mode is unaffected

## 6. Documentation

- [x] 6.1 Extend the manual verification checklist for selected-tab, account-match, and Desktop-disconnection cases

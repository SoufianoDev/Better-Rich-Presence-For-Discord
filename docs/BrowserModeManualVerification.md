# Browser Mode manual verification

The automated Verify workflow checks the frontend build, React Compiler coverage, Browser Mode status reducer, and Rust tests. It does not run a real browser extension or a Discord RPC session.

Run this checklist on Windows and Linux with Discord Desktop signed in. Test each supported browser that is available on the machine.

## Activation flow

- [ ] Fresh install: Desktop Mode is selected by default.
- [ ] First selection of Browser shows the experimental warning.
- [ ] Choosing Go back closes the warning and leaves Desktop Mode selected.
- [ ] Accepting the warning saves the acknowledgement.
- [ ] With no extension connected, the app keeps Desktop Mode selected and opens the extension setup dialog.
- [ ] The dialog distinguishes registered Native Messaging hosts from active extension connections.
- [ ] Check again refreshes status and reports a newly connected extension.
- [ ] Continue performs a fresh connection check before enabling Browser Mode.
- [ ] A connected extension with no selected Discord Web tab keeps Browser Mode disabled and explains how to select an account.
- [ ] A selected Web account that differs from Discord Desktop is blocked with a clear mismatch status.
- [ ] A selected matching account is still blocked while Discord Desktop RPC is disconnected.
- [ ] After Discord Desktop reconnects, Check again verifies the account and enables Continue only for the matching account.
- [ ] Closing the dialog or choosing Back to Desktop Mode leaves Desktop Mode selected.
- [ ] After the warning has been acknowledged, another activation attempt skips the warning but still checks the extension connection.

## Browser and account behavior

- [ ] Chrome/Chromium: load the unpacked Chromium extension and select the active Discord Web tab.
- [ ] Microsoft Edge: load the same Chromium package and verify Native Messaging.
- [ ] Brave: load the same Chromium package and verify Native Messaging.
- [ ] Vivaldi: load the same Chromium package and verify Native Messaging.
- [ ] Firefox: load the temporary add-on and verify Native Messaging.
- [ ] Select a Discord Web account matching Discord Desktop; verify the selected tab title is published.
- [ ] Select a different Discord Web account; verify publishing is blocked with a clear mismatch status.
- [ ] Close the browser or disable the extension; verify the UI reports the connection loss rather than claiming the extension was uninstalled.
- [ ] Reopen the browser or re-enable the extension; verify the bridge reconnects.
- [ ] Close Discord Desktop; verify Browser Mode does not claim the activity is live and waits for the desktop RPC connection.
- [ ] Switch back to Desktop Mode; verify normal foreground-app detection and publishing still work.

## Security and distribution

- [ ] Confirm the extension does not request or read passwords, account tokens, cookies, messages, or browsing history.
- [ ] Confirm the Firefox temporary add-on is removed by Firefox after restart; this is expected for the unsigned development package.
- [ ] Confirm the setup dialog's GitHub Actions artifact instructions lead to a successful Verify run and both package artifacts.
- [ ] Confirm no macOS Native Messaging support is claimed.

**Current limitation:** Browser Mode remains In Development until this checklist has been completed on the supported platforms and browsers. Automated CI success is not a substitute for this end-to-end verification.

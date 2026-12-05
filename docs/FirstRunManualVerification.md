# First-run onboarding manual verification

The automated Verify workflow covers the frontend build, React Compiler coverage, and Rust settings tests. Run these checks in a desktop build to confirm the actual settings-store lifecycle.

- [ ] Start with a fresh settings store. The four-step guide appears after settings load.
- [ ] Confirm Desktop Mode is selected and no Browser Mode extension setup is initiated.
- [ ] Select Skip guide. The guide closes and does not return after restarting the app.
- [ ] Start with a fresh settings store, complete all four steps, and confirm the guide remains open until the completion setting is saved.
- [ ] Restart the app after completing the guide. The guide does not reappear.
- [ ] Open Settings → Help → Open guide. The guide reopens without resetting saved settings.
- [ ] Upgrade using a valid settings file created before the onboarding field existed. The new guide does not appear.
- [ ] Test an official release build: no personal Application ID is requested.
- [ ] Test a local development build without a build-time Application ID: the guide explains that a personal ID may be needed, and Settings remains available.
- [ ] Confirm neither the guide nor Settings requests a Bot Token, Client Secret, password, or Discord account token.

A failed or malformed existing settings file may fall back to the application's default settings. That case is governed by the existing settings-store recovery behavior and should not be mistaken for a valid legacy settings migration.

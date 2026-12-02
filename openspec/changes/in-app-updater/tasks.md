## 1. Backend

- [x] 1.1 Add `domain/update.rs` (status, transitions, check schedule) with unit tests
- [x] 1.2 Add `application/update.rs` (ports and `UpdateService`) with unit tests
- [x] 1.3 Add `tauri-plugin-updater` and its config, and `infrastructure/updater.rs`
- [x] 1.4 Add `interface/update.rs` (commands, event, notifier) and wire everything in `lib.rs`
- [x] 1.5 Add the `update_check_enabled` setting
- [x] 1.6 Add the tray update item

## 2. Frontend

- [x] 2.1 Add the update types and `useUpdate` hook
- [x] 2.2 Add `UpdateBanner`
- [x] 2.3 Add the Updates group to Settings

## 3. Release

- [x] 3.1 Set the version to `1.1.0` everywhere
- [x] 3.2 Add `scripts/check-release.mjs` and `src-tauri/tauri.release.conf.json`
- [x] 3.3 Add `.github/workflows/release.yml`
- [ ] 3.4 Maintainer: generate the signing key, set `pubkey`, and add the GitHub secrets

## 4. Verification

- [x] 4.1 `cargo test` and `cargo clippy` in `src-tauri/`
- [x] 4.2 `npm run build` and `npm run compiler:check`
- [x] 4.3 `openspec validate in-app-updater --strict`
- [x] 4.4 Local build without a key succeeds
- [x] 4.5 End-to-end check against a local manifest signed with a throwaway key

## 5. Documentation

- [x] 5.1 Add `docs/Releasing.md` and link it from `README.md` and `CONTRIBUTING.md`
- [x] 5.2 Describe updates and the request to GitHub in `README.md`
- [x] 5.3 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise)

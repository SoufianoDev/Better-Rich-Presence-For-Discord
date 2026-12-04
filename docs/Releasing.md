# Releasing and Updates

The app updates itself with the [Tauri updater](https://v2.tauri.app/plugin/updater/). It reads `latest.json` from the latest published GitHub release and installs a newer version when the user asks. Every package is signed, and the app refuses packages that were not signed with the project key.

## One-time setup

1. Generate the signing key. Choose a password when asked:
   ```bash
   bun run tauri signer generate -w ~/.tauri/better-rich-presence.key
   ```
2. Copy the content of `~/.tauri/better-rich-presence.key.pub` into `plugins.updater.pubkey` in `src-tauri/tauri.conf.json` and commit it. The public key is safe to publish.
3. In the GitHub repository, open **Settings → Secrets and variables → Actions** and add:
   - `TAURI_SIGNING_PRIVATE_KEY`: the content of `~/.tauri/better-rich-presence.key`.
   - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`: the password.
4. Back up the private key and its password outside this computer. **Without them, installed copies can never be updated again.** Never commit the private key.

## Publish a version

Every release has a section in [CHANGELOG.md](../CHANGELOG.md) that covers every feature and fix since the last tag, and its own banner in `docs/banners/`. Agents follow the `release-tauri-app` skill (`.claude/skills/release-tauri-app/SKILL.md`), which runs these steps end to end.

1. Add a `## <version>` section at the top of `CHANGELOG.md`.
2. Design a new banner as `docs/banners/v<version>.html` (1280x640, following [DESIGN.md](DESIGN.md), never a copy of an earlier one) and render it:
   ```bash
   node scripts/render-banner.mjs docs/banners/v1.2.0.html
   ```
3. Set the same version in `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml`, then run `cargo check` in `src-tauri/` so `Cargo.lock` follows. The version must be greater than the last release.
4. Check it:
   ```bash
   node scripts/check-release.mjs v1.2.0
   ```
5. Commit, then push a tag that matches:
   ```bash
   git tag v1.2.0
   git push origin v1.2.0
   ```
6. The [release workflow](../.github/workflows/release.yml) builds the packages into a **draft** release. Windows and Linux build one after the other, about 15 minutes each.
7. Replace the draft's generated notes with the banner and the changelog section:
   ```bash
   node scripts/release-notes.mjs 1.2.0 > notes.md
   gh release edit v1.2.0 --notes-file notes.md
   ```
8. Install a package from the draft and try it. Then publish the draft as the latest release. Users see the update at their next check.

Do not mark the release as a pre-release: the updater ignores drafts and pre-releases. Do not delete `latest.json` or the packages from a published release.

## How the app checks

| When | What happens |
| --- | --- |
| 15 seconds after startup, then every 24 hours | One HTTPS request to GitHub. It carries no user data. |
| The check fails | Nothing is shown; it is retried after one hour. |
| A newer version exists | A banner appears in the window, an item in the tray menu, and **Update now** in Settings. |
| **Update now** | The package is downloaded, its signature is verified, it is installed, and the app restarts. |
| **Later** | The banner stays hidden until a newer version is published. |

Automatic checks can be turned off in **Settings → Updates**. Development builds (`bun run tauri dev`) never check on their own.

Per platform:

- **Windows:** the NSIS installer runs with a progress bar. A portable `.exe` is replaced by an installed copy; the portable file stays where it is.
- **Linux:** AppImage replaces itself. `.deb` and `.rpm` ask for the administrator password.
- **Version 1.0.0** has no update check. Its users install a newer version by hand once.

## Build without the key

`bun run tauri build` needs no key. Update signatures are only produced with `--config src-tauri/tauri.release.conf.json`, which the release workflow passes.

## Shared Discord Application ID

Release builds use the fork's own Discord Application ID through the
`DISCORD_CLIENT_ID` GitHub Actions secret. Set that secret in the fork's
repository settings before creating a release tag. The value is injected at
build time and is not committed to the repository.

Local development builds may omit the variable; Discord RPC remains disabled
until the user enables the custom Application ID option and enters an ID they
own. Never copy the upstream project's Application ID into this fork.

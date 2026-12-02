---
name: release-tauri-app
description: Release a new version of Better Rich Presence. Analyzes everything that changed since the last tag, writes the changelog, bumps the version, designs a new banner, tags, and publishes the GitHub release. Use when the user asks to release, publish, ship, or tag a new version.
---

# Release a new version

Every release ships three things together: a changelog section that covers **every** new feature and fix since the last tag, a **new** banner designed for this release, and the signed packages built by `.github/workflows/release.yml`. Background on signing and updates is in `docs/Releasing.md`.

Work through the steps in order. Stop and report when a step fails.

## 1. Check the starting point

```bash
git status -sb                      # on main, clean, level with origin/main
git describe --tags --abbrev=0      # the last release, called <last> below
openspec list                       # should be empty
```

Report open OpenSpec changes to the user before going on; finished ones are archived first.

## 2. Pick the version

Use the version the user gave. Otherwise propose one and confirm it: a breaking change bumps major, any new feature bumps minor, only fixes bumps patch.

## 3. Analyze everything since the last release

Read all of it; do not write the changelog from commit subjects alone.

```bash
git log --no-merges --format='### %h %s%n%b' <last>..HEAD
git diff --stat <last> HEAD -- . ':!public/assets' ':!*.lock'
git diff --name-only --diff-filter=A <last> HEAD -- openspec/changes/archive   # changes archived since <last>
```

Read the `proposal.md` of each archived change, and compare the number of entries in `apps.json` at `<last>` and now.

## 4. Write the changelog

Add a `## <version>` section at the top of `CHANGELOG.md`, above the previous one, with these headings (drop an empty one):

- **New**: features a user can now use.
- **Improved**: existing behavior that got better.
- **Fixed**: bugs, described by the symptom the user saw.
- **Project**: license, docs, site, tooling, and build changes.
- **Upgrading**: only when the user has to do something.

Rules:

- Every `feat` and `fix` commit since `<last>` is covered by a line. Group related commits into one line.
- Write for users: what changed for them, not which file changed. Lead each line with a bold name.
- State only facts found in the commits, the OpenSpec changes, or the code. Numbers are counted, not estimated.

## 5. Bump the version

Set the same version in `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml`, then run `cargo check` in `src-tauri/` so `Cargo.lock` follows. Update `softwareVersion` in the JSON-LD of `public/LandingPage.html`.

## 6. Design a new banner

Each release gets its own banner at `docs/banners/v<version>.png` (1280x640), with its source at `docs/banners/v<version>.html`.

1. Look at every earlier banner in `docs/banners/` first. The new one must not reuse their composition: change the layout, the dominant color field, and the hero element.
2. Build the concept around this release's headline feature, the first line of **New** (or of **Fixed** for a patch release). Show that feature, not a generic product shot.
3. Stay inside `docs/DESIGN.md`: solid Blurple, Magenta, Green, and Yellow fields, 3px black borders, hard offset shadows, heavy uppercase display type, no gradients, blur, or glows.
4. Write one self-contained HTML file with a 1280x640 `body`, inline CSS, and relative paths to repo assets (`../../public/img/app/`, `../../public/assets/icons/`, `../../public/logo.png`). Use only screenshots that are already public in the repo.
5. The banner carries the product name, the version, and at most one short line about what is new. Every claim on it is in the changelog.
6. Render it, then look at the PNG and fix what is wrong (overlaps, clipped text, weak contrast) until it is clean:
   ```bash
   node scripts/render-banner.mjs docs/banners/v<version>.html
   ```

## 7. Verify

```bash
node scripts/check-release.mjs v<version>
bun run build
bun run compiler:check          # when src/ changed since <last>
cargo test --locked             # in src-tauri/
node scripts/release-notes.mjs <version>
```

## 8. Commit, tag, push

Asking for a release is the go-ahead for this step.

```bash
git add -A
git commit -m "chore(release): v<version>"
git push origin main
git tag v<version>
git push origin v<version>
```

The tag starts the release workflow. Watch it in the background instead of polling:

```bash
gh run list --workflow=release.yml --limit 1
gh run watch <run-id> --exit-status
```

The Windows and Linux builds run one after the other and take about 15 minutes each. If signing fails, the `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` secret does not match the key: ask the maintainer to set it again, then re-run the failed job. Never generate a new signing key and never commit the private key; a new key breaks updates for every installed copy.

## 9. Write the release notes

When the workflow has finished, the draft release must hold the Windows installer, the Linux `.deb`, `.rpm`, and `.AppImage`, their `.sig` files, and `latest.json`. Then replace the generated notes with the banner and the changelog section:

```bash
gh release view v<version> --json isDraft,assets
node scripts/release-notes.mjs <version> > notes.md
gh release edit v<version> --notes-file notes.md
```

Delete `notes.md` afterwards.

## 10. Publish

Publishing makes the update visible to every installed copy. Do it only when the user has said to publish; otherwise give them the draft link and ask.

```bash
gh release edit v<version> --draft=false --latest
```

Never mark the release as a pre-release, and never delete `latest.json` or a package from a published release.

## Report

End with the release URL, the version, the banner path, the number of changelog lines per heading, and anything skipped or still open.

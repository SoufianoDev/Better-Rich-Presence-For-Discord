# Design

## Context

`openspec list` showed fifteen active changes. Twelve were implemented and merged to `main` between 2026-11-24 and 2026-11-30 but never archived; three were empty folder skeletons with no artifacts. The reference docs in `docs/` (`DESIGN.md`, `Icons.md`, `SettingRichPresence.md`) and `CONTRIBUTING.md` were checked against the code and are accurate, so they stay as they are.

## Goals / Non-Goals

**Goals:**

- `openspec/specs/` describes the shipped app, and `openspec/changes/` lists only work in progress.
- One README, one place for each fact.

**Non-Goals:**

- Rewriting `docs/DESIGN.md`, `docs/Icons.md`, or `docs/SettingRichPresence.md` (the last one is a copy of Discord's own reference page).
- Removing unused code or dependencies (`scripts/update-apps-json.js`, the `simple-icons` package). They are not documentation.
- Translating the README.

## Decisions

- **Archive changes with open manual checks.** Five changes have unchecked manual verification tasks, and their code is merged and released. They are archived with those boxes left unchecked, so the archive records that the check was not done. Rejected alternative: keeping them active until someone runs the checks; they would keep hiding real work in progress.
- **Archive in commit order.** Later deltas modify requirements that earlier ones add (`main-window`, `presence-display`), so the changes are archived oldest first.
- **Delete the README copies instead of translating them.** `.agents/AGENTS.md` makes the repository English only, and nothing links to `README.en.md` or `README.pt.md`.
- **`windows-autostart` owns executable selection.** `autostart-standalone-only` replaced the rule that preferred a `target\release` executable, but added a new spec instead of modifying the old requirement. The old requirement is trimmed to what still holds: the quoted `Run` command and the preserved disabled state.
- **Icon count as "390+".** `public/assets/icons/` holds 397 PNGs. A rounded-down figure stays true as icons are added.

## Risks / Trade-offs

- External links to `README.en.md` or `README.pt.md` would break → none exist in the repository, the landing page, or `llms.txt`.
- Archived tasks with open manual checks could be read as verified → the boxes stay unchecked in the archive.

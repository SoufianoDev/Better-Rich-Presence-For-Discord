# Proposal

## Why

The project documentation drifted from the code. Twelve implemented changes were still listed as active in `openspec/changes/`, so `openspec/specs/` did not describe the shipped behavior, and three empty change folders failed `openspec validate`. `README.en.md` and `README.pt.md` are byte-identical copies of `README.md` in an English-only repository, so every README edit has to be made three times. Several specs still carry a `TBD` purpose, two autostart specs contradict each other, and the icon count in the README, `llms.txt`, and the landing page is out of date.

## What Changes

- Archive the twelve implemented changes so their delta specs merge into `openspec/specs/`, and remove the three empty change folders (`drag-reorder-apps`, `refresh-app-icons`, `system-tray-overhaul`).
- Delete `README.en.md` and `README.pt.md`; `README.md` is the only README.
- Replace every `TBD` purpose in `openspec/specs/` with a real one.
- Remove the superseded "prefer a release executable" rule from the `system-tray-and-autostart` spec; `windows-autostart` owns the choice of executable.
- Correct the icon count (300 → 390+) in `README.md`, `public/llms.txt`, `public/LandingPage.html`, and the lightweight guide page.
- Update `.agents/AGENTS.md` (migration status, single README, archive in the pull request that ships the change) and the project context in `openspec/config.yaml`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `open-source-project`: the README requirement applies to the single `README.md` instead of three files.
- `system-tray-and-autostart`: the Windows `Run` entry requirement keeps the entry format and the disabled-state rule and defers the choice of executable to `windows-autostart`.

## Impact

- Deleted: `README.en.md`, `README.pt.md`.
- Edited: `README.md`, `public/llms.txt`, `public/LandingPage.html`, `.agents/AGENTS.md`, `openspec/config.yaml`, purposes in `openspec/specs/*/spec.md`.
- Moved: twelve folders from `openspec/changes/` to `openspec/changes/archive/`.
- No code, Tauri command, setting, or behavior changes.

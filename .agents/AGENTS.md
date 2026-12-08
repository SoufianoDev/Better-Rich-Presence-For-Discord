# Project Customization Rules

- **Language Policy**: Always communicate, reply, and interact in English, even when the user writes in another language.
- **Documentation & Code**: Everything that lands in the repository is English only: identifiers, code comments, log messages, user-facing strings (UI, tray menu, Discord presence text), commit messages, OpenSpec artifacts, and markdown documentation (.md). When touching code that still has non-English text, translate it.

## Rust Backend Architecture (Clean Architecture)

`src-tauri/src/` follows Clean Architecture. Dependencies point inward only: `interface` → `application` → `domain`, and `infrastructure` → `application`/`domain`.

| Layer | Contains | May depend on |
|---|---|---|
| `domain/` | Entities and pure rules: `AppRule`, `PresenceData`, `Settings`, rule/catalog matching, window-title parsing, presence formatting | `std`, `serde` only |
| `application/` | Use cases (presence engine, rule and settings management) and the **ports** (traits) they need: window source, idle source, presence publisher, rule/settings repositories | `domain` |
| `infrastructure/` | **Adapters** implementing ports: Discord IPC, Win32 and Linux activity detection, `tauri-plugin-store` repositories, HTTP | `application`, `domain`, external crates |
| `interface/` | Tauri commands and event emission: thin mapping between the frontend and use cases, no business logic | `application`, `domain` |
| `lib.rs` | Composition root: builds adapters and wires them into use cases | everything |

- `domain/` and `application/` never import `tauri`, `windows`, `reqwest`, `discord_presence`, `std::process`, `std::fs`, or any adapter. `application/` may use the async primitives `tokio::sync` and `tokio::time`; spawning tasks and runtime access stay in `infrastructure/` and `lib.rs`.
- The frontend contract (Tauri command names, argument names, payload shapes, event names) is owned by `interface/` and only changes through an OpenSpec change.
- OS-specific code lives only in `infrastructure/`, behind a port, gated with `#[cfg(target_os = "…")]` at module level.
- Parsers for external output (D-Bus replies, CLI output, Win32 strings) are pure functions next to their adapter, unit-tested with captured samples.
- Every domain and application rule has unit tests that run with `cargo test` without Tauri, Discord, or a desktop session.
- Migration status: `domain/` (`presence.rs`, `browser.rs`, `claude_code.rs`, `editor.rs`, `language.rs`, `startup.rs`, `tray.rs`, `update.rs`, `window_focus.rs`), `application/update.rs`, `infrastructure/` (`autostart.rs`, `updater.rs`), and `interface/` (`tray.rs`, `update.rs`) exist so far; the rest of the backend still lives in `models/` / `services/` / `commands/`. The full migration plan was archived without being implemented in `openspec/changes/archive/2026-11-12-rust-clean-architecture/`; resuming it needs a new OpenSpec change. Until the migration is done, new code goes into the layer it belongs to and must not add new inward-pointing violations.

## Frontend (React Compiler)

`src/` is built with the React Compiler (`babel-plugin-react-compiler`), which auto-memoizes every component and hook. On Vite 8 / `@vitejs/plugin-react` 6 it runs through `@rolldown/plugin-babel` with `reactCompilerPreset()` in `vite.config.ts`; plugin-react 6 silently ignores the old `react({ babel })` option.

- An `assert-react-compiler` plugin in `vite.config.ts` fails `vite build` (and `tauri build`) when no module imports `react/compiler-runtime`. If it fires after a dependency bump, fix the compiler wiring; never remove the guard.
- Keep `@babel/core` on 7.x: compiler 1.0 skips components with destructuring defaults (`{ size = 24 }`) under Babel 8. Revisit when a compiler release supports Babel 8.
- Do not add `memo`, `useMemo`, or `useCallback` for performance; the compiler handles it. Existing calls may stay.
- Follow the Rules of React: no mutation of props, state, or values used in render; hooks only at the top level.
- The compiler silently skips any function it cannot compile, which drops its memoization. Compiler 1.0 cannot compile `try { … } finally { … }` or conditional / logical expressions (`?:`, `&&`, `||`, `??`, `?.`) inside a `try` block: move the `finally` body after the `try/catch`, and compute conditions before the `try`.
- Run `bun run compiler:check` after frontend changes; it fails and lists the file and line of any skipped function.

## Settings Numeric Controls

- Build numeric Settings fields as separate, non-overlapping value and stepper regions. Center the editable value and size its region for the largest value allowed by the configured bounds.
- Use a distinct theme-aware stepper rail with two equal stacked increment/decrement buttons and a visible divider.
- Hover feedback must never translate or resize the buttons. During press, animate only an inner chevron wrapper; retain stationary outer bounds and respect `prefers-reduced-motion`.
- Preserve editable drafts, accessible action labels, disabled states at the configured bounds, and bounded pointer and keyboard stepping.

## Continuous Integration

- `.github/workflows/verify.yml` runs the cross-platform verification matrix on pushes to `main` and `dev`, and on pull requests targeting either branch. Keep these branch filters aligned with the repository's development and release flow.
- `bun run test` runs all frontend unit tests under `tests/`; CI uses this aggregate command so new test files are included automatically.
- `.github/workflows/linux-appimage.yml` builds and uploads a Linux AppImage on pushes to `main`, `dev`, and feature/fix branches, and can be started manually with workflow dispatch.

## Planning & Task Workflow (OpenSpec)

All planning in this repository goes through OpenSpec (`openspec/`). Tasks live in the change's `tasks.md` — never only in a chat plan, a TODO list, or an ad-hoc file.

- **Explore** (optional): `/opsx:explore` (skill `openspec-explore`) to think through an idea before committing to a plan.
- **Plan → propose**: any change that needs a plan (feature, behavior fix, refactor, multi-file change) starts with `/opsx:propose` (skill `openspec-propose`), producing `openspec/changes/<name>/` with `proposal.md`, `design.md`, `specs/`, and `tasks.md`.
- **Plan mode**: when an agent plan mode is used (e.g. Claude Code), the approved plan's first step is creating the OpenSpec change; from then on `tasks.md` is the source of truth for the work.
- **Implement → apply**: `/opsx:apply` (skill `openspec-apply-change`); tick `- [x]` in `tasks.md` as each task is completed.
- **Scope changes**: update the artifacts with `/opsx:update` (skill `openspec-update-change`) before writing more code.
- **Finish → archive**: `/opsx:archive` (skill `openspec-archive-change`) once all tasks are done, so delta specs merge into `openspec/specs/`. Archive in the same pull request that ships the change: `openspec/changes/` lists only work in progress, and `openspec list` should be empty on `main` between changes. After archiving, replace the generated `TBD` purpose of any new spec.
- **Keep this file current**: every `tasks.md` ends with a task to update `.agents/AGENTS.md` when conventions, workflows, or reference docs changed (enforced by the `rules.tasks` in `openspec/config.yaml`).
- **Exempt**: trivial edits (typos, one-line fixes, comment or wording tweaks) may skip OpenSpec.

## Project Documentation & Guidelines

Here are the key reference documents for this project:

- [DESIGN.md](../docs/DESIGN.md): Defines the visual design system tokens (colors, typography, spacing, etc.) using a Neo-Brutalist Arcade theme inspired by Discord's gaming-native palette.
- [SettingRichPresence.md](../docs/SettingRichPresence.md): **IMPORTANT** Contains instructions and reference documentation on how to set up and update Discord Rich Presence within the application.
- [Icons.md](../docs/Icons.md): Explains the single-source icon architecture — how `icon_url` in `apps.json` is rendered by the React UI and sent to Discord by the Rust engine — and how icons are generated from theSVG through `scripts/icon-sources.json` (`npm run assets:generate`).
- [Releasing.md](../docs/Releasing.md): Signing key, release workflow, and in-app updates. The version lives in `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml`, must be the same in all three, and must match the release tag (`node scripts/check-release.mjs`). Never commit the private key. To release, follow the `release-tauri-app` skill (`.claude/skills/release-tauri-app/SKILL.md`): every release adds a `CHANGELOG.md` section covering every feature and fix since the last tag and a newly designed banner in `docs/banners/` (`node scripts/render-banner.mjs`, `node scripts/release-notes.mjs`).
- [README.md](../README.md): The only README, in English. Do not add language-suffixed copies (`README.en.md`, `README.pt.md`).
- [CONTRIBUTING.md](../CONTRIBUTING.md): Contributor guide (build, add an app to `apps.json`, add an icon, checks, OpenSpec workflow). Keep it in sync when those workflows change.
- [LICENSE](../LICENSE): MIT License (copyright João Camilo Mallmann). Contributions are accepted under it; logos in `public/assets/icons/` stay trademarks of their owners.
- [Guides](../public/guides/): Static SEO/GEO guide pages (`openspec/specs/guides`). New guides copy `public/guides/vscode-discord-rich-presence/index.html` (its top comment documents each section), use only `public/guides/_shared/guide.css`, state only facts from the repo docs, and get registered in `public/sitemap.xml`, `public/llms.txt`, and the hub `public/guides/index.html`.
- [openspec/specs/](../openspec/specs/): Current capability specs; archived changes live in `openspec/changes/archive/`.

## 1. OpenSpec cleanup

- [x] 1.1 Remove the empty change folders `drag-reorder-apps`, `refresh-app-icons`, and `system-tray-overhaul`
- [x] 1.2 Archive the twelve implemented changes, oldest first, so their delta specs merge into `openspec/specs/`
- [x] 1.3 Replace every `TBD` purpose in `openspec/specs/*/spec.md` with a real purpose
- [x] 1.4 Update the project context in `openspec/config.yaml` (backend layers, reference docs)

## 2. README and public facts

- [x] 2.1 Delete `README.en.md` and `README.pt.md`
- [x] 2.2 Correct the icon count to "390+" in `README.md`, `public/llms.txt`, `public/LandingPage.html`, and the lightweight guide page

## 3. Verification

- [x] 3.1 `openspec validate --all` passes for every spec and for this change (the only failure is `github-repo-seo`, an unrelated change created while this one was in progress that has no artifacts yet)
- [x] 3.2 No `TBD` purpose is left in `openspec/specs/`
- [x] 3.3 Relative links in `README.md`, `CONTRIBUTING.md`, `.agents/AGENTS.md`, and `docs/Icons.md` resolve to existing files, and nothing references the deleted READMEs outside `openspec/changes/archive/`

## 4. Documentation

- [x] 4.1 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (migration status, single README)

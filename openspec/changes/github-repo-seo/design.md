## Context

GitHub renders `README.md` on the repository page, and that page is what search engines and AI assistants index for the repository. The page title is built from the repository name and description, and the topics place the repository on GitHub topic pages and in GitHub search. Today the README is mostly badges, tables, and images; the factual summary of the product lives in `public/llms.txt` and the website guides, not in the README. The topics were picked from autocomplete and include unrelated ones.

The change `consolidate-project-docs` is in progress at the same time. It deletes `README.en.md` and `README.pt.md` and corrects the icon count in `README.md`.

## Goals / Non-Goals

**Goals:**

- A visitor or crawler reading only the README learns what the app is, which platforms and editors it supports, how to install it, and where the guides are.
- The README answers the questions people search for (what it is, Windows and Linux support, Developer Portal, resource use, privacy of the Claude Code integration).
- Repository description and topics match the product.
- New issues and pull requests arrive with the information maintainers need.

**Non-Goals:**

- Changes to the landing page, the guides, `llms.txt`, or the sitemap.
- Translated READMEs.
- A code of conduct or security policy (they need a maintainer contact decision).
- New releases or release assets.

## Decisions

- **Facts come from the repository.** New README text states only facts already in `public/llms.txt`, `CONTRIBUTING.md`, `docs/*.md`, `apps.json`, and the code. No comparisons with other products. This matches the rule the guides already follow.
- **Plain text over collapsed blocks.** The summary and FAQ are regular paragraphs and `###` headings, not `<details>` blocks, so the text is visible on the page and each question has an anchor.
- **Install section matches the published release.** The latest release ships `better-rich-presence.exe` only. The Install section tells Windows users to download it and tells Linux users to use a package from the Releases page when one is attached, or to build from source. It does not promise Linux downloads that are not there.
- **Screenshots reuse existing images** in `public/img/app/` that the landing page already publishes. No new image assets.
- **Edit only `README.md`**, with targeted insertions that leave the icon-count lines alone, so this change and `consolidate-project-docs` do not collide. The new text does not state an icon count.
- **Topics:** up to 20, lowercase, covering the product (`discord`, `discord-rich-presence`, `discord-rpc`, `rich-presence`, `discord-presence`, `discord-status`, `discord-activity`), the stack (`tauri`, `tauri-app`, `rust`, `react`, `typescript`), the platforms (`windows`, `linux`, `wayland`, `hyprland`), and the audience (`vscode`, `claude-code`, `desktop-app`, `open-source`).
- **Description:** one or two sentences that lead with "Discord Rich Presence" and name Windows, Linux, VS Code, and Claude Code.
- **Metadata is applied with `gh repo edit`** only after the maintainer confirms the text, because it changes public content.
- **Issue forms use YAML** (`.yml`) so required fields are enforced. The app request form asks for the executable names that `apps.json` needs. `config.yml` keeps blank issues enabled and links to Discussions and the guides.
- **Requirements live in `open-source-project`** as added requirements, so the README and repository conventions stay in one spec.

## Risks / Trade-offs

- A longer README pushes the build instructions further down → the top navigation links to every section.
- README facts (app count, supported editors) can drift from the code → the facts are the same ones `llms.txt` states, so they are updated together.
- `consolidate-project-docs` edits `README.md` at the same time → edits are targeted, and the icon-count lines are not touched.
- GitHub topics and description affect ranking only modestly; stars, releases, and inbound links matter more → out of scope for this change.

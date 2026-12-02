## Why

The GitHub repository page is the main entry point for people who search for a Discord Rich Presence app, and it undersells the project. The repository topics are off-target (`discord-rickroll`, `discord-rich-presence-py`, `discord-rich-embed`) and miss the terms the project is actually about (Tauri, Rust, Linux, VS Code, Claude Code). The README has no plain-text summary, no install steps, no FAQ, and no link to the guides on the website, so search engines and AI assistants have little text to match against common questions. The repository also has no issue or pull request templates.

## What Changes

- `README.md` gains a plain-text summary right after the hero, an **Install** section, a **Screenshots** section with real app and Discord card images, a **Supported Editors and Language Icons** section, a **Guides** section linking to the website guides, and an **FAQ** section.
- `README.md` image alt text becomes descriptive, and the top navigation links to the website and the new sections.
- The GitHub repository description and topics are replaced with accurate, search-relevant ones (applied with `gh`, after the maintainer confirms the text).
- `.github/` gains issue forms (bug report, app request, feature request), an issue template config with contact links, and a pull request template.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `open-source-project`: adds requirements for README discoverability content, GitHub repository metadata, and issue and pull request templates.

## Impact

- Edited: `README.md`.
- Added: `.github/ISSUE_TEMPLATE/bug_report.yml`, `.github/ISSUE_TEMPLATE/app_request.yml`, `.github/ISSUE_TEMPLATE/feature_request.yml`, `.github/ISSUE_TEMPLATE/config.yml`, `.github/PULL_REQUEST_TEMPLATE.md`.
- GitHub settings: repository description and topics.
- No code, Tauri command, setting, or behavior changes.
- Overlap: the active change `consolidate-project-docs` deletes `README.en.md` and `README.pt.md` and corrects the icon count in `README.md`. This change edits only `README.md` and leaves the icon-count lines untouched.

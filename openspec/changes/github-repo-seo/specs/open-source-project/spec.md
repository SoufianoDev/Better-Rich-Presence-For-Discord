## ADDED Requirements

### Requirement: README discoverability content
`README.md` SHALL include, as visible text rather than collapsed blocks, a plain-text summary directly after the hero that names the product, "Discord Rich Presence", Windows, and Linux; an "Install" section; a "Guides" section that links to the guides on the website; and an "FAQ" section whose questions are headings. README content SHALL state only facts found in the repository (`public/llms.txt`, `CONTRIBUTING.md`, `docs/*.md`, `apps.json`, or the code) and SHALL NOT compare Better Rich Presence with other products. Every README image SHALL have alt text that describes what the image shows.

#### Scenario: Summary before the feature table
- **WHEN** a visitor or crawler reads the README from the top
- **THEN** a text paragraph that says what the app is and which platforms it supports appears before the feature table

#### Scenario: Install steps
- **WHEN** a visitor wants to install the app
- **THEN** the "Install" section links to the latest release and gives the steps for Windows and for Linux

#### Scenario: Install section matches the release
- **WHEN** the latest release has no Linux package attached
- **THEN** the "Install" section does not claim one is available and points Linux users to building from source

#### Scenario: Guides are linked
- **WHEN** a visitor looks for how-to content
- **THEN** the "Guides" section links to the guides hub and to each guide registered in `public/sitemap.xml`

#### Scenario: Questions are linkable
- **WHEN** a visitor opens the "FAQ" section
- **THEN** each question is a heading with its own anchor and a text answer

### Requirement: GitHub repository metadata
The GitHub repository SHALL have a description that leads with "Discord Rich Presence" and names Windows and Linux, a homepage URL pointing to the landing page, and topics that describe only what the project is: the product, its stack, its platforms, and its audience. Topics unrelated to the project SHALL NOT be set.

#### Scenario: Topics match the project
- **WHEN** a visitor reads the repository topics
- **THEN** they include `discord-rich-presence`, `tauri`, `rust`, `windows`, and `linux`, and none refers to another language, library, or unrelated project

#### Scenario: Description in search results
- **WHEN** the repository appears in a search result
- **THEN** the description says it is a Discord Rich Presence app for Windows and Linux

### Requirement: Issue and pull request templates
The repository SHALL include GitHub issue forms under `.github/ISSUE_TEMPLATE/` for a bug report, an app request, and a feature request, an issue template `config.yml` with contact links, and `.github/PULL_REQUEST_TEMPLATE.md` listing the checks from `CONTRIBUTING.md`.

#### Scenario: Bug report
- **WHEN** a user opens a new bug report
- **THEN** the form asks for the app version, the operating system and (on Linux) the desktop environment, the steps to reproduce, and the expected and actual behavior

#### Scenario: App request
- **WHEN** a user asks for a new supported app
- **THEN** the form asks for the app name and its executable names and links to the "Add an app" steps in `CONTRIBUTING.md`

#### Scenario: Pull request
- **WHEN** a contributor opens a pull request
- **THEN** the description is pre-filled with a summary section and a checklist of the checks to run

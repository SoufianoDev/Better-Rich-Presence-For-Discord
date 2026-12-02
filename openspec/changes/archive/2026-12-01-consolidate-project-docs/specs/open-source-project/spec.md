## MODIFIED Requirements

### Requirement: README open-source positioning
The repository SHALL have a single README, `README.md`, written in English. It SHALL show an MIT license badge, state the "by coders, for coders" positioning near the top, and include a "Contributing and Open Source" section that links to `CONTRIBUTING.md` and `LICENSE`. The repository SHALL NOT contain language-suffixed copies of the README (such as `README.en.md` or `README.pt.md`).

#### Scenario: Positioning near the top
- **WHEN** a visitor reads the top of `README.md`
- **THEN** the MIT badge and the "by coders, for coders" tagline are visible before the feature table

#### Scenario: Contribution entry point
- **WHEN** a visitor looks for how to contribute from `README.md`
- **THEN** a section links to `CONTRIBUTING.md` and `LICENSE` and names the main contribution paths (add an app, add an icon, fix a bug, propose a feature)

#### Scenario: Single README
- **WHEN** a contributor lists the repository root
- **THEN** `README.md` is the only README file

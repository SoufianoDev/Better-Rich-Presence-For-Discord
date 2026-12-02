# Spec Delta

## ADDED Requirements

### Requirement: Titles that repeat the process name are ignored
When the detected window title is only the detected process name (compared case-insensitively, ignoring surrounding whitespace and a trailing `.exe` on either side), the system SHALL build the presence as if the window had no title. A title that contains anything beyond the process name SHALL be used unchanged.

#### Scenario: Editor detected without a real title
- **WHEN** the detected process is `code`, the detected title is `code`, and no rule with custom text matches
- **THEN** `details` is `Visual Studio Code` and `state` is `Active`
- **AND** `small_image` and `small_text` are empty

#### Scenario: Windows executable name as title
- **WHEN** the detected process is `Code.exe` and the detected title is `code.exe`
- **THEN** the presence is built as if the window had no title

#### Scenario: App not in the catalog without a real title
- **WHEN** the detected process `my-tool` is not in the catalog, matches no rule, and the detected title is `my-tool`
- **THEN** `state` is `Active`

#### Scenario: Rule template with a title placeholder
- **WHEN** a rule with details `Writing {title}` matches process `notes` and the detected title is `notes`
- **THEN** `{title}` renders as empty text

#### Scenario: Browser fork without a real title
- **WHEN** the detected process is `chromium`, its executable path is `/opt/helium/chromium`, and the detected title is `chromium`
- **THEN** the app is identified as Helium from the executable path

#### Scenario: Real title is kept
- **WHEN** the detected process is `code` and the detected title is `main.rs - code - Visual Studio Code`
- **THEN** the title is used unchanged and the presence shows the file, workspace, and language badge

## MODIFIED Requirements

### Requirement: Presence mode selector
The Apps view SHALL offer a "Presence mode" selector above the app list with exactly two options, "Dynamic" and "Priority list", of which one is always selected. Dynamic means Discord shows the app in focus and follows the user when they switch windows; a Claude Code session is shown only while the Claude desktop app or a terminal is in focus. Priority list means Discord shows the highest running app in the Apps list even when another app is in focus. Each option SHALL have a tooltip, shown on pointer hover and on keyboard focus, with one plain-language sentence explaining what the mode does. Selecting an option SHALL save it immediately.

#### Scenario: Dynamic mode follows focus
- **WHEN** Dynamic is selected, Visual Studio Code and Firefox both have enabled rules, and the user switches from Visual Studio Code to Firefox
- **THEN** the presence changes to Firefox

#### Scenario: Dynamic mode during a Claude Code session
- **WHEN** Dynamic is selected, a Claude Code session is active, and the user switches from the Claude desktop app to Firefox
- **THEN** the presence changes to Firefox

#### Scenario: Priority list mode keeps the highest app
- **WHEN** Priority list is selected, Visual Studio Code is ranked above Firefox and both are running, and the user focuses Firefox
- **THEN** the presence keeps showing Visual Studio Code

#### Scenario: Selection is saved immediately
- **WHEN** the user selects Dynamic while Priority list was selected
- **THEN** the setting is saved without any further action and Dynamic is still selected after the app restarts

#### Scenario: Existing installation
- **WHEN** a user who had Max priority mode on opens the Apps view after updating
- **THEN** Priority list is selected

#### Scenario: Tooltip explains an option
- **WHEN** the pointer rests on the "Priority list" option, or the option has keyboard focus
- **THEN** a tooltip explains that Discord keeps showing the highest running app in the list even while another app is in use

#### Scenario: Keyboard operation
- **WHEN** the selector has focus and the user presses the Left or Right arrow key
- **THEN** the other option becomes selected and focused

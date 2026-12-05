## MODIFIED Requirements

### Requirement: Presence source selector

The main window SHALL show a selector labelled Desktop and Browser. Selecting Browser SHALL start the Browser Mode activation flow and SHALL NOT enable the mode before the required warning acknowledgement and extension connection checks complete.

#### Scenario: Switch to Desktop

- **WHEN** the user selects Desktop
- **THEN** Desktop Mode becomes active without showing the Browser Mode warning

#### Scenario: Switch to Browser

- **WHEN** the user selects Browser
- **THEN** the application starts the Browser Mode activation flow
- **AND** keeps Desktop Mode active until the flow succeeds

### Requirement: Browser Mode setup dialog

When Browser Mode activation requires the companion extension, the main window SHALL show a dialog explaining how to install and connect it.

#### Scenario: No active extension connection

- **WHEN** Browser Mode has been accepted but no live extension connection is available
- **THEN** the dialog explains that the extension connection was not detected
- **AND** offers installation instructions, a retry action, and a way back to Desktop Mode

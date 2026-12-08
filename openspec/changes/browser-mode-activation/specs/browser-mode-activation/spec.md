## ADDED Requirements

### Requirement: Experimental warning before activation

The application SHALL show an experimental warning before the user's first attempt to enable Browser Mode.

#### Scenario: First selection

- **WHEN** the user selects Browser Mode and has not acknowledged the warning
- **THEN** the application explains that Browser Mode is experimental and may be unstable
- **AND** Desktop Mode remains active until the user chooses to continue

#### Scenario: User declines

- **WHEN** the user chooses to go back
- **THEN** the warning closes
- **AND** Desktop Mode remains selected
- **AND** the warning is not marked as acknowledged

#### Scenario: User accepts

- **WHEN** the user chooses to continue
- **THEN** the acknowledgement is saved
- **AND** the application checks for a live extension connection before activating Browser Mode

### Requirement: Require a live extension connection

The application SHALL require an active Native Messaging connection from the companion extension before enabling Browser Mode.

#### Scenario: Extension connected

- **WHEN** at least one supported browser appears in `connected_browsers`
- **THEN** the application can enable Browser Mode

#### Scenario: No active extension connection

- **WHEN** `connected_browsers` is empty
- **THEN** Browser Mode remains disabled
- **AND** the application shows the extension setup dialog

### Requirement: Accurate extension detection language

The application SHALL distinguish browser registration from a live extension connection and SHALL NOT infer that the extension is uninstalled solely because no connection is active.

#### Scenario: Browser detected but extension not connected

- **WHEN** a supported browser profile is registered but `connected_browsers` is empty
- **THEN** the application explains that no active extension connection was detected
- **AND** suggests opening a supported browser, enabling the extension, and checking again

#### Scenario: No supported browser profile detected

- **WHEN** `installed_browsers` is empty and `connected_browsers` is empty
- **THEN** the application explains that no supported browser profile was detected and links to supported-browser instructions

### Requirement: Retry extension connection check

The setup dialog SHALL provide an action that refreshes the bridge status and allows the user to continue when a connection appears.

#### Scenario: Extension connects while setup is open

- **WHEN** a supported extension completes the Native Messaging handshake
- **THEN** the setup dialog shows the connected browser
- **AND** the user can continue to Browser Mode

#### Scenario: Extension remains disconnected

- **WHEN** the user checks again and no extension connection is active
- **THEN** the dialog remains open and explains that the connection is still unavailable

### Requirement: Cancel Browser Mode setup

The user SHALL be able to return to Desktop Mode from the warning or extension setup dialog without changing the configured Application ID.

#### Scenario: Setup cancelled

- **WHEN** the user selects Back to Desktop Mode
- **THEN** the dialog closes
- **AND** Desktop Mode remains selected

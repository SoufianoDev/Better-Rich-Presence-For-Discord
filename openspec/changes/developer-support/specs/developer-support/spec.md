## ADDED Requirements

### Requirement: Permanent developer credits

The Settings view SHALL include a permanent Support the Developers section that accurately identifies the original maintainer and contributor.

#### Scenario: Support section displayed

- **WHEN** the user opens Settings
- **THEN** the section identifies João Camilo Mallmann as the original creator and maintainer
- **AND** identifies SoufianoDev as a contributor and Browser Mode developer
- **AND** provides links to their GitHub profiles and the relevant repositories

### Requirement: Optional support reminder after successful use

The application SHALL show a small, non-modal support reminder only after at least three separate application sessions have successfully connected to Discord while sharing is enabled.

#### Scenario: Third successful session

- **WHEN** the successful-session count reaches three and the reminder is not dismissed or snoozed
- **THEN** a compact reminder is shown in the Now view
- **AND** the user can continue using the application without interacting with it

#### Scenario: Reconnect within one session

- **WHEN** Discord disconnects and reconnects during the same application process
- **THEN** the successful-session count is not incremented again

#### Scenario: Sharing disabled

- **WHEN** sharing is disabled
- **THEN** the session is not counted as a successful use

### Requirement: Reminder snooze and dismissal

The support reminder SHALL provide Maybe later and Don't show again actions.

#### Scenario: Maybe later

- **WHEN** the user selects Maybe later
- **THEN** the reminder is hidden
- **AND** it is snoozed locally for 30 days

#### Scenario: Don't show again

- **WHEN** the user selects Don't show again
- **THEN** the reminder is permanently dismissed on that installation

### Requirement: No GitHub account verification

The application SHALL NOT require GitHub authentication or verify whether the user starred or followed any account.

#### Scenario: Support links

- **WHEN** the user opens a developer or repository link
- **THEN** the application opens the public GitHub destination
- **AND** no GitHub account data is collected by the application

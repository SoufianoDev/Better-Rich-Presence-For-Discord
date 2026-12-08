## ADDED Requirements

### Requirement: Anchored utility controls

The title-bar minimize, maximize/restore and close buttons, the update-check action, and the first-run guide action SHALL remain visually anchored at their layout positions during hover and press interactions. Hover SHALL provide feedback without translating the control. Press SHALL simulate mechanical compression without moving the control's outer box.

#### Scenario: Hover over an anchored control

- **WHEN** the pointer enters a title-bar control, the update-check action, or the first-run guide action
- **THEN** the control remains at its original position and retains its dimensions
- **AND** hover feedback is shown without a positional transform

#### Scenario: Press an anchored control

- **WHEN** the user presses an anchored control
- **THEN** the control's outer box remains at its original position
- **AND** its shadow compresses inward while its icon or label shifts slightly within the box

#### Scenario: Disabled update action

- **WHEN** the update action is disabled while an update check or installation is in progress
- **THEN** it remains stationary and does not show hover or pressed feedback

### Requirement: Bounded numeric setting steppers

Numeric fields in Settings SHALL provide integrated increment and decrement controls that respect the field's configured minimum and maximum. The fields SHALL remain editable as number inputs and retain native keyboard increment/decrement behavior.

#### Scenario: Increment and decrement within bounds

- **WHEN** the user activates an increment or decrement control
- **THEN** the value changes by one without exceeding the configured minimum or maximum

#### Scenario: Stepper reaches a bound

- **WHEN** the current value equals the configured minimum or maximum
- **THEN** the corresponding decrement or increment control is disabled

#### Scenario: Keyboard editing

- **WHEN** a numeric field has focus and the user types a value or presses the Up or Down arrow key
- **THEN** the number input remains editable and responds to native keyboard behavior

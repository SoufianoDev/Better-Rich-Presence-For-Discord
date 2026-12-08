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

Numeric fields in Settings SHALL provide integrated increment and decrement controls that respect the field's configured minimum and maximum. The fields SHALL remain editable as number inputs. The displayed value SHALL be centered in a dedicated region that does not overlap the stepper rail, and its width SHALL adapt to the largest value permitted by the configured bounds. The adjacent stepper rail SHALL have a distinct background, a visible dividing border, and two equal vertically stacked button cells separated by a horizontal border. Hover SHALL NOT move or resize either button. Press SHALL provide mechanical feedback by compressing the button visually and moving only the inner chevron wrapper downward. Reduced-motion preferences SHALL suppress the inner movement. Directly entered values SHALL be normalized to the configured bounds when editing is committed, and Up/Down keyboard stepping SHALL obey the same bounds.

#### Scenario: Increment and decrement within bounds

- **WHEN** the user activates an increment or decrement control
- **THEN** the value changes by one without exceeding the configured minimum or maximum

#### Scenario: Stepper reaches a bound

- **WHEN** the current value equals the configured minimum or maximum
- **THEN** the corresponding decrement or increment control is disabled

#### Scenario: Direct entry is committed within bounds

- **WHEN** the user enters a value below the minimum or above the maximum and leaves the field
- **THEN** the committed value is clamped to the configured minimum or maximum

#### Scenario: Keyboard stepping stays within bounds

- **WHEN** a numeric field has focus and the user presses the Up or Down arrow key
- **THEN** the value changes by one where possible
- **AND** the value never moves beyond the configured minimum or maximum

#### Scenario: Direct numeric editing

- **WHEN** the user types a value, including a multi-digit value or a temporary empty draft
- **THEN** the input preserves the draft during editing
- **AND** a valid value is committed when editing ends

#### Scenario: Numeric value stays centered in its own region

- **WHEN** a user views or edits a numeric Settings field
- **THEN** the value is centered in a dedicated input region
- **AND** a visible border separates that region from the stepper rail
- **AND** the value never overlaps the stepper buttons

#### Scenario: Numeric display width follows the configured bounds

- **WHEN** a numeric field has a minimum or maximum that requires more digits
- **THEN** the value region is sized to fit the widest permitted value, including a sign when negative values are allowed
- **AND** changing the current value does not shift the stepper rail

#### Scenario: Stepper rail has distinct stacked buttons

- **WHEN** a numeric field is rendered
- **THEN** the stepper rail uses a distinct theme-aware background
- **AND** it contains two equal vertically stacked button cells with a visible horizontal separator

#### Scenario: Hover and press preserve the control anchor

- **WHEN** the pointer hovers over or presses either stepper button
- **THEN** the button's outer bounds and position remain unchanged
- **AND** hover changes only its visual treatment
- **AND** active press compresses the button and moves only the inner chevron wrapper downward

#### Scenario: Reduced motion disables the chevron movement

- **WHEN** the operating system requests reduced motion
- **THEN** pressing a stepper button does not translate its inner chevron wrapper

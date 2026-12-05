# main-window Specification

## MODIFIED Requirements

### Requirement: First-run guide overlay

The main window SHALL display the first-run guide above the regular application interface while a fresh installation has not completed or skipped onboarding.

#### Scenario: Settings are loading

- **WHEN** the settings store has not finished loading
- **THEN** the guide is not briefly flashed before the onboarding state is known

#### Scenario: Guide is active

- **WHEN** onboarding is incomplete
- **THEN** the guide appears as an accessible modal dialog above the main application
- **AND** the underlying controls cannot be used until the user completes or skips the guide

#### Scenario: Guide is completed or skipped

- **WHEN** the completion state is successfully saved
- **THEN** the dialog closes and the main application becomes interactive

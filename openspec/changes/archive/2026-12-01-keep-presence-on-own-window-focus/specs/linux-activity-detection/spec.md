# Spec Delta

## MODIFIED Requirements

### Requirement: Self exclusion
The system SHALL NOT report its own windows as the focused application. While one of its own windows has focus, the system SHALL keep the previously reported application instead of reporting that no window is focused.

#### Scenario: App window focused
- **WHEN** the user focuses the Better Rich Presence window on Linux
- **THEN** the system does not report the Better Rich Presence window
- **AND** the application reported before stays the reported application

#### Scenario: App window focused before any other application
- **WHEN** the Better Rich Presence window is the first window focused after startup
- **THEN** the system reports no focused window

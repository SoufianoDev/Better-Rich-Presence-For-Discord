# Spec Delta

## ADDED Requirements

### Requirement: Presence is kept while the app's own window has focus
The app SHALL keep the current presence and Status Preview unchanged while its own window has focus. Focusing the app's window SHALL NOT clear the presence or restart the settle delay for the application shown before.

#### Scenario: Opening the app while an editor is shown
- **WHEN** the presence shows Visual Studio Code and the user focuses the Better Rich Presence window
- **THEN** the presence and the Status Preview keep showing Visual Studio Code

#### Scenario: Returning to the same application
- **WHEN** the user goes from Visual Studio Code to the Better Rich Presence window and back to the same Visual Studio Code window
- **THEN** no presence update is sent and the elapsed time keeps counting

#### Scenario: Max Priority Mode with the rule app running
- **WHEN** Max Priority Mode shows a rule app with its file and workspace and the user focuses the Better Rich Presence window
- **THEN** the presence keeps the file and workspace instead of falling back to the app name alone

#### Scenario: Switching to another application afterwards
- **WHEN** the user goes from the Better Rich Presence window to a different application
- **THEN** the presence switches to that application as usual

#### Scenario: Focus is really lost
- **WHEN** no window has focus and the focused window is not the app's own
- **THEN** the presence is cleared as before

## ADDED Requirements

### Requirement: Update item in the tray menu
The tray menu SHALL show "Update available: v<version>" only while an update is available. Selecting it SHALL restore the main window and show the update banner, even if it was dismissed.

#### Scenario: Update found while hidden
- **WHEN** an update is found while the window is hidden
- **THEN** the tray menu shows the update item without opening the window

#### Scenario: No update
- **WHEN** no update is available
- **THEN** the tray menu has no update item

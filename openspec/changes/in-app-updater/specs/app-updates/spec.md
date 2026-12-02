## ADDED Requirements

### Requirement: Automatic update check
The app SHALL check the latest published GitHub release shortly after startup and every 24 hours while "Check for updates" is on, which is the default. A check that fails or is skipped because the setting is off SHALL be retried after one hour. Development builds SHALL NOT check automatically.

#### Scenario: A newer version is published
- **WHEN** an automatic check finds a version greater than the running one
- **THEN** the update is announced with its version

#### Scenario: Offline
- **WHEN** an automatic check fails
- **THEN** no error is shown and the check is retried after one hour

#### Scenario: Checks turned off
- **WHEN** "Check for updates" is off
- **THEN** no automatic request is made

### Requirement: Manual update check
The user SHALL be able to check for updates from Settings whether or not automatic checks are on, and see the result, including failures.

#### Scenario: Already up to date
- **WHEN** the user selects "Check now" and no newer version exists
- **THEN** Settings states that the app is up to date

#### Scenario: Manual check fails
- **WHEN** the user selects "Check now" and the request fails
- **THEN** Settings states that the check failed

### Requirement: Update banner
While an update is available and not dismissed, the main window SHALL show a banner with the new version, "Update now", and "Later". The banner SHALL show download progress and installation failures.

#### Scenario: Dismissing an update
- **WHEN** the user selects "Later"
- **THEN** the banner is hidden for that version, including after a restart
- **AND** a newer version shows the banner again

#### Scenario: Installation fails
- **WHEN** downloading, verifying, or installing fails
- **THEN** the banner states the failure and lets the user try again

### Requirement: Verified installation on request
The app SHALL install an update only after the user asks for it and only when the package signature matches the project public key and the announced version, then restart into the new version.

#### Scenario: Valid package
- **WHEN** the user selects "Update now" and the signature is valid
- **THEN** the package is installed and the app restarts

#### Scenario: Invalid signature
- **WHEN** the package signature does not match
- **THEN** nothing is installed and the failure is shown

#### Scenario: Repeated requests
- **WHEN** an install is requested while a check or install is running
- **THEN** the second request is ignored

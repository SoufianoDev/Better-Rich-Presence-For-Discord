# discord-connection Specification

## Purpose
Defines how the app connects to the local Discord client over IPC, waits while Discord is closed, recovers after a connection loss, and reports connection state without repeating logs or events.

## Requirements
### Requirement: Single connection attempt loop
The app SHALL keep at most one connection attempt loop to Discord alive at any time, however long Discord stays unavailable and however many times the connection is restarted.

#### Scenario: Discord closed for a long time
- **WHEN** the app runs for ten minutes while Discord is not running
- **THEN** the number of connection attempts per minute stays constant instead of growing

#### Scenario: Client ID switch
- **WHEN** a presence needs a different Discord application ID
- **THEN** the previous connection is fully stopped before the new one starts

### Requirement: Waiting for Discord
While Discord is not running, the app SHALL keep checking for it at a fixed interval of at most 5 seconds and connect without user action once Discord starts.

#### Scenario: Discord starts after the app
- **WHEN** the app is running without Discord and the user then opens Discord
- **THEN** the app connects within a few seconds and the current presence is published

### Requirement: Recovery after connection loss
When an established connection is lost, the app SHALL return to waiting for Discord and, once reconnected, SHALL report the connected Discord user again and publish the current presence.

#### Scenario: Discord restarts
- **WHEN** Discord is closed and reopened while the app is running
- **THEN** the app reconnects, shows the Discord user again, and republishes the current presence

#### Scenario: Stalled attempt loop
- **WHEN** the app has been disconnected for 60 seconds
- **THEN** the app restarts the connection once, stopping the previous one first, and repeats this every 60 seconds until connected

### Requirement: Activity commands while offline
While not connected, the app SHALL skip activity updates and clears instead of attempting them, and SHALL NOT report them as errors.

#### Scenario: Window changes while Discord is closed
- **WHEN** the active app changes while Discord is not running
- **THEN** no activity is sent and no error is logged for that update

### Requirement: Transition-only connection logging
The app SHALL log a connection state change once per transition: one line when Discord becomes unavailable and one when the connection is ready. Repeated failed attempts SHALL NOT produce log lines at the default log level.

#### Scenario: Discord not running at startup
- **WHEN** the app starts while Discord is not running
- **THEN** the log contains a single line stating that Discord is unavailable and that the app is waiting for it

#### Scenario: Verbose diagnostics
- **WHEN** the app is started with a `RUST_LOG` directive that enables the Discord IPC library's connection target
- **THEN** every failed attempt is logged

### Requirement: Connection state updates on transitions only
The app SHALL update the shared connection state and notify the frontend about the Discord user only when the connection state changes, not on every failed attempt.

#### Scenario: Repeated failed attempts
- **WHEN** ten consecutive connection attempts fail
- **THEN** the frontend receives at most one notification that the Discord user is gone


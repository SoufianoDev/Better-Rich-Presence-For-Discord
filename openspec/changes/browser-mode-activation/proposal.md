## Why

The current mode selector enables Browser Mode immediately. New users are not warned that the feature is experimental, and users who have not connected the companion extension receive a generic status instead of a clear installation path.

Browser Mode must remain opt-in and must not become active until the user understands its limitations and the extension is connected.

## What Changes

- Show a one-time experimental warning when the user first tries to enable Browser Mode.
- Keep Desktop Mode active when the user declines.
- After accepting, check for a live Native Messaging connection from the companion extension.
- If no extension connection is active in any supported browser, show a setup dialog with installation steps and troubleshooting.
- Allow the user to refresh the connection state and continue only after a live extension connection is detected.
- Keep the wording precise: no active connection does not prove that the extension is uninstalled.
- Use the product name Browser Mode consistently in the UI and documentation.

## Capabilities

### New Capabilities
- `browser-mode-activation`: warning, connection preflight, and extension setup flow.

### Modified Capabilities
- `main-window`: the mode selector launches the warning and setup dialogs instead of enabling Browser Mode immediately.

## Impact

- Backend settings: persist whether the experimental warning has been acknowledged.
- Frontend: mode-selection flow, bridge-status refresh, and accessible activation/setup dialogs.
- Documentation: clarify the current Browser Mode status and installation requirements.
- No change to the RPC transport or extension protocol.

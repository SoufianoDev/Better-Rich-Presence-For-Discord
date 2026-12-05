## Context

The desktop app already exposes `BrowserBridgeStatus`, including `installed_browsers` and `connected_browsers`. The extension connects to the native host through Native Messaging in both Desktop Mode and Browser Mode. Therefore, the most reliable preflight check is a live connection reported by the bridge, not a browser executable or a registered native-host manifest.

The current implementation publishes Browser Mode activity through Discord Desktop RPC and requires the same Discord account in Discord Web and Discord Desktop.

## Goals

- Keep Desktop Mode as the default and safe fallback.
- Make the experimental status and current limitations explicit.
- Avoid enabling Browser Mode before a live extension connection is available.
- Help users install or reconnect the extension without misdiagnosing every failure as an uninstalled extension.

## Decisions

- **Warn before the first user-initiated activation.** Persist an acknowledgement flag in Settings. Declining leaves Desktop Mode selected; accepting records the acknowledgement.
- **Check the live bridge after acceptance.** Call the existing `get_browser_bridge_status` command to refresh the status.
- **Require an active extension connection before activation.** If `connected_browsers` is empty, keep Desktop Mode active and show the setup dialog. When the extension connects, the existing status event updates the dialog.
- **Do not infer installation from browser registration.** `installed_browsers` identifies detected browser profiles/native-host registrations, not extension installation. Use wording such as "No active extension connection detected."
- **Allow retry.** The setup dialog calls the existing status command again and keeps the user in Desktop Mode until the connection is confirmed.
- **Keep cancellation harmless.** The user can return to Desktop Mode at any point without changing Application ID settings.
- **Preserve RPC behavior.** This change does not alter how activity is published or remove the Discord Desktop dependency.

## Risks / Trade-offs

- [A browser can be closed while the extension is installed] → explain that the user should open a supported browser and retry; do not claim the extension is absent.
- [No tagged extension release may exist yet] → link to the Releases page and the repository installation instructions; the dialog must not claim a package is available before a release is published.
- [Existing users may already have Browser Mode enabled] → the acknowledgement flag applies when they next attempt to enable the mode; already-active sessions are not silently disabled by this UI change.

## Non-Goals

- Direct Rich Presence publication from Discord Web.
- Discord Social SDK integration.
- OAuth or account-token authentication.
- Browser Mode installation during first-run onboarding.
- Automatic browser-store installation or extension-store publishing.

## Context

The application already stores its settings in `settings.json` through `tauri-plugin-store`. The Settings model already contains `discord_application_id` and `use_custom_discord_application_id`, and the release build receives its built-in ID through `DISCORD_CLIENT_ID`.

A first-run guide needs a persisted completion marker, but it must not appear for existing users after they update.

## Goals

- Show a short, clear guide on a genuinely fresh installation.
- Make the built-in Application ID the obvious default.
- Keep personal Application ID setup optional.
- Avoid additional dependencies, accounts, or network requests.
- Preserve saved settings and the current desktop connection architecture.

## Decisions

- **Use the existing settings store.** Add `onboarding_completed` to the Rust and TypeScript Settings contract.
- **Distinguish fresh installations from existing installations.** `Settings::default()` sets the flag to `false`, while Serde's default for a missing field in an existing settings object is `true`. Older installations therefore migrate as already onboarded; a fresh installation with no settings object receives the default `false`.
- **Persist completion with the normal settings update.** Finishing or skipping the guide calls the existing `update_settings` flow. No new Tauri command or storage dependency is needed.
- **Keep the guide in the main window.** A React dialog overlays the existing interface after settings load. It does not change routing or the native window lifecycle.
- **Keep the guide short.** Four steps cover the product, Discord Desktop connection, the built-in and optional personal Application ID, and completion.
- **No forced Developer Portal setup.** Official releases use the built-in ID. The personal-ID instructions are informational and optional.
- **Do not add Browser Mode installation to onboarding.** Browser Mode remains opt-in and gets its own confirmation and setup flow in a separate change.
- **English UI copy.** Repository UI strings and documentation follow `.agents/AGENTS.md`.

## Risks / Trade-offs

- [A malformed existing settings object may fall back to defaults and show onboarding] → this follows the current settings deserialization fallback; normal valid existing settings migrate as completed.
- [A personal Application ID is not available in a local build without a built-in ID] → Settings already exposes the custom-ID path; the guide must not claim an unconfigured development build is ready to publish.

## Non-Goals

- Implementing a full Help centre or About screen.
- Adding screenshots of Discord Developer Portal in this first change. The guide links to the official portal and explains the exact navigation; a maintained screenshot-based tutorial can follow as a documentation task.
- Changing Application ID selection logic or release secrets.
- Implementing Browser Mode warning, extension installation detection, or developer-support prompts.

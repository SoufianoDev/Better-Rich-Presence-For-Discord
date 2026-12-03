# Browser Mode feasibility

Status: not implemented. Do not expose Browser Mode as available until its transport is implemented and verified against a browser-only Discord account.

## What the existing RPC transport can do

The current app publishes presence through Discord's local IPC/RPC client. That transport talks to a running Discord desktop client; it does not provide an API for enumerating Discord Web tabs, identifying which account is signed into a tab, or selecting a tab as the presence source.

## Official alternative: Discord Social SDK

Discord documents an authenticated Social SDK flow with OAuth authorization and a `sdk.social_layer_presence` scope. Its presence API updates the current authenticated user. This could provide an account-level browser-only mode without reading browser cookies, local storage, message contents, or browsing history.

This route has prerequisites that are not satisfied by the current repository alone:

- Social SDK must be enabled for the Discord application through the Developer Portal.
- The portal requires an integration submission before it exposes the platform SDK binaries.
- Desktop OAuth requires a registered redirect URI such as `http://127.0.0.1/callback`.
- The SDK binaries are distributed separately and must be supplied to the build; they are not vendored by the Rust bindings.
- The actual application must be tested to confirm that Discord approves this non-game integration and that authenticated presence works while the user has only Discord Web open.

The SDK's unauthenticated RPC path is not a solution for browser-only use: Discord documents that it requires a running Discord desktop client and does not support web clients.

## What this means for the requested UX

An OAuth-based mode would identify the Discord account by the account that explicitly authorizes the app, then show that verified identity in Settings. It would not inspect open browser tabs, lock a particular tab, or fail over between tabs. Those tab-specific behaviors require a browser integration surface such as an extension/content script or a browser debugging interface explicitly enabled by the user.

Do not read or extract browser session tokens, cookies, or local storage. Do not infer an account from a username typed into a field; display the identity returned by the authorized SDK session instead.

## Decision

Keep Desktop Mode as the only enabled connection mode for now. Treat Social SDK OAuth as the preferred no-extension/no-session-scraping experiment, but do not implement or advertise it as working until the app's Social SDK access is enabled, the SDK binaries are available for the supported platforms, and a real browser-only end-to-end test passes.

## Official references

- [Discord Social SDK: Setting Rich Presence](https://discord.com/developers/docs/social-sdk/development-guides/setting-rich-presence)
- [Discord Social SDK: OAuth2 scopes](https://discord.com/developers/docs/social-sdk/core-concepts/oauth2-scopes)
- [Discord Social SDK: Getting started](https://discord.com/developers/docs/social-sdk/getting-started)
- [Discord Social SDK: Client::Authorize](https://discord.com/developers/docs/social-sdk/classdiscordpp_1_1Client.html)
- [Discord RPC documentation](https://discord.com/developers/docs/topics/rpc)

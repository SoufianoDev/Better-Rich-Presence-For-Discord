# Proposal

## Why

When Discord is not running, the app floods the log with `Failed to connect` / `RPC client encountered an error` pairs and the rate keeps growing. The reconnect watchdog in `services/discord.rs` replaces the `discord-presence` client every few seconds, but dropping a client does not stop its internal thread: every replaced client keeps retrying forever. After a minute there are 7+ retry threads, after an hour hundreds, each taking the app-state write lock and emitting a frontend event on every failure.

## What Changes

- Exactly one `discord-presence` client (and one retry thread) is alive at any time. A client is always shut down before it is replaced.
- The watchdog no longer replaces the client on a timer. The client's own retry loop (every 5 s) waits for Discord; the app only restarts the client after a lost connection, on a Client ID switch, and as a 60 s safety net for a retry loop that died.
- The RPC thread no longer sleeps for backoff, so queued commands are not applied seconds late.
- Activity updates and clears are skipped while Discord is offline instead of failing with `Connection has not been started`. The engine already resends the current presence when the connection comes up.
- Logging is transition-only: one line when Discord becomes unavailable, one when it is ready. The per-attempt `Failed to connect` line from the crate's connection manager is silenced by default and can be re-enabled through `RUST_LOG`.
- Losing the connection clears the Discord user in the UI once per outage instead of on every failed attempt.
- A reconnection after Discord restarts reports the Discord user again (today the ready event never fires a second time).

## Capabilities

### New Capabilities

- `discord-connection`: how the app connects to the local Discord client, waits for it when it is not running, recovers after it restarts, and reports connection state and logs.

### Modified Capabilities

None.

## Impact

- `src-tauri/src/services/discord.rs`: connection lifecycle, watchdog, callbacks, offline command handling.
- `src-tauri/src/services/logger.rs`: one default filter rule for the crate's connection-manager target.
- No change to Tauri commands, events, payload shapes, settings, the engine, or the frontend. The `connection-changed` and `discord-user-updated` events keep their names and payloads; `discord-user-updated` is emitted less often.

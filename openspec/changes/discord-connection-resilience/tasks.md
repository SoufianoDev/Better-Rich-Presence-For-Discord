# Tasks

## 1. Connection lifecycle

- [x] 1.1 Add a pure `OutageClock` in `services/discord.rs` (outage start, next forced restart every 60 s, reset on connect) with unit tests driven by explicit `Instant`s; verify with `cargo test outage_clock`
- [x] 1.2 Add `restart_client`, the single place that replaces a client: `shutdown()` the old one, bump the generation, create, register callbacks, start; verify no other `Client::new` assignment remains in the command loop (`grep -n "Client::new" src-tauri/src/services/discord.rs`)
- [x] 1.3 Rework callbacks to flip atomics only (`Ready`/`Connected`/`Disconnected`/`Error`), ignore stale generations, and run user-clearing, event emission, and logging on transitions only; verify by reading the log with Discord closed (one "waiting" line)
- [x] 1.4 Replace the backoff watchdog: remove the blocking sleeps and the backoff table, handle `restart_requested` and the `OutageClock` safety net on the 1 s tick; verify `cargo check` passes and no `thread::sleep` remains outside the Client ID switch wait
- [x] 1.5 Skip `SetActivity` / `ClearActivity` while offline (Client ID switch still happens) and use `shutdown()` on `Disconnect` and on a closed channel; verify no `Failed to set activity: Connection has not been started` line appears with Discord closed

## 2. Logging

- [x] 2.1 Add the default `discord_presence::connection::manager` → `Off` rule to `LogFilter::default()` with unit tests for the default and for a `RUST_LOG` override; verify with `cargo test logger`

## 3. Verification

- [x] 3.1 Run `cargo test` in `src-tauri/` and confirm it passes
- [x] 3.2 Manual check with Discord closed: running the dev binary shows one "waiting for Discord" line and no growing error rate (checked with two ~75 s runs of `target/debug/better-rich-presence`: one warn line, thread count 36 before and after the 60 s forced restart)
- [ ] 3.3 Manual check with Discord: start Discord after the app (presence appears), then restart Discord (user and presence come back)

## 4. Documentation

- [x] 4.1 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise) — N/A: no convention, workflow, or reference doc changed

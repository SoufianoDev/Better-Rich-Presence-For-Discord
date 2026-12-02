# Design

## Context

See `proposal.md` for the motivation. Facts about `discord-presence` 3.2 that shape the approach (read from the crate source):

- `Client::start()` spawns a thread running `send_and_receive_loop`. With `Client::new` it retries `connect()` every 5 s forever, calling the `Error` handler and logging `Failed to connect` (target `discord_presence::connection::manager`, level error) on each failure.
- `Client` has no `Drop`. Dropping a client leaves its thread running. Only `Client::shutdown(self)` stops it: it sends a stop signal, sets the crate-global `READY` flag to `false`, and joins the thread. The thread checks the stop signal once per loop iteration, so the join can take up to the error sleep (5 s).
- `READY` is a process-wide static. The `Ready` handler only fires while `READY` is `false`, and `set_activity` / `clear_activity` return `NotStarted` ("Connection has not been started") while it is `false`. Nothing but `shutdown()` resets it, so after a lost connection the `Ready` handler never fires again and a command can block on a response that never comes.
- `Connected` and `Disconnected` handlers fire on every connect and on every lost connection.
- A `ConnectionRefused` error (stale socket file) ends the thread instead of retrying, and the thread's liveness is not observable from outside.

The current watchdog replaces the client by assignment (`client = Client::new(..)`), leaking one thread per replacement, sleeps inside the command loop, and resets its backoff after every `SetActivity`, successful or not.

## Goals / Non-Goals

**Goals:**

- One live crate client and one retry thread at all times.
- No sleeping for backoff on the RPC thread.
- Quiet, transition-only logging and state updates.

**Non-Goals:**

- Moving Discord IPC into `infrastructure/` behind a publisher port. That belongs to the Clean Architecture migration and needs its own change.
- Changing the engine. It keeps sending commands regardless of connection state and keeps resending the current presence when `is_connected()` flips to `true`.
- Replacing or forking the `discord-presence` crate.

## Decisions

### The crate owns the retry loop; the app never replaces a client on a timer

Keep `Client::new` semantics (5 s error sleep, unlimited attempts) and let the single thread wait for Discord. A connect attempt only probes a handful of socket paths, so a fixed 5 s interval is cheap and picks Discord up faster than the old 60 s backoff ceiling.

Alternative considered: a single attempt per client (`with_error_config(.., Some(0))`) with app-side exponential backoff. Rejected: the thread exits after the first failure, after which `shutdown()` fails before resetting `READY`, and a dead thread makes a racing command block forever.

### Every replacement goes through one `restart` helper that shuts the old client down first

`restart_client` takes the old client by value, calls `shutdown()` (ignoring the error when the thread already ended), then builds, registers callbacks on, and starts the new client. It is the only place a client is created after startup. It is used for:

1. a Client ID switch,
2. a lost connection (so `READY` is reset, the `Ready` handler fires again with the user, and commands short-circuit with `NotStarted` while offline),
3. a 60 s safety net while disconnected, which covers a thread that ended on `ConnectionRefused`.

`Disconnect` and a closed command channel also call `shutdown()` instead of dropping the client.

### Callbacks only flip atomics; the RPC loop does the work

Callbacks run on the crate thread, where `shutdown()` would join itself. They only update shared flags:

- `Ready` / `Connected`: `connected = true`.
- `Disconnected`: `connected = false`, `restart_requested = true`.
- `Error`: `connected = false`.

Side effects (clearing the Discord user, emitting `discord-user-updated`, logging) happen only when `connected.swap(..)` reports a real transition, plus one "waiting for Discord" line guarded by an `outage_logged` flag that is cleared on connect.

Each client gets a generation number; callbacks compare it with the current generation and return early when stale, so a callback from a client that is being shut down cannot touch the shared state.

### No blocking sleeps in the command loop

The loop keeps its `recv_timeout(1 s)` tick. The tick handles `restart_requested` and the safety net through a small pure `OutageClock` (tracks when the outage started and when the next forced restart is due) that takes `Instant`s as arguments and is unit-tested without Discord. The only waits left are the bounded `shutdown()` join and, on a Client ID switch while previously connected, polling `connected` for up to 2 s so the first activity after the switch is not dropped.

### Commands are skipped while offline

`SetActivity` still performs a Client ID switch when needed, then applies the activity only if `connected` is `true`; otherwise it logs one debug line. A failed `set_activity` call is logged but does not change `connected`: the callbacks own that flag, and clearing it there would make the `Disconnected` callback miss the transition. `ClearActivity` is skipped silently while offline. The engine resends the current presence on reconnect, so no command cache is needed in the RPC thread.

### The crate's per-attempt error line is filtered by default

`LogFilter::default()` gets one extra rule: `discord_presence::connection::manager` → `Off`. Longest-prefix matching keeps the rest of the crate at the default `Warn`, and a `RUST_LOG` directive for that target (or a parent with a rule of its own) overrides it. The app's own transition lines carry the information instead.

## Risks / Trade-offs

- [`shutdown()` can block the RPC thread for up to 5 s] → It only runs on a real transition or once per 60 s while offline, when commands are being skipped anyway.
- [A command racing with a disconnect can still block inside the crate until Discord returns] → Same as today; the window is narrower because commands are gated on `connected` and `READY` is reset right after a disconnect.
- [Silencing the connection-manager target hides its other error lines (queued-activity failures)] → The app does not use the crate's queue; the target can be re-enabled with `RUST_LOG`.
- [A retry loop that ended on `ConnectionRefused` after having been connected cannot be shut down, so `READY` stays set and the next connection does not report the Discord user] → Presence still works through the `Connected` event; the user shows again after the next app start. Needs a stale socket file right after a working session, which is rare.
- [Fixed 5 s polling instead of backoff] → One cheap attempt every 5 s, constant over time, versus the current unbounded growth.

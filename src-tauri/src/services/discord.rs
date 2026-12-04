//! # Discord RPC Manager Module
//!
//! Manages the Discord Rich Presence IPC connection on a **dedicated `std::thread`**.
//!
//! The `discord-presence` crate is fully synchronous — calling any of its methods
//! from an async context would block the Tokio runtime. This module isolates all
//! RPC interactions on a background OS thread that communicates with the rest of
//! the app via `std::sync::mpsc`.
//!
//! ## Architecture
//!
//! ```text
//!  Engine (tokio) ──► DiscordHandle::send(cmd) ──► std::sync::mpsc ──► RPC Thread
//!                                                                       │
//!                                                        discord_presence::Client
//! ```
//!
//! ## Connection Lifecycle
//!
//! Exactly one `discord_presence::Client` (and its internal retry thread) is
//! alive at any time. While Discord is unavailable, the crate's own 5-second
//! retry loop waits for it to start. The RPC thread shuts the active client down
//! before starting a replacement on a lost connection, on a Client ID switch, or
//! on a 60-second safety-net interval while disconnected.

use crate::models::types::{EngineCommand, PresenceData, DEFAULT_CLIENT_ID};
use crate::services::browser_bridge::{BrowserBridgeHandle, BrowserBridgeStatus};
use discord_presence::models::rich_presence::DisplayType;
use log::{debug, error, info, warn};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

/// Safety-net interval for restarting a disconnected client whose internal
/// retry loop may have exited (e.g. on a stale socket `ConnectionRefused`).
const FORCED_RESTART_INTERVAL: Duration = Duration::from_secs(60);

/// Polling cadence and ceiling when waiting for a newly switched Client ID
/// connection to come up while Discord was already connected.
const CLIENT_SWITCH_POLL_INTERVAL: Duration = Duration::from_millis(50);
const CLIENT_SWITCH_WAIT_TIMEOUT: Duration = Duration::from_secs(2);

// ---------------------------------------------------------------------------
// OutageClock — pure safety-net timer for continuous outages
// ---------------------------------------------------------------------------

/// Tracks how long Discord has been continuously disconnected so the RPC loop
/// can trigger a safety-net client restart once every [`FORCED_RESTART_INTERVAL`].
#[derive(Debug, Default)]
struct OutageClock {
    last_attempt: Option<Instant>,
}

impl OutageClock {
    /// Returns `true` when a forced restart is due for a continuous outage.
    ///
    /// Resets when `connected` is `true`. On the first disconnected call,
    /// records the outage start and returns `false`; thereafter returns `true`
    /// once per [`FORCED_RESTART_INTERVAL`].
    fn restart_due(&mut self, connected: bool, now: Instant) -> bool {
        if connected {
            self.last_attempt = None;
            return false;
        }

        match self.last_attempt {
            None => {
                self.last_attempt = Some(now);
                false
            }
            Some(since) if now.saturating_duration_since(since) >= FORCED_RESTART_INTERVAL => {
                self.last_attempt = Some(now);
                true
            }
            Some(_) => false,
        }
    }

    /// Records that a client restart just completed at `now`, pushing the next
    /// forced restart to [`FORCED_RESTART_INTERVAL`] after `now`.
    fn restarted(&mut self, now: Instant) {
        self.last_attempt = Some(now);
    }
}

// ---------------------------------------------------------------------------
// ConnectionState — atomics shared across DiscordHandle, RPC loop, callbacks
// ---------------------------------------------------------------------------

#[derive(Default)]
struct ConnectionState {
    connected: AtomicBool,
    restart_requested: AtomicBool,
    outage_logged: AtomicBool,
    generation: AtomicU64,
}

// ---------------------------------------------------------------------------
// DiscordHandle — send-side interface for the rest of the app
// ---------------------------------------------------------------------------

/// A cloneable handle used by the engine to send commands to the Discord thread.
#[derive(Clone)]
pub struct DiscordHandle {
    tx: Sender<EngineCommand>,
    state: Arc<ConnectionState>,
    browser_bridge: BrowserBridgeHandle,
}

impl DiscordHandle {
    /// Send an RPC command to the Discord thread.
    ///
    /// Browser Mode does not publish through the extension. Both modes use the
    /// same official Discord desktop RPC transport; the bridge only supplies
    /// the selected Web account and tab context.
    pub fn send(&self, cmd: EngineCommand) -> bool {
        match self.tx.send(cmd) {
            Ok(()) => true,
            Err(e) => {
                error!("Failed to send command: {}", e);
                false
            }
        }
    }

    /// Switches transport and clears the previous activity before the new mode
    /// can publish.
    pub fn set_browser_mode(&self, enabled: bool) {
        let _ = self.tx.send(EngineCommand::ClearActivity);
        self.browser_bridge.set_enabled(enabled);
    }

    pub fn set_default_client_id(&self, client_id: u64) {
        self.browser_bridge.set_default_client_id(client_id);
    }

    pub fn browser_status(&self) -> BrowserBridgeStatus {
        self.browser_bridge.status()
    }

    pub fn shutdown_browser_bridge(&self) {
        self.browser_bridge.shutdown();
    }

    /// Check whether the Discord RPC transport is connected.
    pub fn is_connected(&self) -> bool {
        self.state.connected.load(Ordering::Acquire)
    }
}

// ---------------------------------------------------------------------------
// DiscordManager — spawns and owns the background RPC thread
// ---------------------------------------------------------------------------

/// Manages the lifecycle of the Discord RPC background thread.
pub struct DiscordManager {
    _handle: thread::JoinHandle<()>,
}

impl DiscordManager {
    /// Spawn the Discord RPC thread and return `(DiscordManager, DiscordHandle)`.
    ///
    /// The thread owns a single `discord_presence::Client`, processes
    /// `EngineCommand`s, and restarts the client (shutting down the previous
    /// one first) after a lost connection, on a Client ID switch, or on the
    /// 60-second safety-net interval while disconnected.
    pub fn new(
        app_handle: tauri::AppHandle,
        initial_client_id: u64,
        browser_bridge: BrowserBridgeHandle,
    ) -> (Self, DiscordHandle) {
        let (tx, rx): (Sender<EngineCommand>, Receiver<EngineCommand>) = std::sync::mpsc::channel();
        let state = Arc::new(ConnectionState::default());
        let state_clone = Arc::clone(&state);
        let bridge_for_thread = browser_bridge.clone();

        let handle = thread::Builder::new()
            .name("discord-rpc".into())
            .spawn(move || {
                Self::rpc_thread_main(
                    rx,
                    state_clone,
                    app_handle,
                    initial_client_id,
                    bridge_for_thread,
                );
            })
            .expect("Failed to spawn Discord RPC thread");

        let discord_handle = DiscordHandle {
            tx,
            state,
            browser_bridge,
        };
        (DiscordManager { _handle: handle }, discord_handle)
    }

    /// Register event callbacks for a specific client generation.
    ///
    /// Callbacks run on the crate's internal thread, so they only flip atomics
    /// and perform side effects on real state transitions. Stale generations
    /// return immediately so a shutting-down client cannot mutate shared state.
    fn register_callbacks(
        client: &mut discord_presence::Client,
        generation: u64,
        shared: Arc<ConnectionState>,
        app_handle: tauri::AppHandle,
        browser_bridge: BrowserBridgeHandle,
    ) {
        use crate::models::types::DiscordUser;
        use tauri::{Emitter, Manager};

        let shared_ready = Arc::clone(&shared);
        let app_ready = app_handle.clone();
        let bridge_ready = browser_bridge.clone();
        client
            .on_ready(move |ctx| {
                if shared_ready.generation.load(Ordering::Acquire) != generation {
                    return;
                }
                shared_ready.connected.store(true, Ordering::Release);
                shared_ready.outage_logged.store(false, Ordering::Release);

                info!("Discord RPC connection is ready");
                if let discord_presence::models::EventData::Ready(ref ready_event) = ctx.event {
                    if let Some(ref user) = ready_event.user {
                        let user_id = user.id.clone().unwrap_or_default();
                        let username = user.username.clone().unwrap_or_default();
                        let discriminator = user.discriminator.clone().unwrap_or_default();
                        let avatar = user.avatar.clone().unwrap_or_default();

                        if !user_id.is_empty() && !username.is_empty() {
                            bridge_ready.set_desktop_account(Some(&user_id));
                            let avatar_url = if avatar.is_empty() {
                                let disc = discriminator.parse::<u32>().unwrap_or(0);
                                format!(
                                    "https://cdn.discordapp.com/embed/avatars/{}.png",
                                    if disc > 0 { disc % 5 } else { 0 }
                                )
                            } else {
                                format!(
                                    "https://cdn.discordapp.com/avatars/{}/{}.png",
                                    user_id, avatar
                                )
                            };

                            let discord_user = DiscordUser {
                                id: user_id,
                                username,
                                avatar_url,
                            };

                            if let Some(state) =
                                app_ready.try_state::<crate::models::types::AppState>()
                            {
                                let mut inner = tauri::async_runtime::block_on(state.inner.write());
                                inner.discord_user = Some(discord_user.clone());
                            }

                            let _ = app_ready.emit("discord-user-updated", &discord_user);
                        }
                    }
                }
            })
            .persist();

        let shared_conn = Arc::clone(&shared);
        client
            .on_connected(move |_ctx| {
                if shared_conn.generation.load(Ordering::Acquire) != generation {
                    return;
                }
                shared_conn.connected.store(true, Ordering::Release);
                shared_conn.outage_logged.store(false, Ordering::Release);
            })
            .persist();

        let shared_disc = Arc::clone(&shared);
        let app_disc = app_handle.clone();
        let bridge_disc = browser_bridge.clone();
        client
            .on_disconnected(move |_ctx| {
                if shared_disc.generation.load(Ordering::Acquire) != generation {
                    return;
                }
                bridge_disc.set_desktop_account(None);
                if shared_disc.connected.swap(false, Ordering::AcqRel) {
                    handle_connection_lost(&shared_disc, &app_disc);
                }
                // Request a restart so shutdown() resets the crate's global READY
                // flag and Ready fires again with user info once Discord returns.
                shared_disc.restart_requested.store(true, Ordering::Release);
            })
            .persist();

        let shared_err = shared;
        let app_err = app_handle;
        let bridge_err = browser_bridge;
        client
            .on_error(move |_ctx| {
                if shared_err.generation.load(Ordering::Acquire) != generation {
                    return;
                }
                bridge_err.set_desktop_account(None);
                if shared_err.connected.swap(false, Ordering::AcqRel) {
                    handle_connection_lost(&shared_err, &app_err);
                } else if !shared_err.outage_logged.swap(true, Ordering::AcqRel) {
                    warn!("Discord is not running — waiting for it to start (checking every 5s)");
                }
            })
            .persist();
    }

    fn start_client(
        client_id: u64,
        generation: u64,
        shared: &Arc<ConnectionState>,
        app_handle: &tauri::AppHandle,
        browser_bridge: &BrowserBridgeHandle,
    ) -> discord_presence::Client {
        let mut client = discord_presence::Client::new(client_id);
        Self::register_callbacks(
            &mut client,
            generation,
            Arc::clone(shared),
            app_handle.clone(),
            browser_bridge.clone(),
        );
        client.start();
        client
    }

    /// Shut down the outgoing client before starting its replacement so only one
    /// crate retry thread exists and the crate-global READY flag is reset.
    fn restart_client(
        old: discord_presence::Client,
        client_id: u64,
        shared: &Arc<ConnectionState>,
        app_handle: &tauri::AppHandle,
        browser_bridge: &BrowserBridgeHandle,
    ) -> discord_presence::Client {
        // Advance generation first so any callback firing while the old thread
        // winds down becomes a no-op.
        let next_gen = shared.generation.fetch_add(1, Ordering::AcqRel) + 1;
        // Shutdown joins the crate thread and resets READY; ignore the error
        // when the thread already exited (e.g. after ConnectionRefused).
        let _ = old.shutdown();
        shared.connected.store(false, Ordering::Release);
        shared.restart_requested.store(false, Ordering::Release);
        Self::start_client(client_id, next_gen, shared, app_handle, browser_bridge)
    }

    fn shutdown_client(client: discord_presence::Client, shared: &ConnectionState) {
        shared.generation.fetch_add(1, Ordering::AcqRel);
        let _ = client.shutdown();
        shared.connected.store(false, Ordering::Release);
    }

    /// Poll `connected` briefly after a Client ID switch while previously
    /// connected so the first activity for the new Client ID is not dropped.
    fn wait_until_connected(shared: &ConnectionState, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        while !shared.connected.load(Ordering::Acquire) {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            thread::sleep(CLIENT_SWITCH_POLL_INTERVAL.min(deadline.saturating_duration_since(now)));
        }
    }

    /// Main loop for the RPC thread. Owns the single `discord_presence::Client`.
    fn rpc_thread_main(
        rx: Receiver<EngineCommand>,
        shared: Arc<ConnectionState>,
        app_handle: tauri::AppHandle,
        initial_client_id: u64,
        browser_bridge: BrowserBridgeHandle,
    ) {
        let mut current_client_id = initial_client_id;
        let mut pending_activity: Option<PresenceData> = None;
        let mut observed_connected = false;
        let mut outage = OutageClock::default();
        let initial_gen = shared.generation.load(Ordering::Acquire);
        let mut client = if current_client_id == DEFAULT_CLIENT_ID {
            info!("Discord Application ID is not configured; RPC is idle");
            None
        } else {
            info!("Starting local Discord IPC client");
            Some(Self::start_client(
                current_client_id,
                initial_gen,
                &shared,
                &app_handle,
                &browser_bridge,
            ))
        };

        loop {
            match rx.recv_timeout(Duration::from_secs(1)) {
                Ok(cmd) => match cmd {
                    EngineCommand::SetActivity { client_id, data } => {
                        if client_id == DEFAULT_CLIENT_ID {
                            pending_activity = None;
                            observed_connected = false;
                            if let Some(mut old_client) = client.take() {
                                if shared.connected.load(Ordering::Acquire) {
                                    let _ = old_client.clear_activity();
                                }
                                Self::shutdown_client(old_client, &shared);
                            }
                            current_client_id = DEFAULT_CLIENT_ID;
                            outage = OutageClock::default();
                            continue;
                        }

                        pending_activity = Some(data.clone());
                        let was_connected = shared.connected.load(Ordering::Acquire);
                        if client_id != current_client_id || client.is_none() {
                            if let Some(mut old_client) = client.take() {
                                if was_connected {
                                    let _ = old_client.clear_activity();
                                }
                                client = Some(Self::restart_client(
                                    old_client,
                                    client_id,
                                    &shared,
                                    &app_handle,
                                    &browser_bridge,
                                ));
                            } else {
                                let generation = shared.generation.load(Ordering::Acquire);
                                client = Some(Self::start_client(
                                    client_id,
                                    generation,
                                    &shared,
                                    &app_handle,
                                    &browser_bridge,
                                ));
                            }
                            current_client_id = client_id;
                            outage.restarted(Instant::now());
                            if was_connected {
                                Self::wait_until_connected(&shared, CLIENT_SWITCH_WAIT_TIMEOUT);
                            }
                        }

                        if shared.connected.load(Ordering::Acquire) {
                            if let Some(client) = client.as_mut() {
                                Self::apply_activity(client, &data, &browser_bridge);
                            }
                            observed_connected = true;
                        } else {
                            debug!("Discord offline — queued activity until IPC is ready");
                        }
                    }
                    EngineCommand::ClearActivity => {
                        pending_activity = None;
                        browser_bridge.clear_activity_publish_state();
                        if let Some(client) = client.as_mut() {
                            if shared.connected.load(Ordering::Acquire) {
                                if let Err(e) = client.clear_activity() {
                                    warn!("Failed to clear activity: {}", e);
                                }
                            }
                        }
                    }
                    EngineCommand::Disconnect => {
                        info!("Disconnect requested — shutting down");
                        browser_bridge.clear_activity_publish_state();
                        if let Some(mut client) = client.take() {
                            if shared.connected.load(Ordering::Acquire) {
                                let _ = client.clear_activity();
                            }
                            Self::shutdown_client(client, &shared);
                        }
                        return;
                    }
                },
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    if let Some(old_client) = client.take() {
                        let restart_requested =
                            shared.restart_requested.swap(false, Ordering::AcqRel);
                        let connected = shared.connected.load(Ordering::Acquire);
                        let forced_restart =
                            !restart_requested && outage.restart_due(connected, Instant::now());

                        if restart_requested || forced_restart {
                            if forced_restart {
                                debug!(
                                    "Discord remains unavailable after {}s; restarting local IPC client",
                                    FORCED_RESTART_INTERVAL.as_secs()
                                );
                            }
                            client = Some(Self::restart_client(
                                old_client,
                                current_client_id,
                                &shared,
                                &app_handle,
                                &browser_bridge,
                            ));
                            outage.restarted(Instant::now());
                        } else {
                            client = Some(old_client);
                        }
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    info!("Command channel closed — shutting down RPC thread");
                    if let Some(mut client) = client.take() {
                        if shared.connected.load(Ordering::Acquire) {
                            let _ = client.clear_activity();
                        }
                        Self::shutdown_client(client, &shared);
                    }
                    return;
                }
            }

            // Preserve the latest activity while Discord IPC is unavailable, then
            // publish it once when the connection becomes ready or reconnects.
            let connected = shared.connected.load(Ordering::Acquire);
            if connected && !observed_connected {
                if let (Some(client), Some(data)) = (client.as_mut(), pending_activity.as_ref()) {
                    Self::apply_activity(client, data, &browser_bridge);
                }
            }
            observed_connected = connected;
        }
    }

    /// Apply a `PresenceData` as a Discord activity.
    ///
    /// A failure does not touch the connection state: the crate's callbacks own
    /// it, and flipping it here would hide the lost-connection transition from them.
    fn apply_activity(
        client: &mut discord_presence::Client,
        data: &PresenceData,
        browser_bridge: &BrowserBridgeHandle,
    ) {
        // Helper to enforce Discord string limits (2 - 128 bytes)
        let format_string = |s: &str| -> String {
            let mut trimmed = s.trim().to_string();
            if trimmed.is_empty() {
                return String::new();
            }
            if trimmed.len() < 2 {
                trimmed.push_str("  ");
            }
            if trimmed.len() > 128 {
                let mut idx = 125;
                while !trimmed.is_char_boundary(idx) {
                    idx -= 1;
                }
                trimmed.truncate(idx);
                trimmed.push_str("...");
            }
            trimmed
        };

        let details = format_string(&data.details);
        let state = format_string(&data.state);
        // The engine already resolved these to URLs Discord can render.
        let large_image = data.large_image.trim().to_string();
        let large_text = format_string(&data.large_text);
        let small_image = data.small_image.trim().to_string();
        let small_text = format_string(&data.small_text);
        let timestamp = data.timestamp;

        let app_label = if !large_text.is_empty() {
            large_text.as_str()
        } else if !details.is_empty() {
            details.as_str()
        } else {
            "Unknown"
        };

        debug!("Updating Discord Rich Presence for {}", app_label);
        let publish_generation = browser_bridge.begin_activity_publish();

        match client.set_activity(|mut act| {
            // Discord ignores a `name` override and always titles the activity with
            // the Discord application's name, so the member list shows `details`.
            act = act.status_display(DisplayType::Details);
            if !details.is_empty() {
                act = act.details(&details);
            }
            if !state.is_empty() {
                act = act.state(&state);
            }

            act = act.assets(|mut assets| {
                if !large_image.is_empty() {
                    assets = assets.large_image(&large_image);
                }
                if !large_text.is_empty() {
                    assets = assets.large_text(&large_text);
                }
                if !small_image.is_empty() {
                    assets = assets.small_image(&small_image);
                }
                if !small_text.is_empty() {
                    assets = assets.small_text(&small_text);
                }
                assets
            });

            if timestamp > 0 {
                act = act.timestamps(|ts| ts.start(timestamp as u64));
            }

            act
        }) {
            Ok(_) => {
                browser_bridge.set_activity_publish_result(publish_generation, Ok(()))
            }
            Err(e) => {
                let message = e.to_string();
                browser_bridge.set_activity_publish_result(
                    publish_generation,
                    Err(message.clone()),
                );
                error!("Failed to set activity: {}", message);
            }
        }
    }
}

fn handle_connection_lost(shared: &ConnectionState, app_handle: &tauri::AppHandle) {
    use crate::models::types::DiscordUser;
    use tauri::{Emitter, Manager};

    shared.outage_logged.store(true, Ordering::Release);
    warn!("Discord connection lost — waiting for it to come back");

    if let Some(state) = app_handle.try_state::<crate::models::types::AppState>() {
        let mut inner = tauri::async_runtime::block_on(state.inner.write());
        inner.discord_user = None;
    }

    let _ = app_handle.emit("discord-user-updated", Option::<DiscordUser>::None);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outage_clock_not_due_while_connected() {
        let mut clock = OutageClock::default();
        let t0 = Instant::now();

        assert!(!clock.restart_due(true, t0));
        assert!(!clock.restart_due(true, t0 + FORCED_RESTART_INTERVAL));
        assert!(!clock.restart_due(true, t0 + FORCED_RESTART_INTERVAL * 2));
    }

    #[test]
    fn outage_clock_not_due_before_interval() {
        let mut clock = OutageClock::default();
        let t0 = Instant::now();

        assert!(!clock.restart_due(false, t0));
        assert!(!clock.restart_due(false, t0 + Duration::from_secs(30)));
        assert!(!clock.restart_due(false, t0 + FORCED_RESTART_INTERVAL - Duration::from_secs(1)));
    }

    #[test]
    fn outage_clock_due_at_interval() {
        let mut clock = OutageClock::default();
        let t0 = Instant::now();

        assert!(!clock.restart_due(false, t0));
        assert!(clock.restart_due(false, t0 + FORCED_RESTART_INTERVAL));
    }

    #[test]
    fn outage_clock_not_due_again_right_after_restarted() {
        let mut clock = OutageClock::default();
        let t0 = Instant::now();

        assert!(!clock.restart_due(false, t0));
        let t1 = t0 + FORCED_RESTART_INTERVAL;
        assert!(clock.restart_due(false, t1));

        clock.restarted(t1);
        assert!(!clock.restart_due(false, t1));
        assert!(!clock.restart_due(false, t1 + FORCED_RESTART_INTERVAL - Duration::from_secs(1)));
    }

    #[test]
    fn outage_clock_due_again_after_restarted_interval() {
        let mut clock = OutageClock::default();
        let t0 = Instant::now();

        assert!(!clock.restart_due(false, t0));
        let t1 = t0 + FORCED_RESTART_INTERVAL;
        assert!(clock.restart_due(false, t1));

        // Account for time spent joining the previous client during restart.
        let after_restart = t1 + Duration::from_secs(3);
        clock.restarted(after_restart);
        assert!(!clock.restart_due(
            false,
            after_restart + FORCED_RESTART_INTERVAL - Duration::from_secs(1)
        ));
        assert!(clock.restart_due(false, after_restart + FORCED_RESTART_INTERVAL));
    }

    #[test]
    fn outage_clock_resets_after_connect() {
        let mut clock = OutageClock::default();
        let t0 = Instant::now();

        assert!(!clock.restart_due(false, t0));
        assert!(!clock.restart_due(false, t0 + Duration::from_secs(50)));
        assert!(!clock.restart_due(true, t0 + Duration::from_secs(55)));

        let second_outage = t0 + Duration::from_secs(58);
        assert!(!clock.restart_due(false, second_outage));
        assert!(!clock.restart_due(false, t0 + FORCED_RESTART_INTERVAL));
        assert!(!clock.restart_due(
            false,
            second_outage + FORCED_RESTART_INTERVAL - Duration::from_secs(1)
        ));
        assert!(clock.restart_due(false, second_outage + FORCED_RESTART_INTERVAL));
    }

    #[test]
    fn outage_clock_restarted_delays_next_forced_restart() {
        let mut clock = OutageClock::default();
        let t0 = Instant::now();

        assert!(!clock.restart_due(false, t0));
        let switch_at = t0 + Duration::from_secs(20);
        clock.restarted(switch_at);

        assert!(!clock.restart_due(false, t0 + FORCED_RESTART_INTERVAL));
        assert!(clock.restart_due(false, switch_at + FORCED_RESTART_INTERVAL));
    }
}

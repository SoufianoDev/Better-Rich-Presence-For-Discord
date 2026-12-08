//! # Core Types Module
//!
//! Defines all shared data structures used throughout the Better Rich Presence app.
//! Every type that crosses the IPC boundary derives `Serialize` and `Deserialize`.
//! The priority system ensures that higher-priority sources (lower number) always
//! take precedence when multiple presence sources compete.

use serde::{Deserialize, Serialize};

/// Sentinel meaning that an app/rule should use the configured shared Application ID.
pub const DEFAULT_CLIENT_ID: u64 = 0;

/// Shared Discord Application ID injected by the fork's release build.
pub const BUILT_IN_CLIENT_ID: u64 = parse_client_id(env!("BRP_DISCORD_CLIENT_ID"));

const fn parse_client_id(raw: &str) -> u64 {
    let bytes = raw.as_bytes();
    let mut value = 0u64;
    let mut index = 0;
    while index < bytes.len() {
        let digit = bytes[index];
        if digit < b'0' || digit > b'9' {
            return 0;
        }
        value = match value.checked_mul(10) {
            Some(value) => match value.checked_add((digit - b'0') as u64) {
                Some(value) => value,
                None => return 0,
            },
            None => return 0,
        };
        index += 1;
    }
    value
}

pub const fn has_client_id() -> bool {
    BUILT_IN_CLIENT_ID != 0
}

pub fn parse_discord_application_id(value: &str) -> Option<u64> {
    let value = value.trim();
    if !(17..=20).contains(&value.len()) || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse::<u64>().ok().filter(|id| *id != 0)
}

pub fn effective_discord_application_id(use_custom: bool, custom_id: &str) -> u64 {
    if use_custom {
        parse_discord_application_id(custom_id).unwrap_or(DEFAULT_CLIENT_ID)
    } else {
        BUILT_IN_CLIENT_ID
    }
}

// ---------------------------------------------------------------------------
// PresenceState — lifecycle state of the connection & engine
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// PresenceState — lifecycle state of the connection & engine
// ---------------------------------------------------------------------------

/// Lifecycle state of the Discord connection and presence engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PresenceState {
    /// Not connected to Discord.
    Disconnected,
    /// Connected to IPC but waiting for Discord Ready event.
    WaitingDiscord,
    /// Fully connected and operational.
    Connected,
    /// Presence paused because a game with its own Rich Presence was detected.
    PausedByGame,
    /// Currently pushing an activity update.
    Updating,
}

impl Default for PresenceState {
    fn default() -> Self {
        Self::Disconnected
    }
}

// ---------------------------------------------------------------------------
// AppRule — a user-defined or preset rule that maps a process to a presence
// ---------------------------------------------------------------------------

/// A rule that maps a running process to a Discord Rich Presence configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppRule {
    /// The executable file name to match (e.g., `"code.exe"`).
    pub process_name: String,
    /// Human-readable name shown in the UI (e.g., `"Visual Studio Code"`).
    pub display_name: String,
    /// The "details" line shown on Discord.
    pub details: String,
    /// The "state" line shown on Discord.
    pub state: String,
    /// Asset key for the large image (must match a Discord app asset).
    pub large_image: String,
    /// Whether this rule is currently active.
    pub enabled: bool,
    /// Custom Discord Client ID override for this rule.
    #[serde(default)]
    pub client_id: Option<String>,
}

impl AppRule {
    /// Convenience constructor.
    pub fn new(
        process_name: impl Into<String>,
        display_name: impl Into<String>,
        details: impl Into<String>,
        state: impl Into<String>,
        large_image: impl Into<String>,
    ) -> Self {
        Self {
            process_name: process_name.into(),
            display_name: display_name.into(),
            details: details.into(),
            state: state.into(),
            large_image: large_image.into(),
            enabled: true,
            client_id: None,
        }
    }
}

// ---------------------------------------------------------------------------
// PresenceData — the payload sent to Discord
// ---------------------------------------------------------------------------

/// The data payload that describes the current Rich Presence shown on Discord.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresenceData {
    /// Bold title Discord shows: the Discord application's registered name
    /// (Discord ignores overrides). Filled in by the engine before publishing.
    #[serde(default)]
    pub activity_name: String,
    /// First line under the title; the app name for generated presences (e.g., "Firefox").
    pub details: String,
    /// Second line under the title; what the user is doing (e.g., "Browsing GitHub").
    pub state: String,
    /// Large image: an image URL, or a catalog id / asset key the engine resolves to one.
    pub large_image: String,
    /// Tooltip text for the large image.
    pub large_text: String,
    /// Asset key for the small image.
    pub small_image: String,
    /// Tooltip text for the small image.
    pub small_text: String,
    /// Unix epoch timestamp (seconds) for the elapsed timer.
    pub timestamp: i64,
}

impl Default for PresenceData {
    fn default() -> Self {
        Self {
            activity_name: String::from(crate::domain::presence::DEFAULT_ACTIVITY_NAME),
            details: String::from("Browsing the PC"),
            state: String::from("Just chilling..."),
            large_image: String::from(crate::domain::presence::LOGO_IMAGE_URL),
            large_text: String::from("Better Rich Presence"),
            small_image: String::new(),
            small_text: String::new(),
            timestamp: chrono::Utc::now().timestamp(),
        }
    }
}

// ---------------------------------------------------------------------------
// DiscordUser — Discord user profile info
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiscordUser {
    pub id: String,
    pub username: String,
    pub avatar_url: String,
}

// ---------------------------------------------------------------------------
// EngineEvent — events flowing from watchers into the engine
// ---------------------------------------------------------------------------

/// Events produced by watchers and consumed by the presence engine.
#[derive(Debug, Clone)]
pub enum EngineEvent {
    /// The foreground window changed to a new process.
    WindowChanged {
        process_name: String,
        /// Full executable path when available (used to disambiguate browser
        /// forks that share an upstream binary name such as `chrome.exe`).
        exe_path: Option<String>,
        /// Alternative lowercase names for the same app (e.g. the Linux window
        /// class or kernel process name). The engine tries them, in order, when
        /// `process_name` matches no rule or catalog entry. Empty on Windows.
        aliases: Vec<String>,
        window_title: String,
        is_prioritized: bool,
        foreground_app: Option<String>,
    },
    /// Command to clear the presence.
    ClearPresence,
    /// Idle status. Sent on every change of the idle-minute count while idle,
    /// and once with `idle: false` when the user becomes active again.
    IdleChanged { idle: bool, idle_minutes: u32 },
    /// A Claude Code HTTP hook event arrived on the localhost receiver.
    ClaudeCodeEvent(crate::domain::claude_code::ClaudeHookPayload),
    /// The user pinned or unpinned a specific Claude Code chat session.
    SelectClaudeCodeSession(Option<String>),
    /// The user disconnected Claude Code hooks from Settings.
    ClaudeCodeDisconnected,
    /// Settings affecting Claude Code integration changed.
    ClaudeCodeConfigChanged,
    /// The application is shutting down.
    Shutdown,
}

// ---------------------------------------------------------------------------
// ClaudeCodeStatus — snapshot of Claude Code hook & session state for UI
// ---------------------------------------------------------------------------

/// Summary of a single live Claude Code chat session, exposed to the frontend.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ClaudeSessionSummary {
    pub session_id: String,
    pub project_name: Option<String>,
    pub chat_title: Option<String>,
    pub activity: String,
    pub is_waiting: bool,
    pub model: Option<String>,
    pub git_branch: Option<String>,
    pub started_at: i64,
    pub last_event_at: i64,
}

/// Live status of the Claude Code HTTP hook integration, exposed to the frontend.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ClaudeCodeStatus {
    /// Whether Better RPC's hooks are installed in `~/.claude/settings.json`.
    pub install_state: crate::domain::claude_code::ClaudeHookInstallState,
    /// Resolved path to the Claude Code `settings.json` file.
    pub settings_path: String,
    /// Localhost HTTP endpoint URL configured for hooks.
    pub endpoint_url: String,
    /// Whether the embedded localhost HTTP receiver is listening.
    pub server_listening: bool,
    /// Bind error if the listener failed to start, or config read error if any.
    pub server_error: Option<String>,
    /// Number of currently tracked unexpired Claude Code sessions.
    pub active_sessions: usize,
    /// Project name of the active Claude Code session, if any.
    pub active_project: Option<String>,
    /// Formatted activity line of the active Claude Code session, if any.
    pub active_activity: Option<String>,
    /// All active unexpired sessions ordered by most recent activity.
    pub sessions: Vec<ClaudeSessionSummary>,
    /// Session currently driving Discord Rich Presence (pinned or auto-selected).
    pub selected_session_id: Option<String>,
    /// User-pinned session ID, or `None` when auto-following the latest chat.
    pub pinned_session_id: Option<String>,
}

impl Default for ClaudeCodeStatus {
    fn default() -> Self {
        let port = crate::domain::claude_code::DEFAULT_CLAUDE_CODE_PORT;
        Self {
            install_state: crate::domain::claude_code::ClaudeHookInstallState::NotInstalled,
            settings_path: String::new(),
            endpoint_url: crate::services::claude_code_config::hook_endpoint_url(port),
            server_listening: false,
            server_error: None,
            active_sessions: 0,
            active_project: None,
            active_activity: None,
            sessions: Vec::new(),
            selected_session_id: None,
            pinned_session_id: None,
        }
    }
}

// ---------------------------------------------------------------------------
// EngineCommand — commands sent to the Discord RPC thread
// ---------------------------------------------------------------------------

/// Commands sent from the engine to the dedicated Discord RPC thread.
#[derive(Debug, Clone)]
pub enum EngineCommand {
    /// Set/update the current activity on Discord.
    SetActivity { client_id: u64, data: PresenceData },
    /// Clear the current activity.
    ClearActivity,
    /// Gracefully disconnect from Discord IPC.
    Disconnect,
}

// ---------------------------------------------------------------------------
// ConnectionInfo — snapshot of Discord connection health
// ---------------------------------------------------------------------------

/// Snapshot of the Discord IPC connection health, emitted to the frontend.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionInfo {
    /// Whether the IPC pipe is connected.
    pub connected: bool,
    /// Current lifecycle state.
    pub state: PresenceState,
    /// Last error message, if any.
    pub last_error: Option<String>,
    /// How many reconnect attempts have been made since last success.
    pub reconnect_attempts: u32,
}

impl Default for ConnectionInfo {
    fn default() -> Self {
        Self {
            connected: false,
            state: PresenceState::Disconnected,
            last_error: None,
            reconnect_attempts: 0,
        }
    }
}

// ---------------------------------------------------------------------------
// PriorityInfo — priority mode feedback sent to UI
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriorityInfo {
    pub active: bool,
    pub prioritized_app: Option<String>,
    pub foreground_app: Option<String>,
}

impl Default for PriorityInfo {
    fn default() -> Self {
        Self {
            active: false,
            prioritized_app: None,
            foreground_app: None,
        }
    }
}

// ---------------------------------------------------------------------------
// Settings — user-configurable application settings
// ---------------------------------------------------------------------------

fn default_claude_code_enabled() -> bool {
    true
}

fn default_claude_code_port() -> u16 {
    crate::domain::claude_code::DEFAULT_CLAUDE_CODE_PORT
}

fn default_claude_code_timeout_minutes() -> u32 {
    crate::domain::claude_code::DEFAULT_CLAUDE_CODE_TIMEOUT_MINUTES
}

fn default_claude_code_show_chat_title() -> bool {
    false
}

fn default_update_check_enabled() -> bool {
    false
}

fn default_onboarding_completed() -> bool {
    true
}

/// User-configurable application settings, persisted via `tauri-plugin-store`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// Optional user-owned Discord Application ID, persisted locally; empty uses the built-in app ID.
    #[serde(default)]
    pub discord_application_id: String,
    /// Whether to use the user's own Discord application instead of the original one.
    #[serde(default)]
    pub use_custom_discord_application_id: bool,
    /// Publish to a selected Discord Web tab instead of Discord Desktop.
    #[serde(default)]
    pub browser_mode_enabled: bool,
    /// Whether the user has acknowledged the Browser Mode experimental warning.
    #[serde(default)]
    pub browser_mode_warning_acknowledged: bool,
    /// Whether idle detection is enabled.
    pub idle_enabled: bool,
    /// Minutes of inactivity before switching to Idle presence.
    pub idle_threshold_minutes: u32,
    /// Custom message shown when idle.
    pub idle_message: String,
    /// Whether the app should start with the OS.
    pub autostart_enabled: bool,
    /// Minimum seconds between processing window-change events (debounce).
    pub debounce_seconds: u64,
    /// Seconds to wait before committing a window change (anti-flicker).
    pub settle_delay_seconds: u64,
    /// Whether priority mode is enabled (scans background tasks for higher priority rules).
    pub priority_mode_enabled: bool,
    /// Master switch to enable/disable the rich presence entirely.
    pub global_enabled: bool,
    /// Whether the first-run guide has been completed or skipped.
    /// Missing in older settings files means the user has already used the app.
    #[serde(default = "default_onboarding_completed")]
    pub onboarding_completed: bool,
    /// Whether an active Claude Code session takes priority over window detection.
    #[serde(default = "default_claude_code_enabled")]
    pub claude_code_enabled: bool,
    /// Localhost port for the Claude Code HTTP hook receiver.
    #[serde(default = "default_claude_code_port")]
    pub claude_code_port: u16,
    /// Minutes of inactivity before a waiting Claude Code session auto-expires.
    #[serde(default = "default_claude_code_timeout_minutes")]
    pub claude_code_timeout_minutes: u32,
    /// Whether to include the active chat title in Discord's `state` line.
    #[serde(default = "default_claude_code_show_chat_title")]
    pub claude_code_show_chat_title: bool,
    /// Whether new versions are looked up automatically.
    #[serde(default = "default_update_check_enabled")]
    pub update_check_enabled: bool,
    /// Number of separate app sessions that successfully connected to Discord.
    #[serde(default)]
    pub support_successful_sessions: u32,
    /// Unix timestamp in milliseconds until the support reminder stays hidden.
    #[serde(default)]
    pub support_prompt_snoozed_until: i64,
    /// Whether the user permanently dismissed the support reminder.
    #[serde(default)]
    pub support_prompt_dismissed: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            discord_application_id: String::new(),
            use_custom_discord_application_id: false,
            browser_mode_enabled: false,
            browser_mode_warning_acknowledged: false,
            idle_enabled: true,
            idle_threshold_minutes: 5,
            idle_message: String::from("Away"),
            autostart_enabled: false,
            debounce_seconds: 2,
            settle_delay_seconds: 3,
            priority_mode_enabled: true,
            global_enabled: true,
            onboarding_completed: false,
            claude_code_enabled: default_claude_code_enabled(),
            claude_code_port: default_claude_code_port(),
            claude_code_timeout_minutes: default_claude_code_timeout_minutes(),
            claude_code_show_chat_title: default_claude_code_show_chat_title(),
            update_check_enabled: default_update_check_enabled(),
            support_successful_sessions: 0,
            support_prompt_snoozed_until: 0,
            support_prompt_dismissed: false,
        }
    }
}

// ---------------------------------------------------------------------------
// AppError — custom error type returned to the frontend
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, serde::Serialize)]
#[serde(tag = "type", content = "message")]
pub enum AppError {
    Store(String),
    Serialization(String),
    System(String),
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Store(msg) => write!(f, "Storage error: {}", msg),
            Self::Serialization(msg) => write!(f, "Serialization error: {}", msg),
            Self::System(msg) => write!(f, "System error: {}", msg),
        }
    }
}

impl std::error::Error for AppError {}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        Self::Serialization(err.to_string())
    }
}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        Self::System(err.to_string())
    }
}

// ---------------------------------------------------------------------------
// AppStateInner — raw shared state
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct AppStateInner {
    pub app_rules: Vec<AppRule>,
    pub current_presence: Option<PresenceData>,
    pub presence_state: PresenceState,
    pub connection_info: ConnectionInfo,
    pub settings: Settings,
    pub current_client_id: u64,
    pub discord_user: Option<DiscordUser>,
    pub claude_code_status: ClaudeCodeStatus,
}

// ---------------------------------------------------------------------------
// AppState — unified application state manager
// ---------------------------------------------------------------------------

use crate::services::discord::DiscordHandle;
use std::sync::Arc;
use tauri::Emitter;
use tauri_plugin_store::StoreExt;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct AppState {
    pub inner: Arc<RwLock<AppStateInner>>,
    pub app_handle: tauri::AppHandle,
    pub discord_handle: DiscordHandle,
    pub hook_token: String,
    pub claude_server: crate::services::claude_code_server::ClaudeServerManager,
}

impl AppState {
    pub fn new(
        app_handle: tauri::AppHandle,
        discord_handle: DiscordHandle,
        app_rules: Vec<AppRule>,
        settings: Settings,
        hook_token: String,
        claude_server: crate::services::claude_code_server::ClaudeServerManager,
    ) -> Self {
        let mut claude_code_status = ClaudeCodeStatus::default();
        claude_code_status.endpoint_url =
            crate::services::claude_code_config::hook_endpoint_url(settings.claude_code_port);
        if let Ok(path) = crate::services::claude_code_config::resolve_settings_path() {
            claude_code_status.settings_path = path.display().to_string();
            if let Ok(state) = crate::services::claude_code_config::inspect_settings_file(
                &path,
                settings.claude_code_port,
                &hook_token,
            ) {
                claude_code_status.install_state = state;
            }
        }

        let current_client_id = effective_discord_application_id(
            settings.use_custom_discord_application_id,
            &settings.discord_application_id,
        );
        let browser_mode_enabled = settings.browser_mode_enabled;
        discord_handle.set_default_client_id(current_client_id);
        let inner = AppStateInner {
            app_rules,
            current_presence: None,
            presence_state: PresenceState::Disconnected,
            connection_info: ConnectionInfo::default(),
            settings,
            current_client_id,
            discord_user: None,
            claude_code_status,
        };
        let state = Self {
            inner: Arc::new(RwLock::new(inner)),
            app_handle,
            discord_handle,
            hook_token,
            claude_server,
        };
        state.discord_handle.set_browser_mode(browser_mode_enabled);
        state
    }

    // App Rules Methods
    pub async fn get_app_rules(&self) -> Vec<AppRule> {
        self.inner.read().await.app_rules.clone()
    }

    pub async fn update_app_rule(&self, rule: AppRule) -> Result<(), AppError> {
        let mut inner = self.inner.write().await;
        if let Some(pos) = inner
            .app_rules
            .iter()
            .position(|r| r.process_name == rule.process_name)
        {
            inner.app_rules[pos] = rule;
            self.save_rules_to_store(&inner.app_rules)?;
        }
        Ok(())
    }

    pub async fn add_app_rule(&self, rule: AppRule) -> Result<(), AppError> {
        let mut inner = self.inner.write().await;
        if !inner
            .app_rules
            .iter()
            .any(|r| r.process_name == rule.process_name)
        {
            inner.app_rules.push(rule);
            self.save_rules_to_store(&inner.app_rules)?;
        }
        Ok(())
    }

    pub async fn delete_app_rule(&self, process_name: &str) -> Result<(), AppError> {
        let mut inner = self.inner.write().await;
        inner.app_rules.retain(|r| r.process_name != process_name);
        self.save_rules_to_store(&inner.app_rules)?;
        Ok(())
    }

    pub async fn reset_app_rules_to_defaults(&self) -> Result<(), AppError> {
        let mut inner = self.inner.write().await;
        inner.app_rules = crate::models::presets::default_app_rules();
        self.save_rules_to_store(&inner.app_rules)?;
        Ok(())
    }

    pub async fn reorder_app_rules(
        &self,
        process_names_order: Vec<String>,
    ) -> Result<(), AppError> {
        let mut inner = self.inner.write().await;

        let mut new_rules = Vec::new();
        // First add rules in the new order
        for name in &process_names_order {
            if let Some(rule) = inner.app_rules.iter().find(|r| &r.process_name == name) {
                new_rules.push(rule.clone());
            }
        }

        // Then append any rules that were missing from the order array
        for rule in &inner.app_rules {
            if !process_names_order.contains(&rule.process_name) {
                new_rules.push(rule.clone());
            }
        }

        inner.app_rules = new_rules;
        self.save_rules_to_store(&inner.app_rules)?;
        Ok(())
    }

    fn save_rules_to_store(&self, rules: &[AppRule]) -> Result<(), AppError> {
        let store = self
            .app_handle
            .store("rules.json")
            .map_err(|e| AppError::Store(e.to_string()))?;
        store.set("app_rules", serde_json::to_value(rules)?);
        store.save().map_err(|e| AppError::Store(e.to_string()))?;
        Ok(())
    }

    // Settings Methods
    pub async fn get_settings(&self) -> Settings {
        self.inner.read().await.settings.clone()
    }

    pub async fn update_settings(&self, settings: Settings) -> Result<(), AppError> {
        let application_id = if settings.use_custom_discord_application_id {
            parse_discord_application_id(&settings.discord_application_id)
                .ok_or_else(|| AppError::System("Invalid Discord Application ID".into()))?
        } else {
            BUILT_IN_CLIENT_ID
        };

        let mut presence_cleared = false;
        {
            let mut inner = self.inner.write().await;
            let was_enabled = inner.settings.global_enabled;
            let browser_mode_changed =
                inner.settings.browser_mode_enabled != settings.browser_mode_enabled;
            let previous_id = effective_discord_application_id(
                inner.settings.use_custom_discord_application_id,
                &inner.settings.discord_application_id,
            );
            let changed_id = previous_id != application_id;
            let uses_shared_id = inner.current_client_id == previous_id
                || inner.current_client_id == DEFAULT_CLIENT_ID;

            inner.settings = settings.clone();
            if changed_id && uses_shared_id {
                inner.current_client_id = application_id;
            }

            self.discord_handle.set_default_client_id(application_id);
            if browser_mode_changed {
                self.discord_handle
                    .set_browser_mode(settings.browser_mode_enabled);
            }

            let store = self
                .app_handle
                .store("settings.json")
                .map_err(|e| AppError::Store(e.to_string()))?;
            store.set("config", serde_json::to_value(&settings)?);
            store.save().map_err(|e| AppError::Store(e.to_string()))?;

            if was_enabled && !settings.global_enabled {
                self.discord_handle.send(EngineCommand::ClearActivity);
            } else if browser_mode_changed {
                // Never carry the other mode's presence across a switch. The
                // engine publishes the selected mode's presence on its next tick.
                inner.current_presence = None;
                inner.current_client_id = DEFAULT_CLIENT_ID;
                self.discord_handle.send(EngineCommand::ClearActivity);
                presence_cleared = true;
            } else if changed_id && uses_shared_id && settings.global_enabled {
                if let Some(presence) = &inner.current_presence {
                    self.discord_handle.send(EngineCommand::SetActivity {
                        client_id: application_id,
                        data: presence.clone(),
                    });
                }
            } else if !was_enabled && settings.global_enabled {
                if let Some(presence) = &inner.current_presence {
                    self.discord_handle.send(EngineCommand::SetActivity {
                        client_id: inner.current_client_id,
                        data: presence.clone(),
                    });
                }
            }
        }

        if presence_cleared {
            let _ = self
                .app_handle
                .emit("presence-updated", Option::<PresenceData>::None);
        }
        let _ = self.app_handle.emit("settings-updated", &settings);
        crate::interface::tray::refresh_tray_from_state(self).await;
        Ok(())
    }

    // State Queries
    pub async fn get_current_presence(&self) -> Option<PresenceData> {
        self.inner.read().await.current_presence.clone()
    }

    pub async fn get_presence_state(&self) -> PresenceState {
        self.inner.read().await.presence_state
    }

    pub async fn get_discord_user(&self) -> Option<DiscordUser> {
        self.inner.read().await.discord_user.clone()
    }

    pub async fn get_connection_status(&self) -> ConnectionInfo {
        self.inner.read().await.connection_info.clone()
    }

    // Engine Helpers
    pub async fn update_connection_status(
        &self,
        is_connected: bool,
    ) -> (bool, bool, PresenceState) {
        let mut inner = self.inner.write().await;
        let mut conn_changed = false;
        let mut state_changed = false;

        if inner.connection_info.connected != is_connected {
            inner.connection_info.connected = is_connected;
            inner.connection_info.state = if is_connected {
                PresenceState::Connected
            } else {
                PresenceState::Disconnected
            };
            conn_changed = true;
        }

        let new_state = inner.connection_info.state;
        if inner.presence_state != new_state {
            inner.presence_state = new_state;
            state_changed = true;
        }

        (conn_changed, state_changed, new_state)
    }

    pub async fn set_presence_state(&self, presence_state: PresenceState) -> bool {
        let mut inner = self.inner.write().await;
        if inner.presence_state != presence_state {
            inner.presence_state = presence_state;
            inner.connection_info.state = presence_state;
            true
        } else {
            false
        }
    }

    pub async fn update_presence_data(&self, client_id: u64, new_data: PresenceData) -> bool {
        let mut inner = self.inner.write().await;
        let client_id = if client_id == DEFAULT_CLIENT_ID {
            effective_discord_application_id(
                inner.settings.use_custom_discord_application_id,
                &inner.settings.discord_application_id,
            )
        } else {
            client_id
        };
        let mut changed = false;

        if inner.current_presence.as_ref() != Some(&new_data)
            || inner.current_client_id != client_id
        {
            inner.current_presence = Some(new_data.clone());
            inner.current_client_id = client_id;
            changed = true;
        }

        changed
    }

    pub async fn clear_presence_data(&self) -> bool {
        let mut inner = self.inner.write().await;
        if inner.current_presence.take().is_some() {
            inner.current_client_id = DEFAULT_CLIENT_ID;
            true
        } else {
            false
        }
    }

    // Claude Code Status Helpers
    pub async fn get_claude_code_status(&self) -> ClaudeCodeStatus {
        self.inner.read().await.claude_code_status.clone()
    }

    pub async fn set_claude_server_status(
        &self,
        port: u16,
        listening: bool,
        error: Option<String>,
    ) {
        let mut inner = self.inner.write().await;
        inner.claude_code_status.endpoint_url =
            crate::services::claude_code_config::hook_endpoint_url(port);
        inner.claude_code_status.server_listening = listening;
        inner.claude_code_status.server_error = error;
    }

    pub async fn set_claude_session_snapshot(
        &self,
        active_sessions: usize,
        active_project: Option<String>,
        active_activity: Option<String>,
        sessions: Vec<ClaudeSessionSummary>,
        selected_session_id: Option<String>,
        pinned_session_id: Option<String>,
    ) -> bool {
        let mut inner = self.inner.write().await;
        let status = &mut inner.claude_code_status;
        if status.active_sessions != active_sessions
            || status.active_project != active_project
            || status.active_activity != active_activity
            || status.sessions != sessions
            || status.selected_session_id != selected_session_id
            || status.pinned_session_id != pinned_session_id
        {
            status.active_sessions = active_sessions;
            status.active_project = active_project;
            status.active_activity = active_activity;
            status.sessions = sessions;
            status.selected_session_id = selected_session_id;
            status.pinned_session_id = pinned_session_id;
            true
        } else {
            false
        }
    }

    pub async fn refresh_claude_install_status(&self) -> Result<ClaudeCodeStatus, AppError> {
        let port = self.inner.read().await.settings.claude_code_port;
        let path = crate::services::claude_code_config::resolve_settings_path()
            .map_err(AppError::System)?;
        let install_state = crate::services::claude_code_config::inspect_settings_file(
            &path,
            port,
            &self.hook_token,
        )
        .map_err(AppError::System)?;

        let mut inner = self.inner.write().await;
        inner.claude_code_status.install_state = install_state;
        inner.claude_code_status.settings_path = path.display().to_string();
        inner.claude_code_status.endpoint_url =
            crate::services::claude_code_config::hook_endpoint_url(port);
        Ok(inner.claude_code_status.clone())
    }

    pub async fn sync_claude_server(&self, tx: tokio::sync::mpsc::Sender<EngineEvent>) {
        let (enabled, port, installed) = {
            let inner = self.inner.read().await;
            (
                inner.settings.claude_code_enabled,
                inner.settings.claude_code_port,
                inner.claude_code_status.install_state
                    == crate::domain::claude_code::ClaudeHookInstallState::Installed,
            )
        };
        self.claude_server
            .sync(
                enabled && installed,
                port,
                self.hook_token.clone(),
                tx,
                self.clone(),
            )
            .await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discord_application_id_parser_accepts_valid_ids() {
        assert_eq!(
            parse_discord_application_id("1234567890123456789"),
            Some(1234567890123456789)
        );
        assert_eq!(
            parse_discord_application_id("123456789012345678"),
            Some(123456789012345678)
        );
    }

    #[test]
    fn application_id_mode_uses_built_in_or_custom_id_without_fallback() {
        assert_eq!(
            effective_discord_application_id(false, "123456789012345678"),
            BUILT_IN_CLIENT_ID
        );
        assert_eq!(
            effective_discord_application_id(true, "123456789012345678"),
            123456789012345678
        );
        assert_eq!(
            effective_discord_application_id(true, ""),
            DEFAULT_CLIENT_ID
        );
    }

    #[test]
    fn fresh_settings_show_first_run_onboarding() {
        assert!(!Settings::default().onboarding_completed);
    }

    #[test]
    fn legacy_settings_default_to_completed_onboarding() {
        let legacy = r#"{
            "idle_enabled": true,
            "idle_threshold_minutes": 10,
            "idle_message": "Away",
            "autostart_enabled": false,
            "debounce_seconds": 15,
            "settle_delay_seconds": 3,
            "priority_mode_enabled": true,
            "global_enabled": true
        }"#;
        let parsed: Settings = serde_json::from_str(legacy).unwrap();
        assert!(parsed.onboarding_completed);
    }

    #[test]
    fn discord_application_id_parser_rejects_invalid_ids() {
        for invalid in ["", "123", "0000000000000000000", "12345678901234567x"] {
            assert_eq!(parse_discord_application_id(invalid), None);
        }
    }

    #[test]
    fn legacy_settings_json_deserializes_with_claude_code_defaults() {
        let legacy = r#"{
            "idle_enabled": true,
            "idle_threshold_minutes": 10,
            "idle_message": "Away",
            "autostart_enabled": false,
            "debounce_seconds": 15,
            "settle_delay_seconds": 3,
            "priority_mode_enabled": true,
            "global_enabled": true
        }"#;
        let parsed: Settings = serde_json::from_str(legacy).unwrap();
        assert!(parsed.claude_code_enabled);
        assert_eq!(
            parsed.claude_code_port,
            crate::domain::claude_code::DEFAULT_CLAUDE_CODE_PORT
        );
        assert_eq!(
            parsed.claude_code_timeout_minutes,
            crate::domain::claude_code::DEFAULT_CLAUDE_CODE_TIMEOUT_MINUTES
        );
        assert!(!parsed.claude_code_show_chat_title);
        assert!(parsed.discord_application_id.is_empty());
        assert!(!parsed.use_custom_discord_application_id);
        assert!(!parsed.browser_mode_warning_acknowledged);
        assert_eq!(parsed.support_successful_sessions, 0);
        assert_eq!(parsed.support_prompt_snoozed_until, 0);
        assert!(!parsed.support_prompt_dismissed);
    }

    #[test]
    fn fresh_settings_do_not_acknowledge_browser_mode_warning() {
        assert!(!Settings::default().browser_mode_warning_acknowledged);
    }

    #[test]
    fn fresh_settings_start_with_no_support_prompt_history() {
        let settings = Settings::default();
        assert_eq!(settings.support_successful_sessions, 0);
        assert_eq!(settings.support_prompt_snoozed_until, 0);
        assert!(!settings.support_prompt_dismissed);
    }
}

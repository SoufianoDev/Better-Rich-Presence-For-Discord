export type PresenceState =
  | "Disconnected"
  | "WaitingDiscord"
  | "Connected"
  | "PausedByGame"
  | "Updating";

export interface AppRule {
  process_name: string;
  display_name: string;
  details: string;
  state: string;
  large_image: string;
  enabled: boolean;
  client_id?: string;
}

export interface PresenceData {
  /** Bold title Discord shows: the Discord application's name (e.g. "Better Rich Presence"). */
  activity_name?: string;
  /** First line; the app name for detected apps (e.g. "Firefox"). Member lists show "Playing <details>". */
  details: string;
  state: string;
  large_image: string;
  large_text: string;
  small_image?: string;
  small_text?: string;
  timestamp: number | null;
}

export interface ConnectionInfo {
  connected: boolean;
  state: PresenceState;
  last_error: string | null;
  reconnect_attempts: number;
}

export interface Settings {
  /** User-owned Discord Application ID, saved locally when custom mode is selected. */
  discord_application_id: string;
  /** Whether to use the user's application instead of the original one. */
  use_custom_discord_application_id: boolean;
  /** Use the selected Discord Web account/tab as activity context; publishing still uses Discord Desktop RPC and requires the same account. */
  browser_mode_enabled: boolean;
  /** Whether the user has acknowledged the Browser Mode experimental warning. */
  browser_mode_warning_acknowledged: boolean;
  global_enabled: boolean;
  /** Whether the first-run guide has been completed or skipped. */
  onboarding_completed: boolean;
  idle_enabled: boolean;
  idle_threshold_minutes: number;
  idle_message: string;
  autostart_enabled: boolean;
  debounce_seconds: number;
  settle_delay_seconds: number;
  /** When true, the backend scans all running processes and shows the highest-priority one */
  priority_mode_enabled: boolean;
  /** When true, an active Claude Code session takes priority over window detection */
  claude_code_enabled: boolean;
  /** Localhost port for the Claude Code HTTP hook receiver */
  claude_code_port: number;
  /** Minutes of inactivity before a waiting Claude Code session auto-expires */
  claude_code_timeout_minutes: number;
  /** Whether to include the active chat title in Discord's state line */
  claude_code_show_chat_title: boolean;
  /** Whether new versions are looked up automatically */
  update_check_enabled: boolean;
  /** Number of separate sessions that successfully connected to Discord. */
  support_successful_sessions: number;
  /** Unix timestamp in milliseconds until the support reminder stays hidden. */
  support_prompt_snoozed_until: number;
  /** Whether the user permanently dismissed the support reminder. */
  support_prompt_dismissed: boolean;
}

export type UpdatePhase =
  | "idle"
  | "checking"
  | "up_to_date"
  | "available"
  | "downloading"
  | "installing"
  | "check_failed"
  | "install_failed";

/** Payload of `get_update_status` and the `update-status-changed` event */
export interface UpdateStatus {
  phase: UpdatePhase;
  current_version: string;
  /** Newer version on offer; kept while it is installed and after a failure */
  available_version: string | null;
  /** Download progress, when the package size is known */
  progress_percent: number | null;
  /** The user chose "Later" for `available_version` */
  dismissed: boolean;
  error: string | null;
}

export type ClaudeHookInstallState = "not_installed" | "installed" | "outdated";

export interface ClaudeSessionSummary {
  session_id: string;
  project_name: string | null;
  chat_title: string | null;
  activity: string;
  is_waiting: boolean;
  model: string | null;
  git_branch: string | null;
  started_at: number;
  last_event_at: number;
}

export interface ClaudeCodeStatus {
  install_state: ClaudeHookInstallState;
  settings_path: string;
  endpoint_url: string;
  server_listening: boolean;
  server_error: string | null;
  active_sessions: number;
  active_project: string | null;
  active_activity: string | null;
  sessions: ClaudeSessionSummary[];
  selected_session_id: string | null;
  pinned_session_id: string | null;
}

export interface DiscordProfile {
  displayName: string;
  username: string;
  avatarUrl: string;
  customStatus: string;
  status: "online" | "idle" | "dnd" | "offline";
  themePrimary: string;
  themeSecondary: string;
  isGradient: boolean;
}

/** Emitted by the backend when priority mode overrides the foreground window */
export interface PriorityInfo {
  active: boolean;
  prioritized_app: string;
  foreground_app: string;
}

/** Returned by the `get_platform_status` command */
export interface PlatformStatus {
  /** "windows", "linux", … */
  os: string;
  /** Linux only: "wayland" or "x11" */
  session_type: string | null;
  /** Linux only: XDG_CURRENT_DESKTOP, e.g. "ubuntu:GNOME" */
  desktop: string | null;
  /** e.g. "win32", "gnome-window-calls", "x11", or "process-scan" */
  window_backend: string | null;
  /** e.g. "win32", "gnome-mutter", "xprintidle"; null when idle detection is unavailable */
  idle_backend: string | null;
  /** Setup hint when detection is degraded */
  hint: string | null;
}

export interface DiscordUser {
  id: string;
  username: string;
  avatar_url: string;
}

export interface BrowserBridgeStatus {
  enabled: boolean;
  connected_browsers: string[];
  active_browser: string | null;
  target_tab_id: number | null;
  account_name: string | null;
  account_username: string | null;
  account_avatar_url: string | null;
  account_matches_desktop: boolean | null;
  tab_title: string | null;
  tab_visible: boolean | null;
  tab_focused: boolean | null;
  selected_at: number | null;
  last_error: string | null;
  activity_published: boolean;
  publish_error: string | null;
  protocol_version: number;
  installed_browsers: string[];
}

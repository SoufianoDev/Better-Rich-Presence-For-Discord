//! # Linux Activity Detection
//!
//! Detects the focused window, running rule apps and idle time on Linux,
//! across X11 and Wayland desktops.
//!
//! Layers:
//! - [`parsers`]: pure parsers for tool output (unit-tested with captured samples).
//! - [`backends`]: adapters that run desktop tools (`busctl`, `xprop`, `hyprctl`, …).
//! - [`process`]: `/proc` process identity and the rule-driven process scan.
//! - [`LinuxDetector`]: picks backends for the session, falls back to the
//!   process scan, and publishes the detection status.

pub mod backends;
pub mod parsers;
pub mod process;

use crate::models::types::AppRule;
use crate::services::detection_status::{self, DetectionStatus};
use crate::services::engine::normalize_process_name;
use backends::{BackendUnavailable, IdleBackend, WindowBackend};
use log::info;
use parsers::WindowInfo;
use process::ProcessScanner;
use std::process::Child;

/// Official GNOME Extensions UUID for the focused-window D-Bus provider.
const FOCUSED_WINDOW_EXTENSION_UUID: &str = "focused-window-dbus@flexagoon.com";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ExtensionInstallState {
    #[default]
    NotRequested,
    AwaitingConfirmation,
    Installed,
    AlreadyInstalled,
    Declined,
    Failed,
}

impl ExtensionInstallState {
    fn hint(self) -> &'static str {
        match self {
            Self::NotRequested => "Better Rich Presence will request GNOME focused-window integration automatically.",
            Self::AwaitingConfirmation => "GNOME is asking permission to install focused-window detection. Confirm the GNOME dialog to enable automatic window detection.",
            Self::Installed => "GNOME accepted the focused-window component installation. Waiting for its D-Bus service to become available.",
            Self::AlreadyInstalled => "The focused-window component is installed, but GNOME could not enable it or its D-Bus service is not responding.",
            Self::Declined => "GNOME installation was declined. Only recognized applications from your Apps rules can be detected until installation is approved.",
            Self::Failed => "Better Rich Presence could not request GNOME focused-window integration. Check that GNOME Shell and the user D-Bus session are available.",
        }
    }
}

/// Re-detect backends every 30 ticks (60 s at the 2 s watcher interval)
/// while detection is degraded.
const REDETECT_EVERY_TICKS: u32 = 30;
/// Re-detect after this many consecutive "unavailable" answers.
const MAX_UNAVAILABLE_STREAK: u32 = 3;
/// Window backend label used when only the process scan is available.
pub const PROCESS_SCAN_LABEL: &str = "process-scan";

/// Desktop session facts that decide which backends to try.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionEnv {
    pub wayland: bool,
    pub x11: bool,
    pub gnome: bool,
    pub hyprland: bool,
    pub sway: bool,
}

impl SessionEnv {
    /// Builds the session facts from an environment lookup (testable).
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Self {
        let var = |key: &str| get(key).filter(|v| !v.trim().is_empty());
        let session_type = var("XDG_SESSION_TYPE").unwrap_or_default().to_lowercase();
        let wayland = session_type == "wayland"
            || (session_type != "x11" && var("WAYLAND_DISPLAY").is_some());
        let x11 = !wayland && (session_type == "x11" || var("DISPLAY").is_some());
        let desktop = var("XDG_CURRENT_DESKTOP")
            .unwrap_or_default()
            .to_lowercase();
        Self {
            wayland,
            x11,
            gnome: desktop.contains("gnome"),
            hyprland: var("HYPRLAND_INSTANCE_SIGNATURE").is_some(),
            sway: var("SWAYSOCK").is_some(),
        }
    }

    /// Reads the session facts from the process environment.
    pub fn from_env() -> Self {
        Self::from_lookup(|key| std::env::var(key).ok())
    }
}

/// Focused-window backends to try, in order. X11 hints are never used on
/// Wayland: they only describe XWayland windows and go stale.
pub fn window_candidates(env: &SessionEnv) -> Vec<WindowBackend> {
    let mut candidates = Vec::new();
    if env.hyprland {
        candidates.push(WindowBackend::Hyprland);
    }
    if env.sway {
        candidates.push(WindowBackend::Sway);
    }
    if env.wayland && env.gnome {
        // Focused Window D-Bus answers in one call; current Window Calls
        // versions need `List` plus one `Details` call per window.
        candidates.push(WindowBackend::GnomeFocusedWindow);
        candidates.push(WindowBackend::GnomeWindowCalls);
    }
    if env.x11 {
        candidates.push(WindowBackend::X11);
    }
    candidates
}

/// Idle backends to try, in order.
pub fn idle_candidates(env: &SessionEnv) -> Vec<IdleBackend> {
    let mut candidates = Vec::new();
    if env.gnome {
        candidates.push(IdleBackend::GnomeMutter);
    }
    if env.x11 {
        candidates.push(IdleBackend::XPrintIdle);
    }
    candidates
}

/// User-facing hint for degraded detection, `None` when detection is complete.
pub fn detection_hint(
    env: &SessionEnv,
    window: Option<WindowBackend>,
    idle: Option<IdleBackend>,
    tool_available: impl Fn(&str) -> bool,
) -> Option<String> {
    detection_hint_with_install(
        env,
        window,
        idle,
        ExtensionInstallState::NotRequested,
        tool_available,
    )
}

fn detection_hint_with_install(
    env: &SessionEnv,
    window: Option<WindowBackend>,
    idle: Option<IdleBackend>,
    extension_install: ExtensionInstallState,
    tool_available: impl Fn(&str) -> bool,
) -> Option<String> {
    const RULES_ONLY: &str =
        "Until then, only apps from your rules are detected while they are running.";
    let mut parts: Vec<String> = Vec::new();

    if window.is_none() {
        if env.wayland && env.gnome && !tool_available("dbus") {
            parts.push(format!(
                "GNOME focused-window detection needs a D-Bus command-line client (busctl or gdbus). {}",
                RULES_ONLY
            ));
        } else if env.wayland && env.gnome {
            parts.push(format!("{} {}", extension_install.hint(), RULES_ONLY));
        } else if env.x11 && !tool_available("xprop") {
            parts.push(format!(
                "Install xprop (package x11-utils) to detect the focused window. {}",
                RULES_ONLY
            ));
        } else {
            parts.push(
                "Focused-window detection is not supported on this desktop yet. \
                 Only apps from your rules are detected while they are running."
                    .to_string(),
            );
        }
    }

    if idle.is_none() {
        if env.x11 {
            parts.push("Install xprintidle to enable idle detection.".to_string());
        } else {
            parts.push("Idle detection is not available on this desktop.".to_string());
        }
    }

    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" "))
    }
}

/// Whether two process names refer to the same app (`.exe`-insensitive,
/// ignoring a `.bin` wrapper suffix on either side).
fn same_app_name(a: &str, b: &str) -> bool {
    process::rule_targets(a, b) || process::rule_targets(b, a)
}

fn is_self_name(name: &str) -> bool {
    matches!(
        normalize_process_name(name).as_str(),
        "better-rich-presence" | "better_rich_presence"
    )
}

/// What a backend window turned out to be.
#[derive(Debug, Clone, PartialEq, Eq)]
enum WindowIdentity {
    /// Another application's window.
    App(DetectedWindow),
    /// One of this app's own windows, which is never reported.
    Own,
    /// Neither a process nor a window class to name it by.
    Unknown,
}

/// Resolves a backend window to an app identity.
fn identify_window(window: WindowInfo, self_pid: u32) -> WindowIdentity {
    if window.pid == Some(self_pid) {
        return WindowIdentity::Own;
    }
    let Some(primary) = window
        .pid
        .and_then(process::process_name)
        .or_else(|| (!window.class.is_empty()).then(|| window.class.clone()))
    else {
        return WindowIdentity::Unknown;
    };
    if is_self_name(&primary) {
        return WindowIdentity::Own;
    }
    let comm = window.pid.and_then(process::comm_name);
    let exe_path = window.pid.and_then(process::exe_path);
    let aliases = process::build_aliases(&primary, &window.class, comm.as_deref());
    WindowIdentity::App(DetectedWindow {
        process_name: primary,
        exe_path,
        aliases,
        title: window.title,
        pid: window.pid,
    })
}

/// A window resolved to an app identity, ready for the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedWindow {
    pub process_name: String,
    pub exe_path: Option<String>,
    pub aliases: Vec<String>,
    pub title: String,
    pub pid: Option<u32>,
}

/// Stateful Linux detector owned by the watcher task.
pub struct LinuxDetector {
    env: SessionEnv,
    window_backend: Option<WindowBackend>,
    idle_backend: Option<IdleBackend>,
    unavailable_streak: u32,
    ticks_since_detect: u32,
    detected_once: bool,
    scanner: ProcessScanner,
    self_pid: u32,
    /// Whether this tick's focused window was one of our own.
    own_window_focused: bool,
    /// One consent-based GNOME extension installation request per app run.
    extension_install_state: ExtensionInstallState,
    extension_install_child: Option<Child>,
}

impl LinuxDetector {
    /// Creates the detector and runs the first backend detection.
    pub fn new() -> Self {
        let mut detector = Self {
            env: SessionEnv::from_env(),
            window_backend: None,
            idle_backend: None,
            unavailable_streak: 0,
            ticks_since_detect: 0,
            detected_once: false,
            scanner: ProcessScanner::default(),
            self_pid: std::process::id(),
            own_window_focused: false,
            extension_install_state: ExtensionInstallState::NotRequested,
            extension_install_child: None,
        };
        detector.detect();
        detector
    }

    /// Probes the candidate backends and publishes the detection status.
    fn detect(&mut self) {
        let previous = (self.window_backend, self.idle_backend);
        self.window_backend = window_candidates(&self.env)
            .into_iter()
            .find(|backend| backend.focused().is_ok());

        if self.window_backend.is_none()
            && self.env.wayland
            && self.env.gnome
            && self.extension_install_state == ExtensionInstallState::NotRequested
        {
            self.request_focused_window_extension();
        }

        self.idle_backend = idle_candidates(&self.env)
            .into_iter()
            .find(|backend| backend.idle_ms().is_ok());
        self.unavailable_streak = 0;
        self.ticks_since_detect = 0;

        let window_label = self
            .window_backend
            .map(WindowBackend::label)
            .unwrap_or(PROCESS_SCAN_LABEL);
        let idle_label = self.idle_backend.map(IdleBackend::label);

        if !self.detected_once || previous != (self.window_backend, self.idle_backend) {
            info!(
                "Detection backends: window={}, idle={} ({:?})",
                window_label,
                idle_label.unwrap_or("none"),
                self.env
            );
            self.detected_once = true;
        }

        detection_status::set(DetectionStatus {
            window_backend: Some(window_label.to_string()),
            idle_backend: idle_label.map(str::to_string),
            hint: detection_hint_with_install(
                &self.env,
                self.window_backend,
                self.idle_backend,
                self.extension_install_state,
                |_| backends::dbus_tool_available(),
            ),
        });
    }

    /// Call once per watcher tick; re-detects backends when needed.
    pub fn tick(&mut self) {
        self.own_window_focused = false;
        if self.poll_extension_install() {
            self.ticks_since_detect = REDETECT_EVERY_TICKS;
        }
        self.ticks_since_detect = self.ticks_since_detect.saturating_add(1);
        let degraded = self.window_backend.is_none() || self.idle_backend.is_none();
        if self.unavailable_streak >= MAX_UNAVAILABLE_STREAK
            || (degraded && self.ticks_since_detect >= REDETECT_EVERY_TICKS)
        {
            self.detect();
        }
    }

    /// Requests the official GNOME Extensions installation flow. GNOME displays
    /// its own consent dialog; the app never sideloads or silently enables Shell code.
    fn request_focused_window_extension(&mut self) {
        match backends::request_extension_install(FOCUSED_WINDOW_EXTENSION_UUID) {
            Ok(child) => {
                self.extension_install_child = Some(child);
                self.extension_install_state = ExtensionInstallState::AwaitingConfirmation;
                info!("Requested GNOME consent to install focused-window detection");
            }
            Err(_) => {
                log::warn!("Could not request GNOME focused-window integration");
                self.extension_install_state = ExtensionInstallState::Failed;
            }
        }
    }

    /// Reaps the D-Bus request after the user accepts or declines GNOME's dialog.
    /// Returns true when detection should be retried.
    fn poll_extension_install(&mut self) -> bool {
        let Some(child) = self.extension_install_child.as_mut() else {
            return false;
        };

        let finished = match child.try_wait() {
            Ok(Some(_)) => true,
            Ok(None) => false,
            Err(error) => {
                log::warn!("GNOME extension installation request failed: {error}");
                self.extension_install_state = ExtensionInstallState::Failed;
                self.extension_install_child = None;
                return true;
            }
        };
        if !finished {
            return false;
        }

        let Some(child) = self.extension_install_child.take() else {
            return false;
        };
        let output = match child.wait_with_output() {
            Ok(output) => output,
            Err(error) => {
                log::warn!("Could not read GNOME extension installation result: {error}");
                self.extension_install_state = ExtensionInstallState::Failed;
                return true;
            }
        };

        let reply = String::from_utf8_lossy(&output.stdout).to_ascii_lowercase();
        let error = String::from_utf8_lossy(&output.stderr).to_ascii_lowercase();
        self.extension_install_state = if output.status.success() && reply.contains("successful") {
            ExtensionInstallState::Installed
        } else if reply.contains("already-installed") {
            match backends::enable_extension(FOCUSED_WINDOW_EXTENSION_UUID) {
                Ok(()) => ExtensionInstallState::Installed,
                Err(_) => ExtensionInstallState::AlreadyInstalled,
            }
        } else if reply.contains("cancelled") || error.contains("cancelled") {
            ExtensionInstallState::Declined
        } else {
            log::warn!("GNOME declined or failed the focused-window extension request");
            ExtensionInstallState::Failed
        };
        true
    }

    /// Milliseconds since the last user input (0 when unknown).
    pub fn idle_ms(&self) -> u64 {
        self.idle_backend
            .and_then(|backend| backend.idle_ms().ok())
            .unwrap_or(0)
    }

    /// Whether the window focused on this tick belongs to this app. The watcher
    /// uses it to tell "our own window" apart from "nothing focused".
    pub fn own_window_focused(&self) -> bool {
        self.own_window_focused
    }

    /// Focused window from the active backend (no fallback).
    fn backend_foreground(&mut self, rules: &[AppRule]) -> Option<DetectedWindow> {
        self.own_window_focused = false;
        let backend = self.window_backend?;
        match backend.focused() {
            Ok(window) => {
                self.unavailable_streak = 0;
                match window.map(|w| identify_window(w, self.self_pid)) {
                    Some(WindowIdentity::App(mut detected)) => {
                        if let Some(window_pid) = detected.pid {
                            if let Some((editor_pid, editor_name)) =
                                process::foreground_cli_editor_descendant(
                                    window_pid,
                                    rules,
                                    self.self_pid,
                                )
                            {
                                detected.process_name = editor_name;
                                detected.exe_path = process::exe_path(editor_pid);
                            }
                        }
                        Some(detected)
                    }
                    Some(WindowIdentity::Own) => {
                        self.own_window_focused = true;
                        None
                    }
                    Some(WindowIdentity::Unknown) | None => None,
                }
            }
            Err(BackendUnavailable) => {
                self.unavailable_streak += 1;
                None
            }
        }
    }

    /// Highest-priority running rule app as `(pid, process name)`.
    fn scan_rule_app(&mut self, rules: &[AppRule]) -> Option<(u32, String)> {
        if !rules.iter().any(|r| r.enabled) {
            return None;
        }
        let processes = self.scanner.scan();
        process::pick_priority_rule(&processes, rules, self.self_pid)
    }

    /// Title of a window that belongs to the given app, if the backend can list windows.
    fn title_for_app(&self, backend: WindowBackend, pid: u32, name: &str) -> Option<String> {
        let mut windows = backend.windows();
        let index = windows
            .iter()
            .position(|w| w.pid == Some(pid))
            .or_else(|| {
                windows.iter().position(|w| {
                    w.pid
                        .and_then(process::process_name)
                        .map_or(false, |n| same_app_name(&n, name))
                        || same_app_name(&w.class, name)
                })
            })?;
        let mut window = windows.swap_remove(index);
        backend.complete_title(&mut window);
        (!window.title.is_empty()).then_some(window.title)
    }

    /// Normal mode: the focused window, or the process-scan fallback when no
    /// focused-window backend is available.
    pub fn foreground_window(&mut self, rules: &[AppRule]) -> Option<DetectedWindow> {
        if self.window_backend.is_some() {
            return self.backend_foreground(rules);
        }
        self.scan_rule_app(rules).map(|(pid, name)| DetectedWindow {
            title: name.clone(),
            exe_path: process::exe_path(pid),
            process_name: name,
            aliases: Vec::new(),
            pid: Some(pid),
        })
    }

    /// Max Priority Mode: the highest-priority running rule app, flagged as
    /// prioritized (with the foreground app) when another app has focus.
    pub fn priority_window(
        &mut self,
        rules: &[AppRule],
    ) -> Option<(DetectedWindow, bool, Option<String>)> {
        let foreground = self.backend_foreground(rules);
        let Some((pid, name)) = self.scan_rule_app(rules) else {
            return foreground.map(|f| (f, false, None));
        };

        if let Some(fg) = &foreground {
            let same_app = fg.pid == Some(pid)
                || same_app_name(&fg.process_name, &name)
                || fg.aliases.iter().any(|alias| same_app_name(alias, &name));
            if same_app {
                return foreground.map(|f| (f, false, None));
            }
        }

        let title = self
            .window_backend
            .and_then(|backend| self.title_for_app(backend, pid, &name))
            .unwrap_or_else(|| name.clone());
        let foreground_app = foreground.map(|f| f.process_name);
        let is_prioritized = foreground_app.is_some();

        Some((
            DetectedWindow {
                process_name: name,
                exe_path: process::exe_path(pid),
                aliases: Vec::new(),
                title,
                pid: Some(pid),
            },
            is_prioritized,
            foreground_app,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env_from(vars: &[(&str, &str)]) -> SessionEnv {
        let map: HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        SessionEnv::from_lookup(|key| map.get(key).cloned())
    }

    fn gnome_wayland() -> SessionEnv {
        env_from(&[
            ("XDG_SESSION_TYPE", "wayland"),
            ("XDG_CURRENT_DESKTOP", "ubuntu:GNOME"),
            ("WAYLAND_DISPLAY", "wayland-0"),
            ("DISPLAY", ":0"),
        ])
    }

    #[test]
    fn gnome_wayland_uses_extensions_and_never_x11() {
        let env = gnome_wayland();
        assert!(env.wayland && env.gnome && !env.x11);
        assert_eq!(
            window_candidates(&env),
            vec![
                WindowBackend::GnomeFocusedWindow,
                WindowBackend::GnomeWindowCalls
            ]
        );
        assert_eq!(idle_candidates(&env), vec![IdleBackend::GnomeMutter]);
    }

    #[test]
    fn x11_session_uses_xprop() {
        let env = env_from(&[
            ("XDG_SESSION_TYPE", "x11"),
            ("XDG_CURRENT_DESKTOP", "XFCE"),
            ("DISPLAY", ":0"),
        ]);
        assert_eq!(window_candidates(&env), vec![WindowBackend::X11]);
        assert_eq!(idle_candidates(&env), vec![IdleBackend::XPrintIdle]);

        let gnome_x11 = env_from(&[
            ("XDG_SESSION_TYPE", "x11"),
            ("XDG_CURRENT_DESKTOP", "GNOME"),
            ("DISPLAY", ":0"),
        ]);
        assert_eq!(window_candidates(&gnome_x11), vec![WindowBackend::X11]);
        assert_eq!(
            idle_candidates(&gnome_x11),
            vec![IdleBackend::GnomeMutter, IdleBackend::XPrintIdle]
        );
    }

    #[test]
    fn display_without_session_type_counts_as_x11() {
        let env = env_from(&[("DISPLAY", ":0")]);
        assert!(env.x11 && !env.wayland);
    }

    #[test]
    fn wlroots_compositors() {
        let hyprland = env_from(&[
            ("XDG_SESSION_TYPE", "wayland"),
            ("WAYLAND_DISPLAY", "wayland-1"),
            ("DISPLAY", ":1"),
            ("HYPRLAND_INSTANCE_SIGNATURE", "abc"),
        ]);
        assert_eq!(window_candidates(&hyprland), vec![WindowBackend::Hyprland]);
        assert!(idle_candidates(&hyprland).is_empty());

        let sway = env_from(&[
            ("WAYLAND_DISPLAY", "wayland-1"),
            ("SWAYSOCK", "/run/user/1000/sway.sock"),
        ]);
        assert_eq!(window_candidates(&sway), vec![WindowBackend::Sway]);
    }

    #[test]
    fn kde_wayland_has_no_window_backend() {
        let env = env_from(&[
            ("XDG_SESSION_TYPE", "wayland"),
            ("XDG_CURRENT_DESKTOP", "KDE"),
            ("WAYLAND_DISPLAY", "wayland-0"),
        ]);
        assert!(window_candidates(&env).is_empty());
    }

    #[test]
    fn hint_for_gnome_wayland_without_extension() {
        let hint = detection_hint(
            &gnome_wayland(),
            None,
            Some(IdleBackend::GnomeMutter),
            |_| true,
        )
        .unwrap();
        assert!(hint.contains("request GNOME"));
        assert!(hint.contains("only apps from your rules"));
    }

    #[test]
    fn hint_explains_gnome_confirmation_while_install_is_pending() {
        let hint = detection_hint_with_install(
            &gnome_wayland(),
            None,
            Some(IdleBackend::GnomeMutter),
            ExtensionInstallState::AwaitingConfirmation,
            |_| true,
        )
        .unwrap();
        assert!(hint.contains("Confirm the GNOME dialog"));
        assert!(hint.contains("only apps from your rules"));
    }

    #[test]
    fn hint_explains_when_gnome_install_was_declined() {
        let hint = detection_hint_with_install(
            &gnome_wayland(),
            None,
            Some(IdleBackend::GnomeMutter),
            ExtensionInstallState::Declined,
            |_| true,
        )
        .unwrap();
        assert!(hint.contains("installation was declined"));
        assert!(hint.contains("Apps rules"));
    }

    #[test]
    fn hint_explains_when_busctl_is_missing() {
        let hint = detection_hint_with_install(
            &gnome_wayland(),
            None,
            Some(IdleBackend::GnomeMutter),
            ExtensionInstallState::Failed,
            |tool| tool != "dbus",
        )
        .unwrap();
        assert!(hint.contains("busctl"));
    }

    #[test]
    fn no_hint_when_detection_is_complete() {
        assert_eq!(
            detection_hint(
                &gnome_wayland(),
                Some(WindowBackend::GnomeFocusedWindow),
                Some(IdleBackend::GnomeMutter),
                |_| true
            ),
            None
        );
    }

    #[test]
    fn hint_for_unsupported_wayland_desktop() {
        let env = env_from(&[
            ("XDG_SESSION_TYPE", "wayland"),
            ("XDG_CURRENT_DESKTOP", "KDE"),
        ]);
        let hint = detection_hint(&env, None, None, |_| true).unwrap();
        assert!(hint.contains("not supported on this desktop"));
        assert!(hint.contains("Idle detection is not available"));
    }

    #[test]
    fn hint_for_x11_missing_tools() {
        let env = env_from(&[("XDG_SESSION_TYPE", "x11"), ("DISPLAY", ":0")]);
        let hint = detection_hint(&env, None, None, |tool| tool != "xprop").unwrap();
        assert!(hint.contains("x11-utils"));
        assert!(hint.contains("xprintidle"));
    }

    #[test]
    fn same_app_name_is_symmetric() {
        assert!(same_app_name("code.exe", "code"));
        assert!(same_app_name(
            "rocketchat-desktop",
            "rocketchat-desktop.bin"
        ));
        assert!(same_app_name(
            "rocketchat-desktop.bin",
            "rocketchat-desktop"
        ));
        assert!(!same_app_name("code", "cursor"));
    }

    #[test]
    fn identify_window_own_pid_is_own() {
        let window = WindowInfo {
            pid: Some(4242),
            title: "Better Rich Presence".to_string(),
            ..Default::default()
        };
        assert_eq!(identify_window(window, 4242), WindowIdentity::Own);
    }

    #[test]
    fn identify_window_own_name_without_pid_is_own() {
        let window = WindowInfo {
            class: "better-rich-presence".to_string(),
            ..Default::default()
        };
        assert_eq!(identify_window(window, 4242), WindowIdentity::Own);
    }

    #[test]
    fn identify_window_without_pid_or_class_is_unknown() {
        let window = WindowInfo {
            title: "Untitled".to_string(),
            ..Default::default()
        };
        assert_eq!(identify_window(window, 4242), WindowIdentity::Unknown);
    }

    #[test]
    fn identify_window_names_other_apps_by_class() {
        let window = WindowInfo {
            class: "code".to_string(),
            title: "main.rs - project - Visual Studio Code".to_string(),
            ..Default::default()
        };
        match identify_window(window, 4242) {
            WindowIdentity::App(detected) => {
                assert_eq!(detected.process_name, "code");
                assert_eq!(detected.title, "main.rs - project - Visual Studio Code");
                assert_eq!(detected.pid, None);
            }
            other => panic!("expected an app window, got {other:?}"),
        }
    }

    #[test]
    fn self_names_are_recognized() {
        assert!(is_self_name("better-rich-presence"));
        assert!(is_self_name("Better_Rich_Presence.exe"));
        assert!(!is_self_name("code"));
    }
}

//! # Watcher Module
//!
//! Watches for active window changes and idle state using OS-specific APIs.
//! Windows uses Win32 calls (below); Linux delegates to
//! [`crate::services::linux::LinuxDetector`].

use crate::models::types::{AppState, EngineEvent};
#[cfg(not(target_os = "linux"))]
use crate::services::detection_status::{self, DetectionStatus};
use log::debug;
use tokio::sync::mpsc::Sender;
use tokio::time::{interval, Duration, Instant};

/// A detected window: `(process_name, exe_path, aliases, window_title, is_prioritized, foreground_app)`.
type WindowSnapshot = (
    String,
    Option<String>,
    Vec<String>,
    String,
    bool,
    Option<String>,
);

const WINDOW_LOSS_GRACE: Duration = Duration::from_secs(3);

fn window_loss_expired(since: &mut Option<Instant>, now: Instant) -> bool {
    let started = *since.get_or_insert(now);
    now.duration_since(started) >= WINDOW_LOSS_GRACE
}

/// Spawns a tokio task that polls for window and idle changes.
pub fn start_window_watcher(tx: Sender<EngineEvent>, app_state: AppState) {
    tauri::async_runtime::spawn(async move {
        #[cfg(target_os = "windows")]
        let mut sys = sysinfo::System::new_all(); // Need all for full process list
        #[cfg(target_os = "windows")]
        detection_status::set(DetectionStatus {
            window_backend: Some("win32".to_string()),
            idle_backend: Some("win32".to_string()),
            hint: None,
        });

        #[cfg(target_os = "linux")]
        let mut linux = crate::services::linux::LinuxDetector::new();

        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        detection_status::set(DetectionStatus {
            window_backend: None,
            idle_backend: None,
            hint: Some(
                "Activity detection is not supported on this operating system yet.".to_string(),
            ),
        });

        let mut last_process_name = String::new();
        let mut last_exe_path: Option<String> = None;
        let mut last_window_title = String::new();
        // `Some(minutes)` while idle, so every new idle minute is reported.
        let mut last_idle_minutes: Option<u32> = None;
        let mut keeping_last_window = false;
        let mut missing_window_since = None;

        let mut ticker = interval(Duration::from_secs(2));

        loop {
            ticker.tick().await;

            #[cfg(target_os = "linux")]
            linux.tick();

            // 1. Check Idle Status
            #[cfg(target_os = "windows")]
            let idle_ms = u64::from(win32::get_idle_time_ms());
            #[cfg(target_os = "linux")]
            let idle_ms = linux.idle_ms();
            #[cfg(not(any(target_os = "windows", target_os = "linux")))]
            let idle_ms: u64 = 0;

            let idle_minutes = u32::try_from(idle_ms / 60_000).unwrap_or(u32::MAX);
            let idle_state = (idle_minutes > 0).then_some(idle_minutes);
            if idle_state != last_idle_minutes {
                let _ = tx
                    .send(EngineEvent::IdleChanged {
                        idle: idle_state.is_some(),
                        idle_minutes,
                    })
                    .await;
                last_idle_minutes = idle_state;
            }

            // 2. Check Active Window or Priority App
            let settings = app_state.get_settings().await;
            let rules = app_state.get_app_rules().await;
            let priority_mode = settings.priority_mode_enabled;

            #[cfg(target_os = "windows")]
            let window_info: Option<WindowSnapshot> = if priority_mode {
                win32::get_priority_window_info(&mut sys, &rules)
                    .map(|(p, exe, t, prioritized, fg)| (p, exe, Vec::new(), t, prioritized, fg))
            } else {
                win32::get_foreground_window_info(&mut sys)
                    .map(|(p, exe, t)| (p, exe, Vec::new(), t, false, None))
            };

            #[cfg(target_os = "linux")]
            let window_info: Option<WindowSnapshot> = if priority_mode {
                linux.priority_window(&rules)
            } else {
                linux.foreground_window(&rules).map(|w| (w, false, None))
            }
            .map(|(w, prioritized, fg)| {
                (
                    w.process_name,
                    w.exe_path,
                    w.aliases,
                    w.title,
                    prioritized,
                    fg,
                )
            });

            #[cfg(not(any(target_os = "windows", target_os = "linux")))]
            let window_info: Option<WindowSnapshot> = {
                let _ = (priority_mode, &rules);
                None
            };

            // Our own window is hidden from detection. While it has focus the last
            // reported app is kept, so opening this app does not clear the presence.
            #[cfg(target_os = "windows")]
            let own_window_focused = win32::own_window_focused();
            #[cfg(target_os = "linux")]
            let own_window_focused = linux.own_window_focused();
            #[cfg(not(any(target_os = "windows", target_os = "linux")))]
            let own_window_focused = false;

            let keep_last_window = crate::domain::window_focus::keeps_last_window(
                own_window_focused,
                &last_process_name,
                window_info.as_ref().map(|window| window.0.as_str()),
            );
            if keep_last_window != keeping_last_window {
                if keep_last_window {
                    debug!("Own window focused — keeping {}", last_process_name);
                }
                keeping_last_window = keep_last_window;
            }

            if keep_last_window {
                missing_window_since = None;
            } else if let Some((
                process_name,
                exe_path,
                aliases,
                window_title,
                is_prioritized,
                foreground_app,
            )) = window_info
            {
                if process_name != last_process_name
                    || exe_path != last_exe_path
                    || window_title != last_window_title
                {
                    let truncated_title =
                        if crate::domain::browser::is_browser_process(&process_name) {
                            "[browser tab title redacted]".to_string()
                        } else {
                            crate::services::logger::truncate_for_log(&window_title, 80)
                        };
                    if is_prioritized {
                        if let Some(ref fg) = foreground_app {
                            debug!(
                                "Window changed: {} (priority over {}) — \"{}\"",
                                process_name, fg, truncated_title
                            );
                        } else {
                            debug!(
                                "Window changed: {} (prioritized) — \"{}\"",
                                process_name, truncated_title
                            );
                        }
                    } else {
                        debug!("Window changed: {} — \"{}\"", process_name, truncated_title);
                    }
                    let _ = tx
                        .send(EngineEvent::WindowChanged {
                            process_name: process_name.clone(),
                            exe_path: exe_path.clone(),
                            aliases,
                            window_title: window_title.clone(),
                            is_prioritized,
                            foreground_app,
                        })
                        .await;

                    last_process_name = process_name;
                    last_exe_path = exe_path;
                    last_window_title = window_title;
                }
            } else if !last_process_name.is_empty()
                && window_loss_expired(&mut missing_window_since, Instant::now())
            {
                debug!("No active window detected after grace period");
                let _ = tx
                    .send(EngineEvent::WindowChanged {
                        process_name: String::new(),
                        exe_path: None,
                        aliases: Vec::new(),
                        window_title: String::new(),
                        is_prioritized: false,
                        foreground_app: None,
                    })
                    .await;
                last_process_name.clear();
                last_exe_path = None;
                last_window_title.clear();
                missing_window_since = None;
            }
        }
    });
}

#[cfg(target_os = "windows")]
mod win32 {
    use crate::models::types::AppRule;
    use sysinfo::System;
    use windows::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible,
    };

    pub fn get_idle_time_ms() -> u32 {
        let mut last_input = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };

        unsafe {
            if GetLastInputInfo(&mut last_input).as_bool() {
                let tick_count = windows::Win32::System::SystemInformation::GetTickCount();
                return tick_count.saturating_sub(last_input.dwTime);
            }
        }
        0
    }

    /// Whether the foreground window belongs to this process.
    pub fn own_window_focused() -> bool {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.0.is_null() {
                return false;
            }

            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            pid != 0 && pid == std::process::id()
        }
    }

    pub fn get_foreground_window_info(
        sys: &mut System,
    ) -> Option<(String, Option<String>, String)> {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.0.is_null() {
                return None;
            }

            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));

            if pid == 0 || pid == std::process::id() {
                return None;
            }

            let mut title_buf = [0u16; 512];
            let len = GetWindowTextW(hwnd, &mut title_buf);
            let window_title = String::from_utf16_lossy(&title_buf[..len as usize]);

            // Refresh only the specific process to save CPU
            let pid_val = sysinfo::Pid::from_u32(pid);
            sys.refresh_processes_specifics(
                sysinfo::ProcessesToUpdate::Some(&[pid_val]),
                true,
                sysinfo::ProcessRefreshKind::everything()
                    .without_cpu()
                    .without_memory()
                    .without_disk_usage(),
            );

            let proc_ref = sys.process(sysinfo::Pid::from_u32(pid));
            let exe_path = proc_ref
                .and_then(|p| p.exe())
                .map(|path| path.to_string_lossy().into_owned());
            let process_name = proc_ref
                .map(|p| p.name().to_string_lossy().into_owned())
                .unwrap_or_else(|| format!("unknown_{}.exe", pid));

            // sysinfo often returns uppercase for some process names, standardize it to lowercase for matching
            let process_name = process_name.to_lowercase();

            if process_name == "better-rich-presence.exe"
                || process_name == "better_rich_presence.exe"
                || process_name == "better rich presence.exe"
            {
                return None;
            }

            Some((process_name, exe_path, window_title))
        }
    }

    struct EnumData<'a> {
        target_pids: &'a [u32],
        found_title: Option<String>,
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let data = &mut *(lparam.0 as *mut EnumData<'_>);

        if IsWindowVisible(hwnd).as_bool() {
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));

            if data.target_pids.contains(&pid) {
                let mut title_buf = [0u16; 512];
                let len = GetWindowTextW(hwnd, &mut title_buf);
                if len > 0 {
                    let title = String::from_utf16_lossy(&title_buf[..len as usize]);
                    if !title.is_empty() {
                        data.found_title = Some(title);
                        return BOOL(0); // Stop enumerating
                    }
                }
            }
        }
        BOOL(1) // Continue
    }

    pub fn get_priority_window_info(
        sys: &mut System,
        rules: &[AppRule],
    ) -> Option<(String, Option<String>, String, bool, Option<String>)> {
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

        let mut highest_priority_idx = usize::MAX;
        let mut selected_pids: Vec<u32> = Vec::new();
        let mut selected_process_name = String::new();
        let mut selected_effective_name = String::new();
        let mut selected_exe_path: Option<String> = None;

        for (pid, process) in sys.processes() {
            let p_name = process.name().to_string_lossy().to_lowercase();
            if p_name == "better-rich-presence.exe"
                || p_name == "better_rich_presence.exe"
                || p_name == "better rich presence.exe"
            {
                continue;
            }

            let exe_path = process
                .exe()
                .map(|path| path.to_string_lossy().into_owned());
            let effective_name =
                crate::domain::browser::disambiguate_browser(&p_name, exe_path.as_deref(), "")
                    .unwrap_or(&p_name);

            if let Some(idx) = rules.iter().position(|r| {
                r.enabled
                    && r.process_name.to_lowercase().trim_end_matches(".exe")
                        == effective_name.trim_end_matches(".exe")
            }) {
                if idx < highest_priority_idx {
                    highest_priority_idx = idx;
                    selected_pids.clear();
                    selected_pids.push(pid.as_u32());
                    selected_process_name = p_name.clone();
                    selected_effective_name = effective_name.to_string();
                    selected_exe_path = exe_path;
                } else if idx == highest_priority_idx
                    && effective_name.trim_end_matches(".exe")
                        == selected_effective_name.trim_end_matches(".exe")
                {
                    selected_pids.push(pid.as_u32());
                }
            }
        }

        let foreground = get_foreground_window_info(sys);

        if !selected_pids.is_empty() {
            let mut fg_app = None;
            let mut is_prioritized = false;
            let mut foreground_title: Option<String> = None;

            if let Some((fg_name, fg_exe, fg_title)) = &foreground {
                let fg_effective = crate::domain::browser::disambiguate_browser(
                    fg_name,
                    fg_exe.as_deref(),
                    fg_title,
                )
                .unwrap_or(fg_name.as_str());

                if fg_effective.to_lowercase().trim_end_matches(".exe")
                    == selected_effective_name.trim_end_matches(".exe")
                {
                    if !fg_title.is_empty() {
                        foreground_title = Some(fg_title.clone());
                    }
                } else {
                    is_prioritized = true;
                    fg_app = Some(fg_name.clone());
                }
            }

            let final_title = match foreground_title {
                Some(title) => title,
                None => {
                    let mut data = EnumData {
                        target_pids: &selected_pids,
                        found_title: None,
                    };

                    unsafe {
                        let _ = EnumWindows(
                            Some(enum_proc),
                            LPARAM(&mut data as *mut EnumData<'_> as isize),
                        );
                    }

                    data.found_title
                        .unwrap_or_else(|| selected_process_name.clone())
                }
            };

            return Some((
                selected_process_name,
                selected_exe_path,
                final_title,
                is_prioritized,
                fg_app,
            ));
        }

        // Fallback to foreground if no matching priority app
        foreground.map(|(p, exe, t)| (p, exe, t, false, None))
    }
}

#[cfg(test)]
mod window_loss_tests {
    use super::*;

    #[test]
    fn transient_window_gaps_do_not_clear_presence() {
        let start = Instant::now();
        let mut missing = None;
        assert!(!window_loss_expired(&mut missing, start));
        assert!(!window_loss_expired(
            &mut missing,
            start + Duration::from_secs(2)
        ));
        assert!(window_loss_expired(&mut missing, start + WINDOW_LOSS_GRACE));
    }
}

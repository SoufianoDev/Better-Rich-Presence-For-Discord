//! Linux process identity (`/proc`) and the rule-driven process scan used by
//! the process-scan fallback and Max Priority Mode.

use crate::models::types::AppRule;
use crate::services::engine::normalize_process_name;
use std::collections::{HashMap, HashSet, VecDeque};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// Lowercase file name of an executable path, without the ` (deleted)` suffix
/// the kernel appends when the binary was replaced on disk (e.g. after an update).
pub fn exe_file_name(path: &str) -> Option<String> {
    let path = path.trim().trim_end_matches(" (deleted)");
    let name = Path::new(path)
        .file_name()?
        .to_string_lossy()
        .to_lowercase();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// Full path of `/proc/<pid>/exe`, without a trailing ` (deleted)` suffix.
pub fn exe_path(pid: u32) -> Option<String> {
    let target = std::fs::read_link(format!("/proc/{}/exe", pid)).ok()?;
    let path = target
        .to_string_lossy()
        .trim()
        .trim_end_matches(" (deleted)")
        .to_string();
    if path.is_empty() {
        None
    } else {
        Some(path)
    }
}

/// File name of `/proc/<pid>/exe`. `None` for kernel threads and for
/// processes of other users.
pub fn exe_name(pid: u32) -> Option<String> {
    let target = std::fs::read_link(format!("/proc/{}/exe", pid)).ok()?;
    exe_file_name(&target.to_string_lossy())
}

/// Kernel process name (`/proc/<pid>/comm`, truncated to 15 bytes by the kernel).
pub fn comm_name(pid: u32) -> Option<String> {
    let comm = std::fs::read_to_string(format!("/proc/{}/comm", pid)).ok()?;
    let comm = comm.trim().to_lowercase();
    if comm.is_empty() {
        None
    } else {
        Some(comm)
    }
}

/// The name used to identify a process: executable file name, else `comm`.
pub fn process_name(pid: u32) -> Option<String> {
    exe_name(pid).or_else(|| comm_name(pid))
}

/// Linux process metadata needed to identify the foreground command running
/// inside a focused terminal window.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ProcessInfo {
    pid: u32,
    parent_pid: u32,
    process_group: i32,
    tty_nr: i64,
    foreground_process_group: i32,
    name: String,
}

/// Parses the parent/process-group/TTY fields from `/proc/<pid>/stat`.
/// The command name is enclosed in parentheses and may itself contain spaces
/// or parentheses, so parse only after the final closing parenthesis.
fn parse_proc_stat(stat: &str) -> Option<(u32, i32, i64, i32)> {
    let close = stat.rfind(')')?;
    let fields: Vec<&str> = stat.get(close + 1..)?.split_whitespace().collect();
    Some((
        fields.get(1)?.parse().ok()?,
        fields.get(2)?.parse().ok()?,
        fields.get(4)?.parse().ok()?,
        fields.get(5)?.parse().ok()?,
    ))
}

fn is_cli_editor(name: &str) -> bool {
    matches!(
        name,
        "vim" | "gvim" | "vim.basic" | "vim.tiny" | "vim.nox" | "vim.gtk3" | "nvim"
    )
}

/// Picks an enabled Vim/Neovim rule running in the foreground process group
/// below the currently focused window's PID.
fn pick_foreground_cli_editor(
    processes: &[ProcessInfo],
    root_pid: u32,
    rules: &[AppRule],
) -> Option<(u32, String)> {
    let mut children: HashMap<u32, Vec<&ProcessInfo>> = HashMap::new();
    for process in processes {
        children
            .entry(process.parent_pid)
            .or_default()
            .push(process);
    }

    let mut queue = VecDeque::from([(root_pid, 0usize)]);
    let mut visited = HashSet::from([root_pid]);
    let mut observed_ttys = HashSet::new();
    let mut best: Option<(usize, usize, u32, String)> = None;

    while let Some((parent_pid, depth)) = queue.pop_front() {
        let Some(descendants) = children.get(&parent_pid) else {
            continue;
        };

        for process in descendants {
            if !visited.insert(process.pid) {
                continue;
            }
            let child_depth = depth + 1;
            queue.push_back((process.pid, child_depth));

            if process.tty_nr != 0 {
                observed_ttys.insert(process.tty_nr);
            }
            if process.tty_nr == 0
                || process.process_group != process.foreground_process_group
                || !is_cli_editor(&process.name)
            {
                continue;
            }

            let Some(rule_index) = rules
                .iter()
                .position(|rule| rule.enabled && rule_targets(&rule.process_name, &process.name))
            else {
                continue;
            };

            let replace_best = best.as_ref().is_none_or(|(best_rule, best_depth, _, _)| {
                rule_index < *best_rule || (rule_index == *best_rule && child_depth > *best_depth)
            });
            if replace_best {
                best = Some((rule_index, child_depth, process.pid, process.name.clone()));
            }
        }
    }

    // A shared terminal server may own several windows/tabs. Without a
    // reliable link from the focused window to one PTY, fail closed instead
    // of attributing an editor from an inactive terminal tab.
    if observed_ttys.len() != 1 {
        return None;
    }

    best.map(|(_, _, pid, name)| (pid, name))
}

/// Returns the foreground Vim/Neovim command running below a focused window.
/// This lets terminal editors behave like ordinary catalog editors on Wayland,
/// where the window system reports the terminal emulator's PID, not Vim's PID.
pub fn foreground_cli_editor_descendant(
    root_pid: u32,
    rules: &[AppRule],
    self_pid: u32,
) -> Option<(u32, String)> {
    if !rules
        .iter()
        .any(|rule| rule.enabled && is_cli_editor(&normalize_process_name(&rule.process_name)))
    {
        return None;
    }

    let my_uid = std::fs::metadata("/proc/self").ok()?.uid();
    let entries = std::fs::read_dir("/proc").ok()?;
    let mut processes = Vec::new();

    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|name| name.parse::<u32>().ok())
        else {
            continue;
        };
        if pid == self_pid || entry.metadata().map(|metadata| metadata.uid()).ok() != Some(my_uid) {
            continue;
        }

        let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
            continue;
        };
        let Some((parent_pid, process_group, tty_nr, foreground_process_group)) =
            parse_proc_stat(&stat)
        else {
            continue;
        };
        let Some(name) = process_name(pid) else {
            continue;
        };

        processes.push(ProcessInfo {
            pid,
            parent_pid,
            process_group,
            tty_nr,
            foreground_process_group,
            name,
        });
    }

    pick_foreground_cli_editor(&processes, root_pid, rules)
}

/// Alternative names for an app, in matching order, excluding `primary`
/// and duplicates: `primary` without a `.bin` wrapper suffix, the window
/// class, the last segment of a reverse-DNS class (`com.discordapp.Discord`
/// → `discord`), and the kernel `comm` name.
pub fn build_aliases(primary: &str, class: &str, comm: Option<&str>) -> Vec<String> {
    let mut candidates: Vec<String> = Vec::new();
    if let Some(stripped) = primary.strip_suffix(".bin") {
        candidates.push(stripped.to_string());
    }
    candidates.push(class.to_string());
    if class.matches('.').count() >= 2 {
        if let Some(last) = class.rsplit('.').next() {
            candidates.push(last.to_string());
        }
    }
    if let Some(comm) = comm {
        candidates.push(comm.to_string());
    }

    let primary = primary.trim().to_lowercase();
    let mut aliases: Vec<String> = Vec::new();
    for candidate in candidates {
        let candidate = candidate.trim().to_lowercase();
        if candidate.is_empty() || candidate == primary || aliases.contains(&candidate) {
            continue;
        }
        aliases.push(candidate);
    }
    aliases
}

/// Whether a rule's process name targets a scanned process name
/// (`.exe`-insensitive; a `.bin` wrapper suffix on the process is ignored).
pub fn rule_targets(rule_name: &str, process_name: &str) -> bool {
    let rule = normalize_process_name(rule_name);
    let process = normalize_process_name(process_name);
    rule == process || process.strip_suffix(".bin") == Some(rule.as_str())
}

/// Picks the running process that matches the enabled rule with the lowest
/// index (highest priority), ignoring `self_pid`.
pub fn pick_priority_rule(
    processes: &[(u32, String)],
    rules: &[AppRule],
    self_pid: u32,
) -> Option<(u32, String)> {
    let mut best: Option<(usize, u32, &str)> = None;
    for (pid, name) in processes {
        if *pid == self_pid {
            continue;
        }
        let Some(idx) = rules
            .iter()
            .position(|r| r.enabled && rule_targets(&r.process_name, name))
        else {
            continue;
        };
        if best.map_or(true, |(best_idx, _, _)| idx < best_idx) {
            best = Some((idx, *pid, name.as_str()));
        }
    }
    best.map(|(_, pid, name)| (pid, name.to_string()))
}

/// Lists running processes from `/proc`, caching each PID's name.
pub fn parse_proc_stat_starttime(stat: &str) -> Option<u64> {
    stat.rsplit_once(')')?
        .1
        .split_whitespace()
        .nth(19)?
        .parse()
        .ok()
}

fn proc_starttime(pid: u32) -> Option<u64> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    parse_proc_stat_starttime(&stat)
}

#[derive(Default)]
pub struct ProcessScanner {
    names: HashMap<u32, (u64, String)>,
}

impl ProcessScanner {
    pub fn scan(&mut self) -> Vec<(u32, String)> {
        let Ok(uid) = std::fs::metadata("/proc/self").map(|metadata| metadata.uid()) else {
            return Vec::new();
        };
        let Ok(entries) = std::fs::read_dir("/proc") else {
            return Vec::new();
        };

        let mut current = HashMap::with_capacity(self.names.len());
        for entry in entries.flatten() {
            let Some(pid) = entry
                .file_name()
                .to_str()
                .and_then(|name| name.parse::<u32>().ok())
            else {
                continue;
            };
            if entry.metadata().map(|metadata| metadata.uid()).ok() != Some(uid) {
                continue;
            }

            let starttime = proc_starttime(pid).unwrap_or(0);
            let name = match self.names.remove(&pid) {
                Some((cached_start, name)) if starttime != 0 && cached_start == starttime => name,
                _ => match process_name(pid) {
                    Some(name) => name,
                    None => continue,
                },
            };
            current.insert(pid, (starttime, name));
        }
        self.names = current;
        self.names
            .iter()
            .map(|(pid, (_, name))| (*pid, name.clone()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(process_name: &str, enabled: bool) -> AppRule {
        let mut r = AppRule::new(process_name, process_name, "", "", "auto");
        r.enabled = enabled;
        r
    }

    #[test]
    fn exe_file_name_handles_paths_and_deleted_suffix() {
        assert_eq!(
            exe_file_name("/usr/share/code/code").as_deref(),
            Some("code")
        );
        assert_eq!(
            exe_file_name("/usr/share/code/code (deleted)").as_deref(),
            Some("code")
        );
        assert_eq!(
            exe_file_name("/snap/notion-desktop/3/notion-desktop").as_deref(),
            Some("notion-desktop")
        );
        assert_eq!(
            exe_file_name("/app/discord/Discord").as_deref(),
            Some("discord")
        );
        assert_eq!(exe_file_name("/"), None);
    }

    #[test]
    fn aliases_are_deduplicated_and_exclude_primary() {
        assert_eq!(
            build_aliases("code", "Code", Some("code")),
            Vec::<String>::new()
        );
        assert_eq!(
            build_aliases("electron", "code", Some("electron")),
            vec!["code".to_string()]
        );
        assert_eq!(
            build_aliases(
                "rocketchat-desktop.bin",
                "rocket.chat",
                Some("rocketchat-desk")
            ),
            vec![
                "rocketchat-desktop".to_string(),
                "rocket.chat".to_string(),
                "rocketchat-desk".to_string()
            ]
        );
        assert_eq!(
            build_aliases("discord", "com.discordapp.Discord", None),
            vec!["com.discordapp.discord".to_string()]
        );
        assert_eq!(
            build_aliases("bwrap", "org.mozilla.firefox", None),
            vec!["org.mozilla.firefox".to_string(), "firefox".to_string()]
        );
        assert_eq!(build_aliases("code", "", None), Vec::<String>::new());
    }

    fn process_info(
        pid: u32,
        parent_pid: u32,
        process_group: i32,
        tty_nr: i64,
        foreground_process_group: i32,
        name: &str,
    ) -> ProcessInfo {
        ProcessInfo {
            pid,
            parent_pid,
            process_group,
            tty_nr,
            foreground_process_group,
            name: name.to_string(),
        }
    }

    #[test]
    fn parses_proc_stat_after_a_command_name_with_spaces_and_parentheses() {
        let stat = "123 (vim worker (one)) R 42 123 42 34816 123 0";
        assert_eq!(parse_proc_stat(stat), Some((42, 123, 34816, 123)));
    }

    #[test]
    fn focused_terminal_selects_only_its_foreground_vim_child() {
        let processes = vec![
            process_info(110, 100, 110, 34816, 120, "bash"),
            process_info(120, 110, 120, 34816, 120, "vim.basic"),
            process_info(130, 110, 130, 34816, 120, "nvim"),
            process_info(200, 1, 200, 34816, 200, "vim"),
        ];
        let rules = vec![rule("vim.basic", true), rule("nvim", true)];

        assert_eq!(
            pick_foreground_cli_editor(&processes, 100, &rules),
            Some((120, "vim.basic".to_string()))
        );
    }

    #[test]
    fn shared_terminal_server_with_multiple_ttys_does_not_guess_the_active_tab() {
        let processes = vec![
            process_info(110, 100, 110, 34816, 120, "bash"),
            process_info(120, 110, 120, 34816, 120, "vim.basic"),
            process_info(210, 100, 210, 34817, 210, "bash"),
        ];
        assert_eq!(
            pick_foreground_cli_editor(&processes, 100, &[rule("vim", true)]),
            None
        );
    }

    #[test]
    fn focused_terminal_does_not_select_disabled_or_background_vim() {
        let processes = vec![
            process_info(110, 100, 110, 34816, 130, "bash"),
            process_info(120, 110, 120, 34816, 130, "vim"),
        ];
        assert_eq!(
            pick_foreground_cli_editor(&processes, 100, &[rule("vim", false)]),
            None
        );
        assert_eq!(
            pick_foreground_cli_editor(&processes, 100, &[rule("vim", true)]),
            None
        );
    }

    #[test]
    fn priority_pick_prefers_lowest_rule_index() {
        let processes = vec![
            (10, "firefox".to_string()),
            (20, "code".to_string()),
            (30, "spotify".to_string()),
        ];
        let rules = vec![rule("code.exe", true), rule("firefox", true)];
        assert_eq!(
            pick_priority_rule(&processes, &rules, 1),
            Some((20, "code".to_string()))
        );
    }

    #[test]
    fn priority_pick_skips_disabled_rules_and_self() {
        let processes = vec![(10, "firefox".to_string()), (20, "code".to_string())];
        let rules = vec![rule("code", false), rule("firefox", true)];
        assert_eq!(
            pick_priority_rule(&processes, &rules, 1),
            Some((10, "firefox".to_string()))
        );
        assert_eq!(pick_priority_rule(&processes, &rules, 10), None);
        assert_eq!(pick_priority_rule(&processes, &[], 1), None);
    }

    #[test]
    fn priority_pick_ignores_bin_wrapper_suffix() {
        let processes = vec![(10, "rocketchat-desktop.bin".to_string())];
        let rules = vec![rule("rocketchat-desktop", true)];
        assert_eq!(
            pick_priority_rule(&processes, &rules, 1),
            Some((10, "rocketchat-desktop.bin".to_string()))
        );
    }

    #[test]
    fn scanner_sees_the_current_process() {
        let mut scanner = ProcessScanner::default();
        let me = std::process::id();
        let first = scanner.scan();
        assert!(first
            .iter()
            .any(|(pid, name)| *pid == me && !name.is_empty()));
        // Second scan reuses the cache and still lists the process.
        let second = scanner.scan();
        assert!(second.iter().any(|(pid, _)| *pid == me));
    }
}

#[cfg(test)]
mod proc_starttime_tests {
    use super::*;

    #[test]
    fn parses_starttime_after_a_process_name_with_spaces() {
        let fields = (0..18)
            .map(|i| format!("{}", i + 1))
            .collect::<Vec<_>>()
            .join(" ");
        let stat = format!("42 (process name) S {fields} 987654");
        assert_eq!(parse_proc_stat_starttime(&stat), Some(987654));
    }

    #[test]
    fn invalid_starttime_returns_none() {
        let fields = (0..18)
            .map(|i| format!("{}", i + 1))
            .collect::<Vec<_>>()
            .join(" ");
        let stat = format!("42 (process name) S {fields} invalid");
        assert_eq!(parse_proc_stat_starttime(&stat), None);
    }
}

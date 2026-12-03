//! # Presets Module
//!
//! Contains default app rules to seed the store on first run.

use crate::domain::claude_code::{CLAUDE_CODE_DISPLAY_NAME, CLAUDE_CODE_RULE_ID};
use crate::models::types::AppRule;
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Deserialize)]
struct CatalogApp {
    id: String,
    name: String,
    category: String,
    executables: Vec<String>,
    #[serde(default)]
    linux_executables: Vec<String>,
}

/// Returns the default list of AppRules.
///
/// Every editor in the shared app catalog is enabled by default, alongside
/// Claude Code. Windows executable aliases are kept on Windows and omitted on Linux.
pub fn default_app_rules() -> Vec<AppRule> {
    let mut rules = vec![claude_code_rule(true)];
    let catalog: Vec<CatalogApp> = serde_json::from_str(include_str!("../../../apps.json"))
        .expect("Failed to parse apps.json");
    let mut seen = HashSet::new();
    let windows_target = cfg!(windows);

    for app in catalog.into_iter().filter(|app| app.category == "editor") {
        let mut executables = app.executables;
        if cfg!(target_os = "linux") {
            executables.extend(app.linux_executables);
        }
        for executable in executables {
            let process_name = executable.trim();
            let normalized = process_name.trim_end_matches(".exe").to_ascii_lowercase();
            if process_name.is_empty()
                || (!windows_target && process_name.to_ascii_lowercase().ends_with(".exe"))
                || !seen.insert(normalized)
            {
                continue;
            }

            rules.push(AppRule::new(
                process_name,
                app.name.clone(),
                app.name.clone(),
                "",
                app.id.clone(),
            ));
        }
    }

    rules
}

fn claude_code_rule(enabled: bool) -> AppRule {
    let mut rule = AppRule::new(
        CLAUDE_CODE_RULE_ID,
        CLAUDE_CODE_DISPLAY_NAME,
        CLAUDE_CODE_DISPLAY_NAME,
        "",
        CLAUDE_CODE_RULE_ID,
    );
    rule.enabled = enabled;
    rule
}

/// Makes sure the list has the Claude Code entry. A CLI rule is replaced in
/// place, keeping its position and enabled state; otherwise the entry goes first.
pub fn ensure_claude_code_rule(rules: &mut Vec<AppRule>) -> bool {
    if rules.iter().any(|r| r.process_name == CLAUDE_CODE_RULE_ID) {
        return false;
    }
    let is_cli = |name: &str| {
        let name = name.trim().to_ascii_lowercase();
        matches!(name.trim_end_matches(".exe"), "claude" | "claude-code")
    };
    match rules.iter().position(|r| is_cli(&r.process_name)) {
        Some(idx) => rules[idx] = claude_code_rule(rules[idx].enabled),
        None => rules.insert(0, claude_code_rule(true)),
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(name: &str, enabled: bool) -> AppRule {
        let mut r = AppRule::new(name, name, "", "", "auto");
        r.enabled = enabled;
        r
    }

    #[test]
    fn inserts_the_entry_at_the_top() {
        let mut rules = vec![rule("code", true)];
        assert!(ensure_claude_code_rule(&mut rules));
        assert_eq!(rules[0].process_name, "claude_code");
        assert_eq!(rules[0].display_name, "Claude Code");
        assert!(rules[0].enabled);
        assert_eq!(rules[1].process_name, "code");
    }

    #[test]
    fn replaces_the_cli_rule_in_place() {
        let mut rules = vec![
            rule("antigravity", true),
            rule("claude", false),
            rule("code", true),
        ];
        assert!(ensure_claude_code_rule(&mut rules));
        let names: Vec<_> = rules.iter().map(|r| r.process_name.as_str()).collect();
        assert_eq!(names, ["antigravity", "claude_code", "code"]);
        assert!(!rules[1].enabled);
    }

    #[test]
    fn leaves_an_existing_entry_alone() {
        let mut rules = vec![
            rule("code", true),
            claude_code_rule(true),
            rule("claude", true),
        ];
        assert!(!ensure_claude_code_rule(&mut rules));
        assert_eq!(rules.len(), 3);
    }

    #[test]
    fn defaults_include_catalog_editors_after_claude_code() {
        let rules = default_app_rules();
        assert_eq!(rules[0].process_name, "claude_code");
        assert!(rules.iter().any(|r| r.process_name == "code"));
        assert!(rules.iter().any(|r| r.process_name == "cursor"));
        assert!(rules.iter().any(|r| r.process_name == "antigravity"));
        assert!(rules.iter().any(|r| r.process_name == "codium"));
        assert!(rules.iter().any(|r| r.process_name == "idea"));
        assert!(rules.iter().any(|r| r.process_name == "vim"));
        assert!(rules.iter().any(|r| r.process_name == "nvim"));
        if cfg!(target_os = "linux") {
            assert!(rules.iter().any(|r| r.process_name == "gvim"));
            assert!(rules.iter().any(|r| r.process_name == "vim.basic"));
            assert!(rules.iter().any(|r| r.process_name == "vim.tiny"));
        }
        if cfg!(windows) {
            assert!(rules.iter().any(|r| r.process_name.ends_with(".exe")));
        } else {
            assert!(rules.iter().all(|r| !r.process_name.ends_with(".exe")));
        }
        assert!(rules.len() > 20);
    }
}

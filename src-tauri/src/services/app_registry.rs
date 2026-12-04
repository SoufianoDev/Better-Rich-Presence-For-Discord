use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub executables: Vec<String>,
    #[serde(default)]
    pub linux_executables: Vec<String>,
    pub client_id: String,
    pub category: String,
    pub icon_url: Option<String>,
}

pub struct AppRegistry {
    apps: Vec<AppEntry>,
}

impl AppRegistry {
    pub fn new() -> Self {
        let json_data = include_str!("../../../apps.json");
        let apps: Vec<AppEntry> =
            serde_json::from_str(json_data).expect("Failed to parse apps.json");
        Self { apps }
    }

    pub fn find_app(&self, process_name: &str) -> Option<&AppEntry> {
        let proc = process_name
            .strip_suffix(".exe")
            .unwrap_or(process_name)
            .to_lowercase();

        self.apps.iter().find(|app| {
            let matches_executable = |executables: &[String]| {
                executables.iter().any(|exe| {
                    let e = exe.strip_suffix(".exe").unwrap_or(exe).to_lowercase();
                    e == proc
                })
            };
            matches_executable(&app.executables)
                || (cfg!(target_os = "linux") && matches_executable(&app.linux_executables))
        })
    }

    /// Finds an app by catalog id, else by executable. Mirrors the React
    /// `AppIcon` lookup so a rule image like `firefox` resolves the same way.
    pub fn find_by_id_or_executable(&self, key: &str) -> Option<&AppEntry> {
        let key = key.trim();
        self.apps
            .iter()
            .find(|app| app.id == key)
            .or_else(|| self.find_app(key))
    }
}

/// The text before the last ` - ` in a window title (apps usually append their
/// own name there), trimmed. The whole title when there is no separator.
fn title_subject(title: &str) -> &str {
    match title.rfind(" - ") {
        Some(idx) => title[..idx].trim(),
        None => title.trim(),
    }
}

/// Describes what the user is doing in an app, from its catalog category and
/// window title. This is the presence's `state` line; `details` is the app name.
pub fn format_app_presence(category: &str, app_name: &str, window_title: &str) -> String {
    let title = window_title.trim();
    let subject = title_subject(title);
    let has_subject = !subject.is_empty() && !subject.eq_ignore_ascii_case(app_name);

    match category {
        "security" | "database" | "generic" => "Active".to_string(),
        "data" => "Analyzing data".to_string(),
        "editor" => {
            let file_name = match title.split(" - ").next() {
                Some(first) if title.contains(" - ") => first
                    .trim()
                    .trim_start_matches('●')
                    .trim_start_matches('*')
                    .trim(),
                _ => title,
            };
            if file_name.is_empty() || file_name.eq_ignore_ascii_case(app_name) {
                "No file open".to_string()
            } else {
                format!("Editing {}", file_name)
            }
        }
        "browser" => {
            if crate::domain::browser::is_discord_web_title(app_name, title) {
                "Using Discord Web".to_string()
            } else {
                // Browser tab titles can contain private document, account, and
                // conversation names. Keep browser activity generic by default.
                "Browsing the web".to_string()
            }
        }
        "communication" => "Chatting / In a call".to_string(),
        "productivity" if has_subject => format!("Working on {}", subject),
        "productivity" => "Working".to_string(),
        "design" if has_subject => format!("Designing {}", subject),
        "design" => "Designing".to_string(),
        "developer" if has_subject => format!("Developing {}", subject),
        "developer" => "Developing".to_string(),
        "media" if has_subject => format!("Watching / Listening to {}", subject),
        "media" => "Playing media".to_string(),
        "gaming" => "Playing".to_string(),
        _ if title.is_empty() || title.eq_ignore_ascii_case(app_name) => "Active".to_string(),
        _ => title.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensitive_and_unlisted_categories_do_not_expose_window_titles() {
        for category in ["security", "database", "data", "generic"] {
            let presence = format_app_presence(category, "App", "Private document title");
            assert!(!presence.contains("Private document"));
        }
    }

    #[test]
    fn browser_titles_are_not_shared() {
        assert_eq!(
            format_app_presence("browser", "Firefox", "GitHub - Mozilla Firefox"),
            "Browsing the web"
        );
        assert_eq!(
            format_app_presence("browser", "Zen Browser", "Docs — Zen Browser"),
            "Browsing the web"
        );
        assert_eq!(
            format_app_presence("browser", "Helium Browser", "New Tab - Helium"),
            "Browsing the web"
        );
        assert_eq!(
            format_app_presence("browser", "Firefox", "Firefox"),
            "Browsing the web"
        );
        assert_eq!(
            format_app_presence("browser", "Firefox", ""),
            "Browsing the web"
        );
    }

    #[test]
    fn discord_web_has_a_generic_presence_label() {
        assert_eq!(
            format_app_presence(
                "browser",
                "Google Chrome",
                "general | Private Server | Discord - Google Chrome"
            ),
            "Using Discord Web"
        );
    }

    #[test]
    fn productivity_without_useful_title_is_generic() {
        assert_eq!(
            format_app_presence("productivity", "Notion", "Notion"),
            "Working"
        );
        assert_eq!(
            format_app_presence("productivity", "Notion", "Roadmap - Notion"),
            "Working on Roadmap"
        );
    }

    #[test]
    fn editor_names_the_file() {
        assert_eq!(
            format_app_presence("editor", "Zed", "● main.rs - project - Zed"),
            "Editing main.rs"
        );
        assert_eq!(
            format_app_presence("editor", "Zed", "notes.md"),
            "Editing notes.md"
        );
        assert_eq!(format_app_presence("editor", "Zed", "Zed"), "No file open");
        assert_eq!(format_app_presence("editor", "Zed", ""), "No file open");
    }

    #[test]
    fn media_names_the_track() {
        assert_eq!(
            format_app_presence("media", "VLC", "song.mp3 - VLC media player"),
            "Watching / Listening to song.mp3"
        );
        assert_eq!(format_app_presence("media", "VLC", "VLC"), "Playing media");
    }

    #[test]
    fn generic_and_database_categories_hide_window_titles() {
        assert_eq!(
            format_app_presence("generic", "my-tool", "Report Q3"),
            "Active"
        );
        assert_eq!(format_app_presence("generic", "my-tool", ""), "Active");
        assert_eq!(
            format_app_presence("database", "DBeaver", "Private database"),
            "Active"
        );
    }

    #[test]
    fn find_by_id_or_executable_matches_app_icon_lookup() {
        let registry = AppRegistry::new();
        assert_eq!(
            registry
                .find_by_id_or_executable("firefox")
                .map(|a| a.id.as_str()),
            Some("firefox")
        );
        assert_eq!(
            registry
                .find_by_id_or_executable("vscode")
                .map(|a| a.id.as_str()),
            Some("vscode")
        );
        assert_eq!(
            registry
                .find_by_id_or_executable("code.exe")
                .map(|a| a.id.as_str()),
            Some("vscode")
        );
        assert!(registry.find_by_id_or_executable("rust-logo").is_none());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn vim_catalog_matches_linux_package_executables() {
        let registry = AppRegistry::new();
        for executable in [
            "vim",
            "gvim",
            "vim.basic",
            "vim.tiny",
            "vim.nox",
            "vim.gtk3",
        ] {
            let app = registry.find_app(executable).unwrap();
            assert_eq!(app.id, "vim", "unexpected catalog entry for {executable}");
            assert_eq!(app.category, "editor");
        }
        assert_eq!(
            registry.find_app("nvim").map(|app| app.id.as_str()),
            Some("neovim")
        );
    }

    #[test]
    fn find_app_matches_expanded_browsers_and_filmora() {
        let registry = AppRegistry::new();
        for (exe, expected_id) in [
            ("helium.exe", "helium"),
            ("chromium", "chromium"),
            ("librewolf.exe", "librewolf"),
            ("operagx.exe", "operagx"),
            ("torbrowser.exe", "torbrowser"),
            ("safari", "safari"),
            ("zen-browser", "zen"),
            ("brave-browser", "brave"),
            ("wondershare filmora.exe", "wondersharefilmora"),
            ("filmora14.exe", "wondersharefilmora"),
        ] {
            let app = registry
                .find_app(exe)
                .unwrap_or_else(|| panic!("missing catalog entry for {exe}"));
            assert_eq!(app.id, expected_id, "unexpected id for {exe}");
            assert!(app.icon_url.is_some(), "missing icon_url for {expected_id}");
        }
    }
}

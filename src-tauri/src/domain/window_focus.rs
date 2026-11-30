//! Pure rule for what is reported while this app's own window has focus.

/// Whether the last reported window is kept for this tick.
///
/// Our own window is hidden from detection, so while it has focus the detector
/// reports nothing, or (Max Priority Mode) the running rule app with a title
/// taken from another of its windows. Either would replace the presence the
/// user opened the app to look at. A different app is still reported, so a
/// rule with higher priority can take over.
pub fn keeps_last_window(
    own_window_focused: bool,
    last_process: &str,
    observed_process: Option<&str>,
) -> bool {
    own_window_focused
        && !last_process.is_empty()
        && observed_process.map_or(true, |name| name == last_process)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_last_window_when_nothing_is_observed_behind_own_window() {
        assert!(keeps_last_window(true, "code", None));
    }

    #[test]
    fn keeps_last_window_when_the_same_app_is_observed_behind_own_window() {
        // Max Priority Mode reports the rule app with a placeholder title.
        assert!(keeps_last_window(true, "code", Some("code")));
    }

    #[test]
    fn reports_a_different_app_observed_behind_own_window() {
        assert!(!keeps_last_window(true, "code", Some("blender")));
    }

    #[test]
    fn reports_normally_when_own_window_is_not_focused() {
        assert!(!keeps_last_window(false, "code", None));
        assert!(!keeps_last_window(false, "code", Some("code")));
        assert!(!keeps_last_window(false, "code", Some("blender")));
    }

    #[test]
    fn has_nothing_to_keep_before_any_window_was_reported() {
        assert!(!keeps_last_window(true, "", None));
        assert!(!keeps_last_window(true, "", Some("code")));
    }
}

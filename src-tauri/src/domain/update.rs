//! Pure rules for announcing and installing application updates.

use serde::Serialize;
use std::time::Duration;

/// Wait before the first check, so it does not compete with startup.
pub const STARTUP_CHECK_DELAY: Duration = Duration::from_secs(15);

const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
const RETRY_INTERVAL: Duration = Duration::from_secs(60 * 60);

/// Result of one automatic check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckOutcome {
    /// The release was read, whether or not it is newer.
    Completed,
    /// The release could not be read.
    Failed,
    /// Automatic checks are off, or another operation was running.
    Skipped,
}

/// Wait before the next automatic check. A check that did not complete is
/// retried sooner: at login the network is often not up yet.
pub fn next_check_delay(outcome: CheckOutcome) -> Duration {
    match outcome {
        CheckOutcome::Completed => CHECK_INTERVAL,
        CheckOutcome::Failed | CheckOutcome::Skipped => RETRY_INTERVAL,
    }
}

/// A published version newer than the running one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvailableUpdate {
    pub version: String,
}

/// What the updater is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UpdatePhase {
    Idle,
    Checking,
    UpToDate,
    Available,
    Downloading,
    Installing,
    CheckFailed,
    InstallFailed,
}

/// Update state shown by the window and the tray.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UpdateStatus {
    pub phase: UpdatePhase,
    pub current_version: String,
    /// Newer version on offer. Kept while it is installed and after a failure.
    pub available_version: Option<String>,
    /// Download progress, when the package size is known.
    pub progress_percent: Option<u8>,
    /// The user chose "Later" for `available_version`.
    pub dismissed: bool,
    /// Why the last check or install failed.
    pub error: Option<String>,
}

impl UpdateStatus {
    pub fn new(current_version: impl Into<String>) -> Self {
        Self {
            phase: UpdatePhase::Idle,
            current_version: current_version.into(),
            available_version: None,
            progress_percent: None,
            dismissed: false,
            error: None,
        }
    }

    fn enter(&mut self, phase: UpdatePhase) {
        self.phase = phase;
        self.progress_percent = None;
        self.error = None;
    }

    pub fn checking(&mut self) {
        self.enter(UpdatePhase::Checking);
    }

    /// Records a completed check. `dismissed_version` is the last version the
    /// user chose "Later" for.
    pub fn checked(&mut self, update: Option<AvailableUpdate>, dismissed_version: Option<&str>) {
        self.available_version = update.map(|update| update.version);
        self.dismissed = self.available_version.is_some()
            && self.available_version.as_deref() == dismissed_version;
        self.enter(if self.available_version.is_some() {
            UpdatePhase::Available
        } else {
            UpdatePhase::UpToDate
        });
    }

    pub fn check_failed(&mut self, error: impl Into<String>) {
        self.enter(UpdatePhase::CheckFailed);
        self.error = Some(error.into());
    }

    pub fn downloading(&mut self, progress_percent: Option<u8>) {
        self.enter(UpdatePhase::Downloading);
        self.progress_percent = progress_percent;
        self.dismissed = false;
    }

    pub fn installing(&mut self) {
        self.enter(UpdatePhase::Installing);
    }

    pub fn install_failed(&mut self, error: impl Into<String>) {
        self.enter(UpdatePhase::InstallFailed);
        self.error = Some(error.into());
    }
}

/// Whole download percentage, or `None` when the total size is unknown.
pub fn download_percent(received: u64, total: Option<u64>) -> Option<u8> {
    let total = total.filter(|&total| total > 0)?;
    Some((u128::from(received.min(total)) * 100 / u128::from(total)) as u8)
}

/// Text of the tray menu item, or `None` when there is nothing to offer.
pub fn tray_update_label(status: &UpdateStatus) -> Option<String> {
    let version = status.available_version.as_deref()?;
    Some(format!("Update available: v{version}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn update(version: &str) -> Option<AvailableUpdate> {
        Some(AvailableUpdate {
            version: version.to_string(),
        })
    }

    #[test]
    fn unfinished_checks_are_retried_sooner() {
        assert_eq!(next_check_delay(CheckOutcome::Completed).as_secs(), 86_400);
        assert_eq!(next_check_delay(CheckOutcome::Failed).as_secs(), 3_600);
        assert_eq!(next_check_delay(CheckOutcome::Skipped).as_secs(), 3_600);
    }

    #[test]
    fn a_newer_version_is_offered_unless_dismissed() {
        let mut status = UpdateStatus::new("1.1.0");
        status.checked(update("1.2.0"), None);
        assert_eq!(status.phase, UpdatePhase::Available);
        assert!(!status.dismissed);

        status.checked(update("1.2.0"), Some("1.2.0"));
        assert!(status.dismissed);

        status.checked(update("1.3.0"), Some("1.2.0"));
        assert!(!status.dismissed);
        assert_eq!(status.available_version.as_deref(), Some("1.3.0"));
    }

    #[test]
    fn no_newer_version_is_up_to_date() {
        let mut status = UpdateStatus::new("1.1.0");
        status.checked(update("1.2.0"), Some("1.2.0"));
        status.checked(None, Some("1.2.0"));
        assert_eq!(status.phase, UpdatePhase::UpToDate);
        assert_eq!(status.available_version, None);
        assert!(!status.dismissed);
    }

    #[test]
    fn failures_keep_the_offered_version() {
        let mut status = UpdateStatus::new("1.1.0");
        status.checked(update("1.2.0"), None);
        status.downloading(Some(40));
        status.install_failed("bad signature");
        assert_eq!(status.phase, UpdatePhase::InstallFailed);
        assert_eq!(status.available_version.as_deref(), Some("1.2.0"));
        assert_eq!(status.progress_percent, None);
        assert_eq!(status.error.as_deref(), Some("bad signature"));

        status.checked(update("1.2.0"), None);
        assert_eq!(status.error, None);
    }

    #[test]
    fn download_percent_handles_unknown_and_odd_sizes() {
        assert_eq!(download_percent(10, None), None);
        assert_eq!(download_percent(10, Some(0)), None);
        assert_eq!(download_percent(0, Some(300)), Some(0));
        assert_eq!(download_percent(299, Some(300)), Some(99));
        assert_eq!(download_percent(301, Some(300)), Some(100));
        assert_eq!(download_percent(u64::MAX, Some(u64::MAX)), Some(100));
    }

    #[test]
    fn tray_label_names_the_version() {
        let mut status = UpdateStatus::new("1.1.0");
        assert_eq!(tray_update_label(&status), None);
        status.checked(update("1.2.0"), Some("1.2.0"));
        assert_eq!(
            tray_update_label(&status).as_deref(),
            Some("Update available: v1.2.0")
        );
    }
}

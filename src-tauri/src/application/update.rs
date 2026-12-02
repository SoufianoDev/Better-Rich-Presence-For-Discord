//! Use case: check for, announce, dismiss, and install application updates.

use crate::domain::update::{
    download_percent, AvailableUpdate, CheckOutcome, UpdatePhase, UpdateStatus,
};
use std::future::Future;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tokio::sync::Mutex as AsyncMutex;

/// Where new versions come from.
pub trait UpdateSource: Send + Sync {
    /// Returns the published version when it is newer than the running one.
    fn check(&self) -> impl Future<Output = Result<Option<AvailableUpdate>, String>> + Send;

    /// Downloads, verifies, and installs the version found by the last check.
    /// `on_progress` receives the bytes downloaded so far and the total size.
    fn install(
        &self,
        on_progress: impl FnMut(u64, Option<u64>) + Send,
        on_downloaded: impl FnOnce() + Send,
    ) -> impl Future<Output = Result<(), String>> + Send;
}

/// Told about every status change.
pub trait UpdateNotifier: Send + Sync {
    fn status_changed(&self, status: &UpdateStatus);
}

/// Remembers the version the user chose "Later" for.
pub trait DismissedVersionStore: Send + Sync {
    fn load(&self) -> Option<String>;
    fn save(&self, version: Option<&str>);
}

pub struct UpdateService<S, N, D> {
    source: S,
    notifier: N,
    dismissed: D,
    status: Mutex<UpdateStatus>,
    /// Held for the length of a check or install: only one runs at a time.
    operation: AsyncMutex<()>,
}

impl<S: UpdateSource, N: UpdateNotifier, D: DismissedVersionStore> UpdateService<S, N, D> {
    pub fn new(current_version: impl Into<String>, source: S, notifier: N, dismissed: D) -> Self {
        Self {
            source,
            notifier,
            dismissed,
            status: Mutex::new(UpdateStatus::new(current_version)),
            operation: AsyncMutex::new(()),
        }
    }

    pub fn status(&self) -> UpdateStatus {
        self.lock_status().clone()
    }

    /// Background check: leaves the status alone unless it completes.
    pub async fn check_automatically(&self) -> CheckOutcome {
        let Ok(_operation) = self.operation.try_lock() else {
            return CheckOutcome::Skipped;
        };
        match self.source.check().await {
            Ok(update) => {
                self.record_check(update);
                CheckOutcome::Completed
            }
            Err(_) => CheckOutcome::Failed,
        }
    }

    /// Check requested by the user: shows its progress and its failure.
    pub async fn check_now(&self) -> UpdateStatus {
        let Ok(_operation) = self.operation.try_lock() else {
            return self.status();
        };
        self.change(UpdateStatus::checking);
        match self.source.check().await {
            Ok(update) => self.record_check(update),
            Err(error) => {
                self.change(|status| status.check_failed(error));
            }
        }
        self.status()
    }

    /// Installs the available version. Returns `true` when the app has to be
    /// restarted to run it.
    pub async fn install(&self) -> bool {
        let Ok(_operation) = self.operation.try_lock() else {
            return false;
        };
        if self.status().available_version.is_none() {
            return false;
        }

        self.change(|status| status.downloading(None));
        let mut last_percent = None;
        let result = self
            .source
            .install(
                |received, total| {
                    let percent = download_percent(received, total);
                    if percent != last_percent {
                        last_percent = percent;
                        self.change(|status| status.downloading(percent));
                    }
                },
                || self.change(UpdateStatus::installing),
            )
            .await;

        match result {
            Ok(()) => true,
            Err(error) => {
                self.change(|status| status.install_failed(error));
                false
            }
        }
    }

    /// Hides the available version until a newer one is published.
    pub fn dismiss(&self) {
        let status = self.status();
        let can_dismiss = matches!(
            status.phase,
            UpdatePhase::Available | UpdatePhase::CheckFailed | UpdatePhase::InstallFailed
        );
        if can_dismiss && status.available_version.is_some() {
            self.dismissed.save(status.available_version.as_deref());
            self.change(|status| status.dismissed = true);
        }
    }

    /// Brings back a version hidden by [`Self::dismiss`].
    pub fn reveal(&self) {
        if self.status().dismissed {
            self.dismissed.save(None);
            self.change(|status| status.dismissed = false);
        }
    }

    fn record_check(&self, update: Option<AvailableUpdate>) {
        let dismissed = self.dismissed.load();
        self.change(|status| status.checked(update, dismissed.as_deref()));
    }

    fn change(&self, apply: impl FnOnce(&mut UpdateStatus)) {
        let snapshot = {
            let mut status = self.lock_status();
            apply(&mut status);
            status.clone()
        };
        self.notifier.status_changed(&snapshot);
    }

    fn lock_status(&self) -> MutexGuard<'_, UpdateStatus> {
        self.status.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use tokio::sync::Notify;

    #[derive(Default)]
    struct FakeSource {
        next_check: Mutex<Option<Result<Option<AvailableUpdate>, String>>>,
        install_error: Option<String>,
        /// When set, `check` waits for it.
        gate: Option<Arc<Notify>>,
    }

    impl UpdateSource for FakeSource {
        async fn check(&self) -> Result<Option<AvailableUpdate>, String> {
            if let Some(gate) = &self.gate {
                gate.notified().await;
            }
            self.next_check.lock().unwrap().take().unwrap_or(Ok(None))
        }

        async fn install(
            &self,
            mut on_progress: impl FnMut(u64, Option<u64>) + Send,
            on_downloaded: impl FnOnce() + Send,
        ) -> Result<(), String> {
            on_progress(1, Some(1000));
            on_progress(2, Some(1000));
            on_progress(1000, Some(1000));
            if let Some(error) = &self.install_error {
                return Err(error.clone());
            }
            on_downloaded();
            Ok(())
        }
    }

    #[derive(Clone, Default)]
    struct Recorder(Arc<Mutex<Vec<UpdateStatus>>>);

    impl Recorder {
        fn phases(&self) -> Vec<UpdatePhase> {
            self.0.lock().unwrap().iter().map(|s| s.phase).collect()
        }
    }

    impl UpdateNotifier for Recorder {
        fn status_changed(&self, status: &UpdateStatus) {
            self.0.lock().unwrap().push(status.clone());
        }
    }

    #[derive(Clone, Default)]
    struct MemoryStore(Arc<Mutex<Option<String>>>);

    impl DismissedVersionStore for MemoryStore {
        fn load(&self) -> Option<String> {
            self.0.lock().unwrap().clone()
        }
        fn save(&self, version: Option<&str>) {
            *self.0.lock().unwrap() = version.map(str::to_string);
        }
    }

    type TestService = UpdateService<FakeSource, Recorder, MemoryStore>;

    fn service(source: FakeSource) -> (TestService, Recorder, MemoryStore) {
        let (recorder, store) = (Recorder::default(), MemoryStore::default());
        let service = UpdateService::new("1.1.0", source, recorder.clone(), store.clone());
        (service, recorder, store)
    }

    fn found(version: &str) -> FakeSource {
        FakeSource {
            next_check: Mutex::new(Some(Ok(Some(AvailableUpdate {
                version: version.to_string(),
            })))),
            ..Default::default()
        }
    }

    fn failing() -> FakeSource {
        FakeSource {
            next_check: Mutex::new(Some(Err("offline".to_string()))),
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn automatic_check_announces_an_update() {
        let (service, recorder, _) = service(found("1.2.0"));
        assert_eq!(service.check_automatically().await, CheckOutcome::Completed);
        assert_eq!(recorder.phases(), [UpdatePhase::Available]);
    }

    #[tokio::test]
    async fn automatic_check_failure_is_silent() {
        let (service, recorder, _) = service(failing());
        assert_eq!(service.check_automatically().await, CheckOutcome::Failed);
        assert!(recorder.phases().is_empty());
        assert_eq!(service.status().phase, UpdatePhase::Idle);
    }

    #[tokio::test]
    async fn manual_check_failure_is_shown() {
        let (service, recorder, _) = service(failing());
        let status = service.check_now().await;
        assert_eq!(status.error.as_deref(), Some("offline"));
        assert_eq!(
            recorder.phases(),
            [UpdatePhase::Checking, UpdatePhase::CheckFailed]
        );
    }

    #[tokio::test]
    async fn install_reports_each_percentage_once_and_asks_for_a_restart() {
        let (service, recorder, _) = service(found("1.2.0"));
        service.check_automatically().await;
        assert!(service.install().await);
        assert_eq!(
            recorder.phases(),
            [
                UpdatePhase::Available,
                UpdatePhase::Downloading,
                UpdatePhase::Downloading,
                UpdatePhase::Downloading,
                UpdatePhase::Installing,
            ]
        );
    }

    #[tokio::test]
    async fn install_failure_can_be_retried() {
        let (service, _, _) = service(FakeSource {
            install_error: Some("bad signature".to_string()),
            ..found("1.2.0")
        });
        service.check_automatically().await;
        assert!(!service.install().await);
        let status = service.status();
        assert_eq!(status.phase, UpdatePhase::InstallFailed);
        assert_eq!(status.available_version.as_deref(), Some("1.2.0"));
    }

    #[tokio::test]
    async fn install_without_an_update_does_nothing() {
        let (service, recorder, _) = service(FakeSource::default());
        assert!(!service.install().await);
        assert!(recorder.phases().is_empty());
    }

    #[tokio::test]
    async fn only_one_operation_runs_at_a_time() {
        let gate = Arc::new(Notify::new());
        let (service, _, _) = service(FakeSource {
            gate: Some(gate.clone()),
            ..found("1.2.0")
        });
        let (status, _) = tokio::join!(service.check_now(), async {
            assert_eq!(service.check_automatically().await, CheckOutcome::Skipped);
            assert!(!service.install().await);
            gate.notify_one();
        });
        assert_eq!(status.phase, UpdatePhase::Available);
    }

    #[tokio::test]
    async fn dismissing_is_remembered_and_can_be_undone() {
        let (service, _, store) = service(found("1.2.0"));
        service.dismiss();
        assert_eq!(store.load(), None);

        service.check_automatically().await;
        service.dismiss();
        assert!(service.status().dismissed);
        assert_eq!(store.load().as_deref(), Some("1.2.0"));

        service.reveal();
        assert!(!service.status().dismissed);
        assert_eq!(store.load(), None);
    }
}

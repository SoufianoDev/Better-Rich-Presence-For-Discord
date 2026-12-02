//! Update adapters: `tauri-plugin-updater` and the dismissed-version store.

use crate::application::update::{DismissedVersionStore, UpdateSource};
use crate::domain::update::AvailableUpdate;
use std::time::Duration;
use tauri::AppHandle;
use tauri_plugin_store::StoreExt;
use tauri_plugin_updater::{Update, UpdaterExt};
use tokio::sync::Mutex;

const CHECK_TIMEOUT: Duration = Duration::from_secs(30);
const STORE_FILE: &str = "settings.json";
const DISMISSED_VERSION_KEY: &str = "dismissed_update_version";

/// Reads the signed release manifest configured in `tauri.conf.json`.
pub struct TauriUpdateSource {
    app: AppHandle,
    found: Mutex<Option<Update>>,
}

impl TauriUpdateSource {
    pub fn new(app: AppHandle) -> Self {
        Self {
            app,
            found: Mutex::new(None),
        }
    }

    async fn find(&self) -> tauri_plugin_updater::Result<Option<Update>> {
        // The timeout covers the check only; downloads take as long as they need.
        self.app
            .updater_builder()
            .timeout(CHECK_TIMEOUT)
            .build()?
            .check()
            .await
    }
}

impl UpdateSource for TauriUpdateSource {
    async fn check(&self) -> Result<Option<AvailableUpdate>, String> {
        let update = self.find().await.map_err(|error| {
            log::warn!("Update check failed: {error}");
            error.to_string()
        })?;
        let available = update.as_ref().map(|update| AvailableUpdate {
            version: update.version.clone(),
        });
        *self.found.lock().await = update;
        Ok(available)
    }

    async fn install(
        &self,
        mut on_progress: impl FnMut(u64, Option<u64>) + Send,
        on_downloaded: impl FnOnce() + Send,
    ) -> Result<(), String> {
        let update = self
            .found
            .lock()
            .await
            .clone()
            .ok_or("No update has been found")?;
        let mut received = 0;
        // On Windows a successful install ends this process.
        update
            .download_and_install(
                |chunk, total| {
                    received += chunk as u64;
                    on_progress(received, total);
                },
                on_downloaded,
            )
            .await
            .map_err(|error| {
                log::error!("Update installation failed: {error}");
                error.to_string()
            })
    }
}

/// Keeps the dismissed version next to, but not inside, the saved settings.
pub struct StoredDismissedVersion(pub AppHandle);

impl DismissedVersionStore for StoredDismissedVersion {
    fn load(&self) -> Option<String> {
        let store = self.0.store(STORE_FILE).ok()?;
        store
            .get(DISMISSED_VERSION_KEY)?
            .as_str()
            .map(str::to_string)
    }

    fn save(&self, version: Option<&str>) {
        let result = self.0.store(STORE_FILE).and_then(|store| {
            match version {
                Some(version) => store.set(DISMISSED_VERSION_KEY, version),
                None => {
                    store.delete(DISMISSED_VERSION_KEY);
                }
            }
            store.save()
        });
        if let Err(error) = result {
            log::warn!("Failed to store the dismissed update version: {error}");
        }
    }
}

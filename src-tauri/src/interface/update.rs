//! Update commands and events for the frontend, and the tray update item.

use super::tray::TrayController;
use crate::application::update::{UpdateNotifier, UpdateService};
use crate::domain::update::{tray_update_label, UpdateStatus};
use crate::infrastructure::updater::{StoredDismissedVersion, TauriUpdateSource};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State};

/// The update use case as wired in the composition root.
pub type AppUpdateService =
    Arc<UpdateService<TauriUpdateSource, TauriUpdateNotifier, StoredDismissedVersion>>;

/// Publishes update status to the window and the tray.
pub struct TauriUpdateNotifier(pub AppHandle);

impl UpdateNotifier for TauriUpdateNotifier {
    fn status_changed(&self, status: &UpdateStatus) {
        let _ = self.0.emit("update-status-changed", status);
        if let Some(tray) = self.0.try_state::<TrayController>() {
            tray.show_update(tray_update_label(status));
        }
    }
}

#[tauri::command]
pub fn get_update_status(updates: State<'_, AppUpdateService>) -> UpdateStatus {
    updates.status()
}

#[tauri::command]
pub async fn check_for_updates(
    updates: State<'_, AppUpdateService>,
) -> Result<UpdateStatus, String> {
    Ok(updates.check_now().await)
}

#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    updates: State<'_, AppUpdateService>,
) -> Result<(), String> {
    if updates.install().await {
        app.request_restart();
    }
    Ok(())
}

#[tauri::command]
pub fn dismiss_update(updates: State<'_, AppUpdateService>) {
    updates.dismiss();
}

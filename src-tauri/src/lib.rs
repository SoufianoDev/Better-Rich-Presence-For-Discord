pub mod application;
pub mod commands;
pub mod domain;
pub mod infrastructure;
pub mod interface;
pub mod models;
pub mod services;

use crate::application::update::UpdateService;
use crate::domain::update::{next_check_delay, CheckOutcome, STARTUP_CHECK_DELAY};
use crate::infrastructure::updater::{StoredDismissedVersion, TauriUpdateSource};
use crate::interface::update::{AppUpdateService, TauriUpdateNotifier};
use crate::models::types::{AppRule, AppState, EngineEvent, Settings};
use std::sync::Arc;
use tauri::Manager;
use tauri_plugin_store::StoreExt;
use tokio::sync::mpsc;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .setup(|app| {
            services::logger::init(app.handle().clone());

            // Disable native window decorations (removes window border/titlebar).
            // Window starts hidden in tauri.conf.json so `--minimized` launches never flash.
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_decorations(false);

                if !domain::startup::should_start_minimized(std::env::args()) {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }

            infrastructure::autostart::sync_autostart_entry();

            // 1. Load settings from store
            let settings_store = app
                .store("settings.json")
                .expect("Failed to create settings store");
            let settings = if let Some(config) = settings_store.get("config") {
                serde_json::from_value::<Settings>(config).unwrap_or_default()
            } else {
                Settings::default()
            };

            let hook_token = settings_store
                .get("claude_code_hook_token")
                .and_then(|value| value.as_str().map(str::to_string))
                .filter(|token| services::claude_code_config::is_valid_hook_token(token))
                .unwrap_or_else(|| {
                    let token = services::claude_code_config::generate_hook_token();
                    settings_store.set("claude_code_hook_token", serde_json::json!(token));
                    let _ = settings_store.save();
                    token
                });
            let claude_server = services::claude_code_server::ClaudeServerManager::new();

            // 2. Load app_rules from store
            let rules_store = app
                .store("rules.json")
                .expect("Failed to create rules store");
            let mut app_rules = if let Some(rules_val) = rules_store.get("app_rules") {
                serde_json::from_value::<Vec<AppRule>>(rules_val)
                    .unwrap_or_else(|_| models::presets::default_app_rules())
            } else {
                models::presets::default_app_rules()
            };

            // Claude Code ranks against other apps through its own list entry.
            let mut modified = models::presets::ensure_claude_code_rule(&mut app_rules);

            // Proactively merge any missing default rules into the user's rules
            for default_rule in models::presets::default_app_rules() {
                if !app_rules.iter().any(|r| {
                    r.process_name.to_lowercase() == default_rule.process_name.to_lowercase()
                }) {
                    app_rules.push(default_rule);
                    modified = true;
                }
            }

            if modified || rules_store.get("app_rules").is_none() {
                let _ = rules_store.set("app_rules", serde_json::to_value(&app_rules).unwrap());
                let _ = rules_store.save();
            }

            // 3. Set up tray
            interface::tray::setup_tray(app, settings.global_enabled)?;

            // 4. Create mpsc channel
            let (tx, rx) = mpsc::channel::<EngineEvent>(100);

            // 5. Use the fork's built-in ID unless the user selected their own ID.
            let discord_application_id = models::types::effective_discord_application_id(
                settings.use_custom_discord_application_id,
                &settings.discord_application_id,
            );
            let browser_config_dir = app
                .path()
                .app_config_dir()
                .map_err(|error| std::io::Error::other(error.to_string()))?;
            let browser_executable = std::env::var_os("APPIMAGE")
                .map(std::path::PathBuf::from)
                .or_else(|| std::env::current_exe().ok())
                .ok_or_else(|| {
                    std::io::Error::other("Could not resolve the application executable")
                })?;
            let browser_bridge = services::browser_bridge::start(
                browser_config_dir,
                browser_executable,
                app.handle().clone(),
                discord_application_id,
                settings.browser_mode_enabled,
            )
            .unwrap_or_else(|error| {
                log::error!("Could not initialize Browser Mode Native Messaging: {error}");
                services::browser_bridge::BrowserBridgeHandle::unavailable(
                    app.handle().clone(),
                    discord_application_id,
                    settings.browser_mode_enabled,
                )
            });
            let (_discord_manager, discord_handle) = services::discord::DiscordManager::new(
                app.handle().clone(),
                discord_application_id,
                browser_bridge,
            );

            // 6. Shared State (Consolidated)
            let app_state = AppState::new(
                app.handle().clone(),
                discord_handle,
                app_rules,
                settings,
                hook_token,
                claude_server,
            );

            app.manage(app_state.clone());
            app.manage(tx.clone());

            // 7. Spawn Watcher Task
            services::watcher::start_window_watcher(tx.clone(), app_state.clone());

            // 8. Start the Claude hook receiver only when integration is enabled and installed.
            {
                let state = app_state.clone();
                let sender = tx.clone();
                tauri::async_runtime::spawn(async move {
                    state.sync_claude_server(sender).await;
                });
            }

            // 9. Spawn Engine Task
            services::engine::start_engine(rx, app_state.clone());

            // 10. Update service and its automatic checks
            let updates: AppUpdateService = Arc::new(UpdateService::new(
                app.package_info().version.to_string(),
                TauriUpdateSource::new(app.handle().clone()),
                TauriUpdateNotifier(app.handle().clone()),
                StoredDismissedVersion(app.handle().clone()),
            ));
            app.manage(updates.clone());
            if !tauri::is_dev() {
                tauri::async_runtime::spawn(run_update_checks(updates, app_state));
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_current_presence,
            commands::get_presence_state,
            commands::get_discord_user,
            commands::get_connection_status,
            commands::get_app_rules,
            commands::update_app_rule,
            commands::add_app_rule,
            commands::delete_app_rule,
            commands::reset_app_rules_to_defaults,
            commands::reorder_app_rules,
            commands::get_settings,
            commands::update_settings,
            commands::get_running_processes,
            commands::get_platform_status,
            commands::get_browser_bridge_status,
            commands::get_claude_code_status,
            commands::connect_claude_code,
            commands::disconnect_claude_code,
            commands::select_claude_code_session,
            interface::update::get_update_status,
            interface::update::check_for_updates,
            interface::update::install_update,
            interface::update::dismiss_update,
        ])
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                window.hide().unwrap();
                api.prevent_close();
            }
            _ => {}
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|app_handle, event| match event {
        tauri::RunEvent::Exit => {
            if let Some(state) = app_handle.try_state::<AppState>() {
                log::info!("Application exiting, cleanly disconnecting Discord RPC...");
                state.discord_handle.shutdown_browser_bridge();
                state
                    .discord_handle
                    .send(crate::models::types::EngineCommand::Disconnect);
            }
        }
        _ => {}
    });
}

/// Checks for updates for as long as the app runs, while the setting is on.
async fn run_update_checks(updates: AppUpdateService, app_state: AppState) {
    let mut delay = STARTUP_CHECK_DELAY;
    loop {
        tokio::time::sleep(delay).await;
        let outcome = if app_state.get_settings().await.update_check_enabled {
            updates.check_automatically().await
        } else {
            CheckOutcome::Skipped
        };
        delay = next_check_delay(outcome);
    }
}

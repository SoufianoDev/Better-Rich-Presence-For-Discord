//! Browser bridge transport and Native Messaging host support.
//!
//! The browser extension is the only component that talks to Discord Web.
//! This module authenticates the browser's Native Messaging host over loopback
//! TCP and forwards validated Rich Presence payloads to the selected browser.

use crate::models::types::PresenceData;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

pub const NATIVE_HOST_NAME: &str = "com.soufianodev.better_rich_presence";
pub const CHROMIUM_EXTENSION_ID: &str = "hekcchkokojjdnppgegdoolncfmklpio";
pub const FIREFOX_EXTENSION_ID: &str = "discord-web-rich-presence@soufianodev";
const CONFIG_FILE: &str = "browser-native-host.json";
const PROTOCOL_VERSION: u64 = 1;
const MAX_MESSAGE_SIZE: usize = 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct BrowserBridgeStatus {
    pub enabled: bool,
    pub connected_browsers: Vec<String>,
    pub active_browser: Option<String>,
    pub target_tab_id: Option<i64>,
    pub account_name: Option<String>,
    pub installed_browsers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct HostConfig {
    port: u16,
    token: String,
}

#[derive(Debug, Clone)]
struct SelectedTarget {
    browser: String,
    tab_id: i64,
    account_id: String,
    account_name: String,
}

fn is_valid_discord_account_id(value: &str) -> bool {
    (17..=20).contains(&value.len()) && value.bytes().all(|byte| byte.is_ascii_digit())
}

fn should_activate_target(
    current: Option<&SelectedTarget>,
    next: &SelectedTarget,
    reason: &str,
) -> bool {
    let Some(current) = current else {
        return true;
    };

    reason == "user-selected"
        || (current.browser == next.browser
            && (current.tab_id == next.tab_id
                || (reason == "same-account-failover" && current.account_id == next.account_id)))
}

struct NativeConnection {
    generation: u64,
    writer: TcpStream,
}

struct BridgeShared {
    enabled: AtomicBool,
    connected_generation: AtomicU64,
    default_client_id: AtomicU64,
    connections: Mutex<HashMap<String, NativeConnection>>,
    browser_targets: Mutex<HashMap<String, SelectedTarget>>,
    active_target: Mutex<Option<SelectedTarget>>,
    pending_activity: Mutex<Option<Value>>,
    installed_browsers: Vec<String>,
    app_handle: AppHandle,
}

#[derive(Clone)]
pub struct BrowserBridgeHandle {
    shared: Arc<BridgeShared>,
}

impl BrowserBridgeHandle {
    pub fn set_enabled(&self, enabled: bool) {
        self.shared.enabled.store(enabled, Ordering::Release);
        if enabled {
            self.flush_pending();
        } else {
            self.clear_activity();
        }
        self.emit_status();
    }

    pub fn set_default_client_id(&self, client_id: u64) {
        self.shared
            .default_client_id
            .store(client_id, Ordering::Release);
    }

    pub fn is_enabled(&self) -> bool {
        self.shared.enabled.load(Ordering::Acquire)
    }

    pub fn is_connected(&self) -> bool {
        let active_browser = self
            .shared
            .active_target
            .lock()
            .ok()
            .and_then(|active| active.as_ref().map(|target| target.browser.clone()));
        let Some(browser) = active_browser else {
            return false;
        };
        self.shared
            .connections
            .lock()
            .is_ok_and(|connections| connections.contains_key(&browser))
    }

    pub fn status(&self) -> BrowserBridgeStatus {
        let enabled = self.is_enabled();
        let connected_browsers = self
            .shared
            .connections
            .lock()
            .map(|connections| {
                let mut names: Vec<String> = connections.keys().cloned().collect();
                names.sort();
                names
            })
            .unwrap_or_default();
        let active = self
            .shared
            .active_target
            .lock()
            .ok()
            .and_then(|target| target.clone());

        BrowserBridgeStatus {
            enabled,
            connected_browsers,
            active_browser: active.as_ref().map(|target| target.browser.clone()),
            target_tab_id: active.as_ref().map(|target| target.tab_id),
            account_name: active.map(|target| target.account_name),
            installed_browsers: self.shared.installed_browsers.clone(),
        }
    }

    pub fn set_activity(&self, client_id: u64, data: &PresenceData) -> bool {
        let configured_id = self.shared.default_client_id.load(Ordering::Acquire);
        let application_id = if client_id == 0 {
            configured_id
        } else {
            client_id
        };
        if application_id == 0 {
            log::warn!("Browser Mode cannot publish: no Discord Application ID is configured");
            return false;
        }

        let mut assets = serde_json::Map::new();
        if !data.large_image.is_empty() {
            assets.insert("large_image".into(), json!(data.large_image));
        }
        if !data.large_text.is_empty() {
            assets.insert("large_text".into(), json!(data.large_text));
        }
        if !data.small_image.is_empty() {
            assets.insert("small_image".into(), json!(data.small_image));
        }
        if !data.small_text.is_empty() {
            assets.insert("small_text".into(), json!(data.small_text));
        }

        let mut activity = json!({
            "application_id": application_id.to_string(),
            "name": if data.activity_name.trim().is_empty() { "Better Rich Presence" } else { data.activity_name.trim() },
            "type": 0,
            "details": data.details,
            "state": data.state,
            "assets": assets
        });
        if data.timestamp > 0 {
            activity["timestamps"] = json!({ "start": data.timestamp });
        }

        let message = json!({
            "protocolVersion": PROTOCOL_VERSION,
            "type": "set-activity",
            "activity": activity
        });
        if let Ok(mut pending) = self.shared.pending_activity.lock() {
            *pending = Some(message.clone());
        }
        self.send_to_active(message);
        true
    }

    pub fn clear_activity(&self) {
        if let Ok(mut pending) = self.shared.pending_activity.lock() {
            *pending = None;
        }
        let message = json!({
            "protocolVersion": PROTOCOL_VERSION,
            "type": "clear-activity"
        });
        let active_browser = self
            .shared
            .active_target
            .lock()
            .ok()
            .and_then(|target| target.as_ref().map(|target| target.browser.clone()));

        if let Some(browser) = active_browser {
            self.send_to_browser(&browser, message);
        } else if let Ok(mut connections) = self.shared.connections.lock() {
            for connection in connections.values_mut() {
                let _ = write_json_line(&mut connection.writer, &message);
            }
        }
    }

    fn send_to_active(&self, message: Value) {
        let browser = self
            .shared
            .active_target
            .lock()
            .ok()
            .and_then(|target| target.as_ref().map(|target| target.browser.clone()));
        if let Some(browser) = browser {
            self.send_to_browser(&browser, message);
        }
    }

    fn send_to_browser(&self, browser: &str, message: Value) -> bool {
        let Ok(mut connections) = self.shared.connections.lock() else {
            return false;
        };
        let Some(connection) = connections.get_mut(browser) else {
            return false;
        };
        if let Err(error) = write_json_line(&mut connection.writer, &message) {
            log::debug!("Browser Native Messaging write failed for {browser}: {error}");
            connections.remove(browser);
            self.emit_status();
            return false;
        }
        true
    }

    fn flush_pending(&self) {
        if !self.is_enabled() {
            return;
        }
        let pending = self
            .shared
            .pending_activity
            .lock()
            .ok()
            .and_then(|activity| activity.clone());
        if let Some(message) = pending {
            self.send_to_active(message);
        }
    }

    fn emit_status(&self) {
        let _ = self
            .shared
            .app_handle
            .emit("browser-bridge-status", self.status());
    }

    fn handle_message(&self, browser: &str, message: Value) {
        if message.get("protocolVersion").and_then(Value::as_u64) != Some(PROTOCOL_VERSION) {
            return;
        }
        match message.get("type").and_then(Value::as_str) {
            Some("hello") => {}
            Some("target-selected") => {
                let Some(tab_id) = message.get("tabId").and_then(Value::as_i64) else {
                    return;
                };
                let Some(account_id) = message
                    .get("accountId")
                    .and_then(Value::as_str)
                    .filter(|value| is_valid_discord_account_id(value))
                else {
                    return;
                };
                let account_name = message
                    .get("accountName")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim()
                    .chars()
                    .take(48)
                    .collect::<String>();
                let target = SelectedTarget {
                    browser: browser.to_string(),
                    tab_id,
                    account_id: account_id.to_string(),
                    account_name,
                };
                let reason = message
                    .get("reason")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let previous = self
                    .shared
                    .active_target
                    .lock()
                    .ok()
                    .and_then(|active| active.clone());
                let should_activate = should_activate_target(previous.as_ref(), &target, reason);

                if let Ok(mut targets) = self.shared.browser_targets.lock() {
                    targets.insert(browser.to_string(), target.clone());
                }
                if should_activate {
                    if let Some(previous) = previous
                        .as_ref()
                        .filter(|previous| previous.browser != target.browser)
                    {
                        self.send_to_browser(
                            &previous.browser,
                            json!({
                                "protocolVersion": PROTOCOL_VERSION,
                                "type": "clear-activity"
                            }),
                        );
                    }
                    if let Ok(mut active) = self.shared.active_target.lock() {
                        *active = Some(target);
                    }
                    self.flush_pending();
                }
                self.emit_status();
            }
            Some("target-unavailable") => {
                let previous_tab_id = message.get("previousTabId").and_then(Value::as_i64);
                let account_id = message
                    .get("accountId")
                    .and_then(Value::as_str)
                    .filter(|value| is_valid_discord_account_id(value))
                    .unwrap_or_default()
                    .to_string();
                let mut replacement = None;
                let mut was_active = false;
                if let Ok(mut targets) = self.shared.browser_targets.lock() {
                    if targets
                        .get(browser)
                        .is_some_and(|target| Some(target.tab_id) == previous_tab_id)
                    {
                        targets.remove(browser);
                    }
                    if let Ok(mut active) = self.shared.active_target.lock() {
                        if active.as_ref().is_some_and(|target| {
                            target.browser == browser && Some(target.tab_id) == previous_tab_id
                        }) {
                            was_active = true;
                            replacement = targets
                                .values()
                                .find(|target| {
                                    !account_id.is_empty() && target.account_id == account_id
                                })
                                .cloned();
                            *active = replacement.clone();
                        }
                    }
                }
                if was_active {
                    if replacement.is_some() {
                        self.flush_pending();
                    } else {
                        self.clear_activity();
                    }
                }
                self.emit_status();
            }
            Some("activity-result") | Some("tab-state") => {
                let _ = self.shared.app_handle.emit("browser-bridge-event", message);
            }
            _ => {}
        }
    }

    fn remove_connection(&self, browser: &str, generation: u64) {
        if let Ok(mut connections) = self.shared.connections.lock() {
            if connections
                .get(browser)
                .is_some_and(|connection| connection.generation == generation)
            {
                connections.remove(browser);
            } else {
                return;
            }
        }

        let mut replacement = None;
        let mut was_active = false;
        if let Ok(mut targets) = self.shared.browser_targets.lock() {
            let disconnected_target = targets.remove(browser);
            if let Ok(mut active) = self.shared.active_target.lock() {
                if active
                    .as_ref()
                    .is_some_and(|target| target.browser == browser)
                {
                    was_active = true;
                    let account_id = disconnected_target
                        .as_ref()
                        .map(|target| target.account_id.as_str())
                        .unwrap_or_default();
                    replacement = targets
                        .values()
                        .find(|target| !account_id.is_empty() && target.account_id == account_id)
                        .cloned();
                    *active = replacement.clone();
                }
            }
        }
        if was_active {
            if replacement.is_some() {
                self.flush_pending();
            } else {
                self.clear_activity();
            }
        }
        self.emit_status();
    }
}

impl BrowserBridgeHandle {
    pub fn unavailable(app_handle: AppHandle, default_client_id: u64, enabled: bool) -> Self {
        Self {
            shared: Arc::new(BridgeShared {
                enabled: AtomicBool::new(enabled),
                connected_generation: AtomicU64::new(0),
                default_client_id: AtomicU64::new(default_client_id),
                connections: Mutex::new(HashMap::new()),
                browser_targets: Mutex::new(HashMap::new()),
                active_target: Mutex::new(None),
                pending_activity: Mutex::new(None),
                installed_browsers: Vec::new(),
                app_handle,
            }),
        }
    }
}

/// Starts the authenticated loopback server and registers Native Messaging
/// manifests for the supported browsers found on this machine.
pub fn start(
    config_dir: PathBuf,
    executable: PathBuf,
    app_handle: AppHandle,
    default_client_id: u64,
    enabled: bool,
) -> Result<BrowserBridgeHandle, String> {
    fs::create_dir_all(&config_dir).map_err(|error| error.to_string())?;
    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|error| error.to_string())?;
    let port = listener
        .local_addr()
        .map_err(|error| error.to_string())?
        .port();
    let token = generate_token()?;
    let config = HostConfig {
        port,
        token: token.clone(),
    };
    let config_path = config_dir.join(CONFIG_FILE);
    write_private_json(&config_path, &config)?;

    let installed_browsers = register_native_hosts(&config_dir, &executable)?;
    let shared = Arc::new(BridgeShared {
        enabled: AtomicBool::new(enabled),
        connected_generation: AtomicU64::new(0),
        default_client_id: AtomicU64::new(default_client_id),
        connections: Mutex::new(HashMap::new()),
        browser_targets: Mutex::new(HashMap::new()),
        active_target: Mutex::new(None),
        pending_activity: Mutex::new(None),
        installed_browsers,
        app_handle,
    });
    let handle = BrowserBridgeHandle { shared };

    let server_handle = handle.clone();
    thread::Builder::new()
        .name("browser-native-messaging".into())
        .spawn(move || {
            for incoming in listener.incoming() {
                match incoming {
                    Ok(stream) => {
                        let client_handle = server_handle.clone();
                        let expected_token = token.clone();
                        let _ = thread::Builder::new()
                            .name("browser-native-client".into())
                            .spawn(move || handle_client(stream, expected_token, client_handle));
                    }
                    Err(error) => log::warn!("Browser Native Messaging listener failed: {error}"),
                }
            }
        })
        .map_err(|error| error.to_string())?;

    Ok(handle)
}

fn handle_client(stream: TcpStream, expected_token: String, handle: BrowserBridgeHandle) {
    let mut reader = match stream.try_clone() {
        Ok(stream) => BufReader::new(stream),
        Err(error) => {
            log::debug!("Could not clone browser host stream: {error}");
            return;
        }
    };
    let mut writer = stream;
    let _ = reader
        .get_ref()
        .set_read_timeout(Some(Duration::from_secs(8)));

    let mut auth_line = String::new();
    if reader.read_line(&mut auth_line).is_err() || auth_line.len() > 8192 {
        return;
    }
    let auth: Value = match serde_json::from_str(&auth_line) {
        Ok(value) => value,
        Err(_) => return,
    };
    if auth.get("type").and_then(Value::as_str) != Some("auth")
        || auth.get("token").and_then(Value::as_str) != Some(expected_token.as_str())
    {
        let _ = write_json_line(
            &mut writer,
            &json!({"protocolVersion": PROTOCOL_VERSION, "type": "host-status", "status": "unauthorized"}),
        );
        return;
    }

    let mut browser = auth
        .get("browser")
        .and_then(Value::as_str)
        .filter(|name| matches!(*name, "chrome" | "edge" | "brave" | "vivaldi" | "firefox"))
        .unwrap_or("unknown")
        .to_string();
    let generation = handle
        .shared
        .connected_generation
        .fetch_add(1, Ordering::AcqRel)
        + 1;
    let writer_clone = match writer.try_clone() {
        Ok(stream) => stream,
        Err(_) => return,
    };
    if let Ok(mut connections) = handle.shared.connections.lock() {
        connections.insert(
            browser.clone(),
            NativeConnection {
                generation,
                writer: writer_clone,
            },
        );
    }

    let _ = write_json_line(
        &mut writer,
        &json!({"protocolVersion": PROTOCOL_VERSION, "type": "host-status", "status": "ready"}),
    );
    handle.emit_status();
    handle.flush_pending();
    let _ = reader.get_ref().set_read_timeout(None);

    loop {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) if line.len() <= MAX_MESSAGE_SIZE => {
                if let Ok(message) = serde_json::from_str::<Value>(&line) {
                    if message.get("type").and_then(Value::as_str) == Some("hello") {
                        let detected_browser = message
                            .get("browser")
                            .and_then(Value::as_str)
                            .filter(|name| {
                                matches!(*name, "chrome" | "edge" | "brave" | "vivaldi" | "firefox")
                            });
                        if let Some(detected_browser) = detected_browser {
                            if detected_browser != browser {
                                if let Ok(mut connections) = handle.shared.connections.lock() {
                                    if connections.get(&browser).is_some_and(|connection| {
                                        connection.generation == generation
                                    }) {
                                        connections.remove(&browser);
                                    }
                                    if let Ok(writer_clone) = writer.try_clone() {
                                        connections.insert(
                                            detected_browser.to_string(),
                                            NativeConnection {
                                                generation,
                                                writer: writer_clone,
                                            },
                                        );
                                        browser = detected_browser.to_string();
                                    }
                                }
                                handle.emit_status();
                            }
                        }
                    }
                    handle.handle_message(&browser, message);
                }
            }
            Ok(_) => break,
            Err(error) => {
                log::debug!("Browser Native Messaging connection ended: {error}");
                break;
            }
        }
    }
    handle.remove_connection(&browser, generation);
}

fn write_json_line(writer: &mut TcpStream, value: &Value) -> io::Result<()> {
    let bytes = serde_json::to_vec(value).map_err(io::Error::other)?;
    if bytes.len() > MAX_MESSAGE_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "message exceeds size limit",
        ));
    }
    writer.write_all(&bytes)?;
    writer.write_all(b"\n")?;
    writer.flush()
}

fn generate_token() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|error| error.to_string())?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn write_private_json(path: &Path, value: &impl Serialize) -> Result<(), String> {
    let bytes = serde_json::to_vec(value).map_err(|error| error.to_string())?;
    fs::write(path, bytes).map_err(|error| error.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn register_native_hosts(config_dir: &Path, executable: &Path) -> Result<Vec<String>, String> {
    let executable = if let Some(appimage) = std::env::var_os("APPIMAGE") {
        PathBuf::from(appimage)
    } else {
        executable.to_path_buf()
    };
    let executable = executable.canonicalize().unwrap_or(executable);
    let native_dir = config_dir.join("native-messaging");
    fs::create_dir_all(&native_dir).map_err(|error| error.to_string())?;
    let mut installed = Vec::new();

    #[cfg(target_os = "linux")]
    {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        if let Some(home) = home {
            let browsers = [
                ("chrome", home.join(".config/google-chrome")),
                ("edge", home.join(".config/microsoft-edge")),
                ("brave", home.join(".config/BraveSoftware/Brave-Browser")),
                ("vivaldi", home.join(".config/vivaldi")),
            ];
            for (name, browser_dir) in browsers {
                if browser_dir.exists() {
                    let host_dir = browser_dir.join("NativeMessagingHosts");
                    fs::create_dir_all(&host_dir).map_err(|error| error.to_string())?;
                    let manifest = chromium_manifest(&executable);
                    write_json_file(
                        &host_dir.join(format!("{NATIVE_HOST_NAME}.json")),
                        &manifest,
                    )?;
                    installed.push(name.to_string());
                }
            }

            if home.join(".mozilla").exists() {
                let host_dir = home.join(".mozilla/native-messaging-hosts");
                fs::create_dir_all(&host_dir).map_err(|error| error.to_string())?;
                let manifest = firefox_manifest(&executable);
                write_json_file(
                    &host_dir.join(format!("{NATIVE_HOST_NAME}.json")),
                    &manifest,
                )?;
                installed.push("firefox".to_string());
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        let browsers = [
            ("chrome", "Software\\Google\\Chrome\\NativeMessagingHosts"),
            ("edge", "Software\\Microsoft\\Edge\\NativeMessagingHosts"),
            (
                "brave",
                "Software\\BraveSoftware\\Brave-Browser\\NativeMessagingHosts",
            ),
            ("vivaldi", "Software\\Vivaldi\\NativeMessagingHosts"),
            ("firefox", "Software\\Mozilla\\NativeMessagingHosts"),
        ];
        for (name, registry_base) in browsers {
            let manifest_path = native_dir.join(format!("{name}.json"));
            let manifest = if name == "firefox" {
                firefox_manifest(&executable)
            } else {
                chromium_manifest(&executable)
            };
            write_json_file(&manifest_path, &manifest)?;
            if register_windows_manifest(registry_base, &manifest_path).is_ok() {
                installed.push(name.to_string());
            }
        }
    }

    Ok(installed)
}

fn chromium_manifest(executable: &Path) -> Value {
    json!({
        "name": NATIVE_HOST_NAME,
        "description": "Better Rich Presence browser connection",
        "path": executable,
        "type": "stdio",
        "allowed_origins": [format!("chrome-extension://{CHROMIUM_EXTENSION_ID}/")]
    })
}

fn firefox_manifest(executable: &Path) -> Value {
    json!({
        "name": NATIVE_HOST_NAME,
        "description": "Better Rich Presence browser connection",
        "path": executable,
        "type": "stdio",
        "allowed_extensions": [FIREFOX_EXTENSION_ID]
    })
}

fn write_json_file(path: &Path, value: &Value) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(value).map_err(|error| error.to_string())?;
    fs::write(path, bytes).map_err(|error| error.to_string())
}

#[cfg(target_os = "windows")]
fn register_windows_manifest(registry_base: &str, manifest_path: &Path) -> Result<(), String> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key_path = format!("{registry_base}\\{NATIVE_HOST_NAME}");
    let (key, _) = hkcu
        .create_subkey(key_path)
        .map_err(|error| error.to_string())?;
    key.set_value("", &manifest_path.to_string_lossy().to_string())
        .map_err(|error| error.to_string())
}

fn user_config_dir() -> Result<PathBuf, String> {
    #[cfg(target_os = "windows")]
    {
        return std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .map(|path| path.join("dev.soufianodev.better-rich-presence"))
            .ok_or_else(|| "APPDATA is not available".into());
    }

    #[cfg(target_os = "linux")]
    {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
            .ok_or_else(|| "The user config directory is unavailable".to_string())?;
        return Ok(base.join("dev.soufianodev.better-rich-presence"));
    }

    #[allow(unreachable_code)]
    Err("Native Messaging is not supported on this operating system".into())
}

/// Entry point used by the same desktop executable when launched by a browser.
pub fn run_native_host(browser: &str) -> Result<(), String> {
    let config_path = user_config_dir()?.join(CONFIG_FILE);
    let mut stream = connect_to_desktop(&config_path, browser)?;

    let input_stream = stream.try_clone().map_err(|error| error.to_string())?;
    thread::Builder::new()
        .name("native-messaging-stdin".into())
        .spawn(move || {
            if let Err(error) = forward_from_browser(input_stream) {
                log::debug!("Native Messaging input ended: {error}");
            }
        })
        .map_err(|error| error.to_string())?;

    forward_to_browser(stream);
    Ok(())
}

fn connect_to_desktop(config_path: &Path, browser: &str) -> Result<TcpStream, String> {
    loop {
        let config = match fs::read(config_path)
            .map_err(|error| error.to_string())
            .and_then(|bytes| {
                serde_json::from_slice::<HostConfig>(&bytes).map_err(|error| error.to_string())
            }) {
            Ok(config) => config,
            Err(_) => {
                thread::sleep(Duration::from_secs(1));
                continue;
            }
        };

        let mut stream = match TcpStream::connect(("127.0.0.1", config.port)) {
            Ok(stream) => stream,
            Err(_) => {
                thread::sleep(Duration::from_secs(1));
                continue;
            }
        };
        stream
            .set_nodelay(true)
            .map_err(|error| error.to_string())?;
        if write_json_line(
            &mut stream,
            &json!({"type": "auth", "token": config.token, "browser": browser}),
        )
        .is_ok()
        {
            return Ok(stream);
        }
        thread::sleep(Duration::from_secs(1));
    }
}
fn read_native_frame(reader: &mut impl Read) -> io::Result<Option<Vec<u8>>> {
    let mut header = [0u8; 4];
    let mut read = 0;
    while read < header.len() {
        match reader.read(&mut header[read..])? {
            0 if read == 0 => return Ok(None),
            0 => {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "truncated frame header",
                ))
            }
            count => read += count,
        }
    }

    let size = u32::from_le_bytes(header) as usize;
    if size == 0 || size > MAX_MESSAGE_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid Native Messaging frame size",
        ));
    }
    let mut payload = vec![0u8; size];
    reader.read_exact(&mut payload)?;
    Ok(Some(payload))
}

fn write_line_delimited_message(writer: &mut impl Write, payload: &[u8]) -> io::Result<()> {
    writer.write_all(payload)?;
    writer.write_all(b"\n")?;
    writer.flush()
}

fn forward_from_browser(mut stream: TcpStream) -> Result<(), String> {
    let result = (|| {
        let stdin = io::stdin();
        let mut input = stdin.lock();
        loop {
            match read_native_frame(&mut input) {
                Ok(Some(payload)) => {
                    let message: Value = serde_json::from_slice(&payload)
                        .map_err(|error| format!("Invalid browser message: {error}"))?;
                    let kind = message
                        .get("type")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    if message.get("protocolVersion").and_then(Value::as_u64)
                        != Some(PROTOCOL_VERSION)
                        || !matches!(
                            kind,
                            "hello"
                                | "tab-state"
                                | "target-selected"
                                | "target-unavailable"
                                | "activity-result"
                        )
                    {
                        continue;
                    }
                    write_line_delimited_message(&mut stream, &payload)
                        .map_err(|error| error.to_string())?;
                }
                Ok(None) => return Ok(()),
                Err(error) => return Err(error.to_string()),
            }
        }
    })();

    let _ = stream.shutdown(Shutdown::Both);
    result
}

fn forward_to_browser(stream: TcpStream) {
    let mut reader = BufReader::new(stream);
    let stdout = io::stdout();
    let mut output = stdout.lock();

    loop {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) if line.len() <= MAX_MESSAGE_SIZE => {
                let payload = line.trim_end_matches(['\r', '\n']).as_bytes();
                if payload.is_empty() {
                    continue;
                }
                let Ok(size) = u32::try_from(payload.len()) else {
                    break;
                };
                if output
                    .write_all(&size.to_le_bytes())
                    .and_then(|_| output.write_all(payload))
                    .and_then(|_| output.flush())
                    .is_err()
                {
                    break;
                }
            }
            Ok(_) => break,
            Err(_) => break,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn validates_discord_account_ids_as_decimal_snowflakes() {
        assert!(is_valid_discord_account_id("123456789012345678"));
        assert!(!is_valid_discord_account_id("personal"));
        assert!(!is_valid_discord_account_id("123"));
        assert!(!is_valid_discord_account_id("123456789012345678901"));
    }

    #[test]
    fn background_reconnect_cannot_take_over_a_different_account() {
        let current = SelectedTarget {
            browser: "chrome".into(),
            tab_id: 10,
            account_id: "123456789012345678".into(),
            account_name: "Personal".into(),
        };
        let next = SelectedTarget {
            browser: "firefox".into(),
            tab_id: 20,
            account_id: "223456789012345678".into(),
            account_name: "Work".into(),
        };

        assert!(!should_activate_target(
            Some(&current),
            &next,
            "background-reconnected"
        ));
        assert!(should_activate_target(
            Some(&current),
            &next,
            "user-selected"
        ));
    }

    #[test]
    fn same_browser_can_fail_over_to_another_tab_with_the_same_account() {
        let current = SelectedTarget {
            browser: "chrome".into(),
            tab_id: 10,
            account_id: "123456789012345678".into(),
            account_name: "Personal".into(),
        };
        let next = SelectedTarget {
            browser: "chrome".into(),
            tab_id: 20,
            account_id: "123456789012345678".into(),
            account_name: "Personal".into(),
        };

        assert!(should_activate_target(
            Some(&current),
            &next,
            "same-account-failover"
        ));
    }

    #[test]
    fn another_browser_cannot_take_over_on_reconnect_even_with_same_account() {
        let current = SelectedTarget {
            browser: "chrome".into(),
            tab_id: 10,
            account_id: "123456789012345678".into(),
            account_name: "Personal".into(),
        };
        let next = SelectedTarget {
            browser: "firefox".into(),
            tab_id: 20,
            account_id: "123456789012345678".into(),
            account_name: "Personal".into(),
        };

        assert!(!should_activate_target(
            Some(&current),
            &next,
            "background-reconnected"
        ));
        assert!(!should_activate_target(
            Some(&current),
            &next,
            "same-account-failover"
        ));
    }

    #[test]
    fn reads_a_length_prefixed_native_message() {
        let payload = br#"{"protocolVersion":1,"type":"hello"}"#;
        let mut frame = (payload.len() as u32).to_le_bytes().to_vec();
        frame.extend_from_slice(payload);

        let mut reader = Cursor::new(frame);
        assert_eq!(
            read_native_frame(&mut reader).unwrap(),
            Some(payload.to_vec())
        );
    }

    #[test]
    fn forwards_native_messages_with_a_real_line_separator() {
        let payload = br#"{"protocolVersion":1,"type":"hello"}"#;
        let mut output = Vec::new();
        write_line_delimited_message(&mut output, payload).unwrap();

        let mut expected = payload.to_vec();
        expected.push(10);
        assert_eq!(output, expected);
    }

    #[test]
    fn rejects_zero_length_native_message() {
        let mut reader = Cursor::new(0u32.to_le_bytes().to_vec());
        assert_eq!(
            read_native_frame(&mut reader).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn rejects_oversized_native_message() {
        let mut reader = Cursor::new(((MAX_MESSAGE_SIZE + 1) as u32).to_le_bytes().to_vec());
        assert_eq!(
            read_native_frame(&mut reader).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn native_host_manifests_only_allow_the_extension_ids() {
        let executable = Path::new("/opt/better-rich-presence");

        let chromium = chromium_manifest(executable);
        assert_eq!(
            chromium["allowed_origins"][0],
            format!("chrome-extension://{CHROMIUM_EXTENSION_ID}/")
        );
        assert!(chromium.get("args").is_none());

        let firefox = firefox_manifest(executable);
        assert_eq!(firefox["allowed_extensions"][0], FIREFOX_EXTENSION_ID);
        assert!(firefox.get("args").is_none());
    }

    #[test]
    fn generated_install_token_is_256_bits_of_hex() {
        let token = generate_token().unwrap();
        assert_eq!(token.len(), 64);
        assert!(token.bytes().all(|byte| byte.is_ascii_hexdigit()));
    }
}

use std::env::VarError;

/// Name of the build-time variable that holds the shared Discord Application ID.
/// It is never committed: release builds get it from a CI secret.
const CLIENT_ID_VAR: &str = "DISCORD_CLIENT_ID";

fn main() {
    println!("cargo:rerun-if-env-changed={CLIENT_ID_VAR}");

    let client_id = match std::env::var(CLIENT_ID_VAR) {
        Err(VarError::NotPresent) => None,
        Ok(raw) if raw.is_empty() => None,
        Ok(raw) => match raw.trim().parse::<u64>() {
            Ok(id) if id > 0 => Some(id),
            _ => panic!("{CLIENT_ID_VAR} must be a positive integer"),
        },
        Err(VarError::NotUnicode(_)) => panic!("{CLIENT_ID_VAR} must be a positive integer"),
    };
    if client_id.is_none() {
        println!(
            "cargo:warning={CLIENT_ID_VAR} is not set: the app will build but not connect to Discord"
        );
    }
    println!(
        "cargo:rustc-env=BRP_DISCORD_CLIENT_ID={}",
        client_id.unwrap_or(0)
    );

    tauri_build::build()
}

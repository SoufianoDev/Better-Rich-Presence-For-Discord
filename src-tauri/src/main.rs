// Prevents additional console window on Windows across all build profiles, DO NOT REMOVE!!
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let chromium_origin = format!(
        "chrome-extension://{}/",
        better_rich_presence_lib::services::browser_bridge::CHROMIUM_EXTENSION_ID
    );
    let is_chromium_host = args.first().is_some_and(|arg| arg == &chromium_origin);
    let is_firefox_host = args
        .get(1)
        .is_some_and(|arg| arg == better_rich_presence_lib::services::browser_bridge::FIREFOX_EXTENSION_ID);

    if is_chromium_host || is_firefox_host {
        if let Err(error) =
            better_rich_presence_lib::services::browser_bridge::run_native_host("unknown")
        {
            eprintln!("Better Rich Presence Native Messaging Host: {error}");
            std::process::exit(1);
        }
        return;
    }

    better_rich_presence_lib::run()
}

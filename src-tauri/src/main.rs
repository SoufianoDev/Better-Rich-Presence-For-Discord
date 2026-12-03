// Prevents additional console window on Windows across all build profiles, DO NOT REMOVE!!
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

fn main() {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("--native-messaging-host") {
        let browser = args.next().unwrap_or_else(|| "unknown".to_string());
        if let Err(error) =
            better_rich_presence_lib::services::browser_bridge::run_native_host(&browser)
        {
            eprintln!("Better Rich Presence Native Messaging Host: {error}");
            std::process::exit(1);
        }
        return;
    }

    better_rich_presence_lib::run()
}

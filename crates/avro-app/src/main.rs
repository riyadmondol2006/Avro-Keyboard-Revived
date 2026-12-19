//! `avro-keyboard-revived` — the companion app of Avro Keyboard Revived.
//!
//! * no arguments        open the settings window (the welcome guide on first run)
//! * `--background`      stay running quietly: automatic update checks
//!                       (and the tray icon on Windows)
//! * `--check-updates`   check once, install if an update is available, exit
//! * `--version`         print the version

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod background;
mod platform;
mod ui;
mod updater;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |a: &str| args.iter().any(|x| x == a);
    if has("--version") || has("-V") {
        println!("{} {}", avro_shared::APP_NAME, avro_shared::VERSION);
        return;
    }
    if has("--background") {
        avro_shared::logging::init("background");
        background::run();
        return;
    }
    if has("--check-updates") {
        avro_shared::logging::init("updater");
        background::check_once(true);
        return;
    }
    avro_shared::logging::init("settings");
    ui::run();
}

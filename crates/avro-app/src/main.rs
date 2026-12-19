//! `avro-keyboard-revived` — the companion app of Avro Keyboard Revived.
//!
//! * no arguments          open the settings window (the welcome guide on first run)
//! * `--check-updates`     check once, install if an update is available, exit
//!   (`--system` when run by the Windows scheduled task / Linux timer)
//! * `--enable-ime`        add the input method to the user's input sources
//!   (run by the Windows installer)
//! * `--disable-ime`       Windows: remove it from the user's keyboards again
//!   (run by the uninstaller)
//! * `--topbar`            Windows: the floating বাংলা / English bar
//!   (`--topbar --at-sign-in` when Windows starts it; the user can turn that
//!   off in the settings)
//! * `--version`           print the version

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
    if has("--check-updates") {
        avro_shared::logging::init(if has("--system") {
            "updater-system"
        } else {
            "updater"
        });
        background::check_once(true);
        return;
    }
    if has("--topbar") {
        #[cfg(windows)]
        {
            avro_shared::logging::init("topbar");
            std::process::exit(avro_tsf::topbar::run(has("--at-sign-in")));
        }
        #[cfg(not(windows))]
        return;
    }
    if has("--disable-ime") {
        #[cfg(windows)]
        {
            avro_shared::logging::init("settings");
            match avro_tsf::register::disable_for_current_user() {
                Ok(()) => log::info!("input method removed from the user's keyboards"),
                Err(e) => log::warn!("could not remove the input method: {e}"),
            }
        }
        return;
    }
    if has("--enable-ime") {
        avro_shared::logging::init("settings");
        match platform::enable_input_method() {
            Ok((_, en)) => log::info!("input method enabled: {en}"),
            Err(e) => log::warn!("could not enable the input method: {e}"),
        }
        return;
    }
    avro_shared::logging::init("settings");
    background::ensure_scheduled_check();
    platform::sync_top_bar(avro_shared::Config::load().ui.show_top_bar);
    ui::run();
}

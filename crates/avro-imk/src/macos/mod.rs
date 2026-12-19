//! The macOS frontend: an InputMethodKit server whose input controller
//! drives one process-wide [`avro_core::Engine`].
//!
//! ```text
//!   macOS text system ──► AvroRevivedInputController (controller.rs)
//!                              │  handleEvent:client:
//!                              ▼
//!                         state.rs  (Engine + config, main thread only)
//!                              │  Update { commit, marked text, panel }
//!                              ▼
//!          client.rs (insertText / setMarkedText)   candidates.rs (NSPanel)
//! ```
//!
//! Every Objective-C entry point runs its Rust code inside [`guard`], so a
//! Rust panic never unwinds into Objective-C; the key is passed on instead.

mod candidates;
mod client;
mod controller;
mod install;
mod menu;
mod server;
mod state;
mod tis;

use std::panic::{self, AssertUnwindSafe};

use avro_shared::{APP_NAME, VERSION};

use crate::text::{self, Mode};

pub fn main() {
    let mode = text::parse_args(std::env::args().skip(1));
    match mode {
        Mode::Version => println!("{APP_NAME} input method {VERSION}"),
        Mode::Help => print!("{}", text::USAGE),
        Mode::Install => finish(install::install()),
        Mode::Uninstall => finish(install::uninstall()),
        Mode::Status => println!("{}", install::status().as_str()),
        Mode::Server => {
            avro_shared::logging::init("input-method");
            install_panic_hook();
            server::run();
        }
    }
}

/// Print the one-line result of `--install` / `--uninstall` and exit.
fn finish(result: Result<(), String>) {
    match result {
        Ok(()) => println!("ok"),
        Err(e) => {
            // Keep it on one line: the settings app shows it to the user.
            let e = e.replace(['\n', '\r'], " ");
            println!("error: {e}");
            std::process::exit(1);
        }
    }
}

fn install_panic_hook() {
    panic::set_hook(Box::new(|info| {
        log::error!("panic: {info}");
        if std::env::var_os("AVRO_REVIVED_LOG_STDERR").is_some() {
            eprintln!("panic: {info}");
        }
    }));
}

/// Run `f`, turning a Rust panic into `default` (after logging it and
/// resetting the engine, whose state may be half-updated).
pub(crate) fn guard<R>(what: &str, default: R, f: impl FnOnce() -> R) -> R {
    match panic::catch_unwind(AssertUnwindSafe(f)) {
        Ok(r) => r,
        Err(_) => {
            log::error!("recovered from a panic in {what}; the key is passed to the application");
            let _ = panic::catch_unwind(|| {
                state::with_state(|s| s.engine.reset());
                candidates::hide();
            });
            default
        }
    }
}

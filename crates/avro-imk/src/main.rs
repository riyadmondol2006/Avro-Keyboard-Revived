//! `AvroRevivedInput` — the macOS input method of Avro Keyboard Revived,
//! built on InputMethodKit.
//!
//! macOS starts it (without arguments) from
//! `~/Library/Input Methods/AvroRevivedInput.app`. The settings app runs it
//! with `--install`, `--uninstall` or `--status` (see [`text::USAGE`]).

#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

mod keymap;
mod text;

#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "macos")]
fn main() {
    macos::main();
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!(
        "AvroRevivedInput is the macOS input method of Avro Keyboard Revived and only runs on macOS."
    );
}

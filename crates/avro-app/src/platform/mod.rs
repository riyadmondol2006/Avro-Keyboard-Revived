//! Operating-system integration used by the settings app: is the input
//! method installed and enabled, enable it, open the system keyboard
//! settings, and explain how to switch between Bangla and English.

#![allow(dead_code)]

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as imp;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as imp;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
use windows as imp;

/// State of the Avro Keyboard Revived input method in the operating system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImStatus {
    /// Installed and in the user's list of input methods: ready to type.
    Ready,
    /// Installed but not yet added to the user's input methods.
    NeedsEnabling,
    /// The input method files are missing (broken or partial install).
    NotInstalled,
    /// Could not tell (with a technical detail for the log).
    Unknown(String),
}

pub fn input_method_status() -> ImStatus {
    imp::input_method_status()
}

/// Add the input method to the user's input sources. Returns a short
/// user-facing success message (Bangla, English).
pub fn enable_input_method() -> Result<(String, String), String> {
    imp::enable_input_method()
}

/// Open the operating system's keyboard / input source settings.
pub fn open_system_keyboard_settings() -> Result<(), String> {
    imp::open_system_keyboard_settings()
}

/// How to switch between Bangla and English on this system, as
/// (Bangla, English) sentences.
pub fn how_to_switch() -> (&'static str, &'static str) {
    imp::how_to_switch()
}

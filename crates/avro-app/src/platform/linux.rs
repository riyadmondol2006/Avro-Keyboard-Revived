//! STUB — to be implemented.

use super::ImStatus;

pub fn input_method_status() -> ImStatus {
    ImStatus::Unknown("not implemented".into())
}

pub fn enable_input_method() -> Result<(String, String), String> {
    Err("not implemented".into())
}

pub fn open_system_keyboard_settings() -> Result<(), String> {
    Err("not implemented".into())
}

pub fn how_to_switch() -> (&'static str, &'static str) {
    ("", "")
}

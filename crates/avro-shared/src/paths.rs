//! Where configuration and user data are stored.
//!
//! * Linux:   `$XDG_CONFIG_HOME/avro-keyboard-revived/` and `$XDG_DATA_HOME/avro-keyboard-revived/`
//! * macOS:   `~/Library/Application Support/Avro Keyboard Revived/`
//! * Windows: `%APPDATA%\Avro Keyboard Revived\`

use std::env;
use std::path::PathBuf;

#[cfg_attr(target_os = "windows", allow(dead_code))]
fn home() -> Option<PathBuf> {
    env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .map(PathBuf::from)
}

/// Directory holding `config.toml`.
pub fn config_dir() -> Option<PathBuf> {
    if let Some(dir) = env::var_os("AVRO_REVIVED_CONFIG_DIR").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    #[cfg(target_os = "windows")]
    {
        env::var_os("APPDATA").map(|p| PathBuf::from(p).join(crate::APP_NAME))
    }
    #[cfg(target_os = "macos")]
    {
        home().map(|h| h.join("Library/Application Support").join(crate::APP_NAME))
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        env::var_os("XDG_CONFIG_HOME")
            .filter(|d| !d.is_empty())
            .map(PathBuf::from)
            .or_else(|| home().map(|h| h.join(".config")))
            .map(|d| d.join(crate::APP_ID))
    }
}

/// Directory holding user data (my autocorrect words, remembered choices,
/// logs, downloaded updates).
pub fn data_dir() -> Option<PathBuf> {
    if let Some(dir) = env::var_os("AVRO_REVIVED_CONFIG_DIR").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    {
        config_dir()
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        env::var_os("XDG_DATA_HOME")
            .filter(|d| !d.is_empty())
            .map(PathBuf::from)
            .or_else(|| home().map(|h| h.join(".local/share")))
            .map(|d| d.join(crate::APP_ID))
    }
}

pub fn config_file() -> Option<PathBuf> {
    config_dir().map(|d| d.join("config.toml"))
}

pub fn user_autocorrect_file() -> Option<PathBuf> {
    data_dir().map(|d| d.join("my-autocorrect.txt"))
}

pub fn choices_file() -> Option<PathBuf> {
    data_dir().map(|d| d.join("remembered-choices.txt"))
}

pub fn log_dir() -> Option<PathBuf> {
    data_dir().map(|d| d.join("logs"))
}

pub fn updates_dir() -> Option<PathBuf> {
    data_dir().map(|d| d.join("updates"))
}

//! Things every Avro Keyboard Revived component shares: the product
//! identity, where files live, the configuration file, the user's own
//! autocorrect words and remembered suggestion choices, and a tiny logger.

pub mod clock;
pub mod config;
pub mod logging;
pub mod paths;
pub mod userdata;

pub use config::{Config, ConfigError, TextSize, UiLanguage, UiSettings, UpdateSettings};

/// Human readable product name.
pub const APP_NAME: &str = "Avro Keyboard Revived";
/// Machine friendly identifier (file names, IBus engine name, ...).
pub const APP_ID: &str = "avro-keyboard-revived";
/// Reverse-DNS identifier (macOS bundle id, D-Bus names).
pub const BUNDLE_ID: &str = "io.github.riyadmondol2006.AvroKeyboardRevived";
/// GitHub repository that hosts releases (used by the updater).
pub const GITHUB_REPO: &str = "riyadmondol2006/Avro-Keyboard-Revived";
/// Project home page.
pub const HOMEPAGE: &str = "https://github.com/riyadmondol2006/Avro-Keyboard-Revived";
/// Version of this build.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

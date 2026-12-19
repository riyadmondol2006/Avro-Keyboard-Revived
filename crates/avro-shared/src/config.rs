//! The configuration file (`config.toml`), shared by the input method and
//! the settings app. Unknown or missing keys fall back to defaults, so old
//! files keep working after upgrades.

use std::fs;
use std::io;
use std::path::Path;
use std::time::SystemTime;

use avro_core::EngineSettings;
use serde::{Deserialize, Serialize};

use crate::paths;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Config {
    /// Typing behaviour.
    pub typing: EngineSettings,
    /// Look and feel.
    pub ui: UiSettings,
    /// Automatic updates.
    pub updates: UpdateSettings,
}

/// Language of the program's own windows and menus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum UiLanguage {
    #[default]
    Bangla,
    English,
}

/// Overall text size of windows and the suggestion list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum TextSize {
    Normal,
    #[default]
    Large,
    ExtraLarge,
    Huge,
}

impl TextSize {
    /// Scale factor relative to the platform's normal UI font.
    pub fn scale(self) -> f32 {
        match self {
            TextSize::Normal => 1.0,
            TextSize::Large => 1.25,
            TextSize::ExtraLarge => 1.5,
            TextSize::Huge => 2.0,
        }
    }

    /// Point size for the suggestion (candidate) window text.
    pub fn candidate_points(self) -> f32 {
        match self {
            TextSize::Normal => 14.0,
            TextSize::Large => 18.0,
            TextSize::ExtraLarge => 22.0,
            TextSize::Huge => 28.0,
        }
    }

    pub const ALL: [TextSize; 4] = [
        TextSize::Normal,
        TextSize::Large,
        TextSize::ExtraLarge,
        TextSize::Huge,
    ];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiSettings {
    pub language: UiLanguage,
    pub text_size: TextSize,
    /// Black-on-white / white-on-black colours with strong borders.
    pub high_contrast: bool,
    /// Briefly show a big "বাংলা" / "English" sign when the mode changes.
    pub show_mode_banner: bool,
    /// Show the small hint line (what you typed in English) above suggestions.
    pub show_typed_letters: bool,
    /// Keyboard shortcut that switches between Bangla and English inside
    /// the input method. Empty = none. Examples: "F12" (Avro's classic
    /// key, the Windows default), "Ctrl+Space", "Ctrl+Alt+B". On Linux and
    /// macOS the system shortcut (Super+Space / Ctrl+Space) also works.
    pub toggle_shortcut: String,
    /// The welcome guide has been completed.
    pub setup_done: bool,
    /// Windows: the small floating bar that shows বাংলা / English and
    /// switches with one click (like the classic Avro "Top Bar").
    pub show_top_bar: bool,
    /// Only the বাংলা / English button, without the other buttons.
    pub top_bar_compact: bool,
    /// Windows: start the floating bar when the user signs in.
    pub start_with_windows: bool,
    /// The floating bar's one-time "click here to switch" hint was shown.
    pub top_bar_hint_shown: bool,
    /// Where the user dragged the bar (screen pixels); empty = default
    /// place above the taskbar.
    pub top_bar_position: Option<[i32; 2]>,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            language: UiLanguage::default(),
            text_size: TextSize::default(),
            high_contrast: false,
            show_mode_banner: true,
            show_typed_letters: true,
            toggle_shortcut: if cfg!(target_os = "windows") {
                "F12".into()
            } else {
                String::new()
            },
            setup_done: false,
            show_top_bar: true,
            top_bar_compact: false,
            start_with_windows: true,
            top_bar_hint_shown: false,
            top_bar_position: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdateSettings {
    /// Check for, download and install updates automatically.
    pub automatic: bool,
    /// Unix time of the last successful check.
    pub last_check: u64,
    /// A version the user chose to skip.
    pub skipped_version: String,
}

impl Default for UpdateSettings {
    fn default() -> Self {
        Self {
            automatic: true,
            last_check: 0,
            skipped_version: String::new(),
        }
    }
}

impl Config {
    /// Load the configuration, falling back to defaults on any problem.
    pub fn load() -> Config {
        paths::config_file()
            .map(|p| Self::load_from(&p))
            .unwrap_or_default()
    }

    pub fn load_from(path: &Path) -> Config {
        match fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text).unwrap_or_else(|e| {
                log::warn!("config {} is invalid ({e}); using defaults", path.display());
                Config::default()
            }),
            Err(_) => Config::default(),
        }
    }

    /// Save atomically (write a temp file, then rename).
    pub fn save(&self) -> io::Result<()> {
        let path = paths::config_file().ok_or_else(|| io::Error::other("no config directory"))?;
        self.save_to(&path)
    }

    pub fn save_to(&self, path: &Path) -> io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(io::Error::other)?;
        write_atomic(path, text.as_bytes())
    }

    /// Modification time of the config file, used to notice changes made
    /// by the settings app.
    pub fn modified() -> Option<SystemTime> {
        paths::config_file()
            .and_then(|p| fs::metadata(p).ok())
            .and_then(|m| m.modified().ok())
    }
}

/// Write `data` to `path` via a temporary file + rename so readers never
/// see a half-written file.
pub fn write_atomic(path: &Path, data: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    fs::write(&tmp, data)?;
    match fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            Err(e)
        }
    }
}

/// Watches the config file and reloads it when it changes.
#[derive(Debug)]
pub struct ConfigWatcher {
    config: Config,
    stamp: Option<SystemTime>,
    words_stamp: Option<SystemTime>,
    choices_stamp: Option<SystemTime>,
}

/// Which user data files changed (see [`ConfigWatcher::poll_user_data`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UserDataChanges {
    /// `my-autocorrect.txt` changed: reload the autocorrect list.
    pub words: bool,
    /// The remembered-choices file changed: refresh the choice memory.
    pub choices: bool,
}

fn mtime(p: Option<std::path::PathBuf>) -> Option<SystemTime> {
    p.and_then(|p| fs::metadata(p).ok())
        .and_then(|m| m.modified().ok())
}

impl Default for ConfigWatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl ConfigWatcher {
    pub fn new() -> Self {
        Self {
            stamp: Config::modified(),
            config: Config::load(),
            words_stamp: mtime(paths::user_autocorrect_file()),
            choices_stamp: mtime(paths::choices_file()),
        }
    }

    /// Did the user's own word lists change? Applying these never needs to
    /// interrupt the word being typed.
    pub fn poll_user_data(&mut self) -> UserDataChanges {
        let words = mtime(paths::user_autocorrect_file());
        let choices = mtime(paths::choices_file());
        let c = UserDataChanges {
            words: words != self.words_stamp,
            choices: choices != self.choices_stamp,
        };
        self.words_stamp = words;
        self.choices_stamp = choices;
        c
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Reload if the file changed. Returns true when the config changed.
    pub fn poll(&mut self) -> bool {
        let stamp = Config::modified();
        if stamp == self.stamp {
            return false;
        }
        self.stamp = stamp;
        let new = Config::load();
        if new != self.config {
            self.config = new;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_partial_files() {
        let c = Config::default();
        let s = toml::to_string_pretty(&c).unwrap();
        let back: Config = toml::from_str(&s).unwrap();
        assert_eq!(c, back);
        let partial: Config = toml::from_str("[ui]\nlanguage = \"english\"\n").unwrap();
        assert_eq!(partial.ui.language, UiLanguage::English);
        assert!(partial.updates.automatic);
        assert!(partial.typing.suggestions);
        // Files from 1.0 (no floating bar settings): the bar is on.
        assert!(partial.ui.show_top_bar);
        assert!(partial.ui.start_with_windows);
        assert_eq!(partial.ui.top_bar_position, None);
    }

    #[test]
    fn floating_bar_position_roundtrip() {
        let mut c = Config::default();
        c.ui.top_bar_position = Some([-1200, 40]);
        c.ui.top_bar_compact = true;
        let s = toml::to_string_pretty(&c).unwrap();
        let back: Config = toml::from_str(&s).unwrap();
        assert_eq!(back.ui.top_bar_position, Some([-1200, 40]));
        assert!(back.ui.top_bar_compact);
        assert_eq!(c, back);
    }
}

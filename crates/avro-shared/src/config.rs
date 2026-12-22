//! The configuration file (`config.toml`), shared by the input method and
//! the settings app. Unknown or missing keys fall back to defaults, so old
//! files keep working after upgrades.

use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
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
    /// Scale of the settings window's text (16 px at normal size).
    pub fn scale(self) -> f32 {
        match self {
            TextSize::Normal => 1.0,
            TextSize::Large => 1.15,
            TextSize::ExtraLarge => 1.35,
            TextSize::Huge => 1.7,
        }
    }

    /// Scale of the floating bar. It grows less than text does: it lies on
    /// top of other programs.
    pub fn bar_scale(self) -> f32 {
        match self {
            TextSize::Normal => 1.0,
            TextSize::Large => 1.1,
            TextSize::ExtraLarge => 1.25,
            TextSize::Huge => 1.5,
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
    /// Keyboard shortcut that switches between normal (Unicode) Bangla and
    /// old Bijoy (ANSI) output, as in the original Avro ("Shift+F12" on
    /// Windows). Empty = none.
    pub output_shortcut: String,
    /// The welcome guide has been completed.
    pub setup_done: bool,
    /// Windows: the small floating bar that shows বাংলা / English and
    /// switches with one click (like the classic Avro "Top Bar").
    pub show_top_bar: bool,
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
            output_shortcut: if cfg!(target_os = "windows") {
                "Shift+F12".into()
            } else {
                String::new()
            },
            setup_done: false,
            show_top_bar: true,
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

/// Why the configuration file could not be loaded.
#[derive(Debug)]
pub enum ConfigError {
    /// The file exists but could not be read (permissions, disk error).
    Read(io::Error),
    /// The file was read but is not a valid configuration (damaged or
    /// edited by hand).
    Parse(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Read(e) => write!(f, "the settings file could not be read: {e}"),
            ConfigError::Parse(e) => write!(f, "the settings file is damaged: {e}"),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConfigError::Read(e) => Some(e),
            ConfigError::Parse(_) => None,
        }
    }
}

impl From<ConfigError> for io::Error {
    fn from(e: ConfigError) -> io::Error {
        match e {
            ConfigError::Read(e) => e,
            ConfigError::Parse(_) => io::Error::new(io::ErrorKind::InvalidData, e.to_string()),
        }
    }
}

impl Config {
    /// Load the configuration, falling back to defaults on any problem.
    ///
    /// Only for reading. Code that saves the configuration afterwards should
    /// use [`Config::update`] (input methods) or [`Config::load_or_backup`]
    /// (the settings app), so a damaged file is never silently replaced by
    /// defaults.
    pub fn load() -> Config {
        paths::config_file()
            .map(|p| Self::load_from(&p))
            .unwrap_or_default()
    }

    pub fn load_from(path: &Path) -> Config {
        Self::try_load_from(path).unwrap_or_else(|e| {
            log::warn!("config {}: {e}; using defaults", path.display());
            Config::default()
        })
    }

    /// Load the configuration. A missing file (first start) gives the
    /// defaults; a file that cannot be read or parsed is an error.
    pub fn try_load() -> Result<Config, ConfigError> {
        match paths::config_file() {
            Some(p) => Self::try_load_from(&p),
            None => Ok(Config::default()),
        }
    }

    pub fn try_load_from(path: &Path) -> Result<Config, ConfigError> {
        match fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text).map_err(|e| ConfigError::Parse(e.to_string())),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Config::default()),
            // Not UTF-8: the file is damaged, not unreadable.
            Err(e) if e.kind() == io::ErrorKind::InvalidData => {
                Err(ConfigError::Parse(e.to_string()))
            }
            Err(e) => Err(ConfigError::Read(e)),
        }
    }

    /// Change some settings and save: loads the file fresh, applies
    /// `change` and writes it back. Returns the saved configuration.
    ///
    /// Use this instead of saving a cached copy, which would overwrite what
    /// the settings app (or another input method process) saved meanwhile.
    /// When the file cannot be read or parsed nothing is written.
    pub fn update(change: impl FnOnce(&mut Config)) -> io::Result<Config> {
        let path = paths::config_file().ok_or_else(|| io::Error::other("no config directory"))?;
        Self::update_at(&path, change)
    }

    /// [`Config::update`] for the file at `path`.
    pub fn update_at(path: &Path, change: impl FnOnce(&mut Config)) -> io::Result<Config> {
        let mut cfg = Self::try_load_from(path)?;
        let before = cfg.clone();
        change(&mut cfg);
        // Nothing changed: leave the file (and its timestamp) alone.
        if cfg != before {
            cfg.save_to(path)?;
        }
        Ok(cfg)
    }

    /// Load the configuration for the settings app. A damaged file is
    /// renamed to `config.bad.toml` (so the next save cannot destroy it) and
    /// the defaults are returned together with the backup's path, so the
    /// app can tell the user.
    pub fn load_or_backup() -> (Config, Option<PathBuf>) {
        match paths::config_file() {
            Some(p) => Self::load_or_backup_at(&p),
            None => (Config::default(), None),
        }
    }

    /// [`Config::load_or_backup`] for the file at `path`.
    pub fn load_or_backup_at(path: &Path) -> (Config, Option<PathBuf>) {
        match Self::try_load_from(path) {
            Ok(c) => (c, None),
            Err(ConfigError::Parse(e)) => {
                let backup = path.with_file_name(format!(
                    "{}.bad.toml",
                    path.file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("config")
                ));
                match fs::rename(path, &backup) {
                    Ok(()) => {
                        log::warn!(
                            "config {} is damaged ({e}); moved it to {} and using defaults",
                            path.display(),
                            backup.display()
                        );
                        (Config::default(), Some(backup))
                    }
                    Err(re) => {
                        log::warn!(
                            "config {} is damaged ({e}) and could not be moved aside ({re})",
                            path.display()
                        );
                        (Config::default(), None)
                    }
                }
            }
            Err(e @ ConfigError::Read(_)) => {
                // Possibly a passing problem (file locked by a backup or
                // antivirus program): leave the file alone.
                log::warn!("config {}: {e}; using defaults", path.display());
                (Config::default(), None)
            }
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
/// see a half-written file, and a power cut never leaves an empty one.
pub fn write_atomic(path: &Path, data: &[u8]) -> io::Result<()> {
    // Unique per process *and* per call: two threads of one process may
    // save the same file at once.
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty());
    if let Some(dir) = dir {
        fs::create_dir_all(dir)?;
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_file_name(format!("{name}.{}-{n}.tmp", std::process::id()));
    let written = (|| {
        let mut f: File = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(data)?;
        // The data must be on disk before the rename makes it the real
        // file; otherwise a crash can leave an empty settings file.
        f.sync_all()
    })();
    let result = written.and_then(|()| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    #[cfg(unix)]
    if result.is_ok()
        && let Some(dir) = dir
    {
        // Make the rename itself durable (best effort).
        let _ = File::open(dir).and_then(|d| d.sync_all());
    }
    result
}

/// Watches the config file and reloads it when it changes.
#[derive(Debug)]
pub struct ConfigWatcher {
    path: Option<PathBuf>,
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

fn mtime(p: Option<PathBuf>) -> Option<SystemTime> {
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
        Self::watching(paths::config_file())
    }

    fn watching(path: Option<PathBuf>) -> Self {
        Self {
            stamp: mtime(path.clone()),
            config: path.as_deref().map(Config::load_from).unwrap_or_default(),
            path,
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
        let stamp = mtime(self.path.clone());
        if stamp == self.stamp {
            return false;
        }
        self.stamp = stamp;
        let loaded = match &self.path {
            Some(p) => Config::try_load_from(p),
            None => Ok(Config::default()),
        };
        match loaded {
            Ok(new) if new != self.config => {
                self.config = new;
                true
            }
            Ok(_) => false,
            Err(e) => {
                // Half-edited or damaged: keep typing with the settings we
                // have instead of switching everything back to defaults.
                log::warn!("{e}; keeping the previous settings");
                false
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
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
        // Files from 1.0 have no "English digits" switch: off.
        assert!(!partial.typing.english_digits);
        // Files from 1.0 (no floating bar settings): the bar is on.
        assert!(partial.ui.show_top_bar);
        assert!(partial.ui.start_with_windows);
        assert_eq!(partial.ui.top_bar_position, None);
    }

    #[test]
    fn floating_bar_position_roundtrip() {
        let mut c = Config::default();
        c.ui.top_bar_position = Some([-1200, 40]);
        let s = toml::to_string_pretty(&c).unwrap();
        let back: Config = toml::from_str(&s).unwrap();
        assert_eq!(back.ui.top_bar_position, Some([-1200, 40]));
        assert_eq!(c, back);
    }
    /// A fresh, empty directory for one test.
    pub(crate) fn temp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("avro-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn update_keeps_settings_saved_by_others() {
        let dir = temp_dir("update");
        let path = dir.join("config.toml");
        // The input method started with defaults; then the settings app
        // saved "huge" text.
        let cached = Config::default();
        let mut other = Config::default();
        other.ui.text_size = TextSize::Huge;
        other.save_to(&path).unwrap();
        // A menu toggle must not bring back the stale "large".
        let saved = Config::update_at(&path, |c| c.typing.suggestions = false).unwrap();
        assert_eq!(cached.ui.text_size, TextSize::Large);
        let disk = Config::try_load_from(&path).unwrap();
        assert_eq!(disk.ui.text_size, TextSize::Huge);
        assert!(!disk.typing.suggestions);
        assert_eq!(saved, disk);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn damaged_file_is_never_overwritten() {
        let dir = temp_dir("damaged");
        let path = dir.join("config.toml");
        let damaged = "[ui]\ntext_size = \"huge\"\n[typing\nlayout = ";
        fs::write(&path, damaged).unwrap();
        assert!(matches!(
            Config::try_load_from(&path),
            Err(ConfigError::Parse(_))
        ));
        assert!(Config::update_at(&path, |c| c.typing.suggestions = false).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), damaged);

        // The settings app moves it aside and tells the user.
        let (cfg, backup) = Config::load_or_backup_at(&path);
        assert_eq!(cfg, Config::default());
        let backup = backup.expect("backup path");
        assert_eq!(backup, dir.join("config.bad.toml"));
        assert_eq!(fs::read_to_string(&backup).unwrap(), damaged);
        assert!(!path.exists());
        // Missing file: defaults, nothing to report.
        assert_eq!(Config::load_or_backup_at(&path), (Config::default(), None));
        assert_eq!(Config::try_load_from(&path).unwrap(), Config::default());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn watcher_keeps_settings_when_file_is_damaged() {
        let dir = temp_dir("watcher");
        let path = dir.join("config.toml");
        let mut c = Config::default();
        c.typing.layout = "probhat".into();
        c.save_to(&path).unwrap();
        let mut w = ConfigWatcher::watching(Some(path.clone()));
        assert_eq!(w.config().typing.layout, "probhat");
        // Make sure the timestamp changes even on coarse file systems.
        std::thread::sleep(std::time::Duration::from_millis(20));
        fs::write(&path, "[typing]\nlayout = ").unwrap();
        let f = File::options().write(true).open(&path).unwrap();
        f.set_modified(SystemTime::now() + std::time::Duration::from_secs(5))
            .unwrap();
        assert!(!w.poll());
        assert_eq!(w.config().typing.layout, "probhat");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn concurrent_atomic_writes() {
        let dir = temp_dir("atomic");
        let path = dir.join("file.txt");
        let threads: Vec<_> = (0..8)
            .map(|t| {
                let path = path.clone();
                std::thread::spawn(move || {
                    for i in 0..25 {
                        write_atomic(&path, format!("thread {t} write {i}").as_bytes()).unwrap();
                    }
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        assert!(fs::read_to_string(&path).unwrap().starts_with("thread "));
        // No temporary files left behind.
        let names: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names, vec![std::ffi::OsString::from("file.txt")]);
        let _ = fs::remove_dir_all(dir);
    }
}

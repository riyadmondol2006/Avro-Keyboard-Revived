//! Identifiers, command line parsing and user-visible texts (Bangla and
//! English). Pure Rust, tested on every OS.

use avro_shared::UiLanguage;

/// Bundle identifier of the input method. macOS requires `.inputmethod.`
/// in the identifier of an InputMethodKit bundle.
pub const IM_BUNDLE_ID: &str = "io.github.riyadmondol2006.inputmethod.AvroKeyboardRevived";
/// `InputMethodConnectionName` in the input method's Info.plist.
pub const IM_CONNECTION_NAME: &str =
    "io.github.riyadmondol2006.inputmethod.AvroKeyboardRevived_Connection";
/// Objective-C class name of the input controller
/// (`InputMethodServerControllerClass` in Info.plist).
pub const CONTROLLER_CLASS: &str = "AvroRevivedInputController";
/// Folder name of the input method bundle.
pub const IM_BUNDLE_NAME: &str = "AvroRevivedInput.app";
/// The main app (settings, welcome guide, updates).
pub const MAIN_APP_PATH: &str = "/Applications/Avro Keyboard Revived.app";

/// What the program was asked to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Run as the input method (launched by macOS).
    Server,
    Install,
    Uninstall,
    Status,
    Version,
    Help,
}

/// Parse the command line. Unknown arguments (macOS may pass its own, such
/// as `-psn_…` or `-NSDocumentRevisionsDebugMode`) start the input method.
pub fn parse_args<I: IntoIterator<Item = S>, S: AsRef<str>>(args: I) -> Mode {
    for a in args {
        match a.as_ref() {
            "--install" => return Mode::Install,
            "--uninstall" => return Mode::Uninstall,
            "--status" => return Mode::Status,
            "--version" | "-V" => return Mode::Version,
            "--help" | "-h" => return Mode::Help,
            _ => {}
        }
    }
    Mode::Server
}

pub const USAGE: &str = "\
AvroRevivedInput — the macOS input method of Avro Keyboard Revived

Usage:
  AvroRevivedInput              run as input method (macOS starts it)
  AvroRevivedInput --install    copy to ~/Library/Input Methods, register,
                                enable and select it; prints `ok` or `error: …`
  AvroRevivedInput --uninstall  disable and remove it; prints `ok` or `error: …`
  AvroRevivedInput --status     prints `ready`, `needs-enabling` or `not-installed`
  AvroRevivedInput --version    prints the version
";

/// Status line printed by `--status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ready,
    NeedsEnabling,
    NotInstalled,
}

impl Status {
    pub fn from_facts(bundle_installed: bool, enabled: bool) -> Status {
        match (bundle_installed, enabled) {
            (false, _) => Status::NotInstalled,
            (true, true) => Status::Ready,
            (true, false) => Status::NeedsEnabling,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Status::Ready => "ready",
            Status::NeedsEnabling => "needs-enabling",
            Status::NotInstalled => "not-installed",
        }
    }
}

/// Texts of the input menu (the menu-bar input source menu).
#[derive(Debug, Clone, Copy)]
pub struct Texts {
    bn: bool,
}

impl Texts {
    pub fn new(lang: UiLanguage) -> Self {
        Self {
            bn: lang == UiLanguage::Bangla,
        }
    }

    fn t(&self, bangla: &'static str, english: &'static str) -> &'static str {
        if self.bn { bangla } else { english }
    }

    pub fn mode(&self, typing_bangla: bool) -> &'static str {
        if typing_bangla {
            self.t(
                "বাংলা লেখা চালু (ইংরেজিতে যেতে চাপুন)",
                "Typing Bangla (click for English)",
            )
        } else {
            self.t(
                "ইংরেজি লেখা চালু (বাংলায় যেতে চাপুন)",
                "Typing English (click for Bangla)",
            )
        }
    }

    pub fn layouts(&self) -> &'static str {
        self.t("কিবোর্ড লেআউট", "Keyboard layout")
    }

    pub fn phonetic(&self) -> &'static str {
        self.t(
            "অভ্র ফোনেটিক (ইংরেজি অক্ষরে)",
            "Avro Phonetic (type in English letters)",
        )
    }

    pub fn suggestions(&self) -> &'static str {
        self.t("শব্দের পরামর্শ দেখাও", "Show word suggestions")
    }

    pub fn settings(&self) -> &'static str {
        self.t("সেটিংস ও সাহায্য…", "Settings and help…")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args() {
        assert_eq!(parse_args(Vec::<String>::new()), Mode::Server);
        assert_eq!(parse_args(["-psn_0_12345"]), Mode::Server);
        assert_eq!(parse_args(["--install"]), Mode::Install);
        assert_eq!(parse_args(["--uninstall"]), Mode::Uninstall);
        assert_eq!(parse_args(["--status"]), Mode::Status);
        assert_eq!(parse_args(["--version"]), Mode::Version);
        assert_eq!(parse_args(["-h"]), Mode::Help);
    }

    #[test]
    fn status() {
        assert_eq!(Status::from_facts(false, true).as_str(), "not-installed");
        assert_eq!(Status::from_facts(true, false).as_str(), "needs-enabling");
        assert_eq!(Status::from_facts(true, true).as_str(), "ready");
    }

    #[test]
    fn bundle_id_is_an_input_method_id() {
        assert!(IM_BUNDLE_ID.contains(".inputmethod."));
        assert!(IM_CONNECTION_NAME.starts_with(IM_BUNDLE_ID));
    }

    #[test]
    fn texts_follow_language() {
        assert_eq!(Texts::new(UiLanguage::English).layouts(), "Keyboard layout");
        assert_eq!(Texts::new(UiLanguage::Bangla).layouts(), "কিবোর্ড লেআউট");
    }
}

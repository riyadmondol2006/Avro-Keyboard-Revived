//! macOS: the input method is a separate app bundle nested inside the main
//! app (`Contents/Resources/AvroRevivedInput.app`). Its executable knows
//! how to register itself with the system:
//!
//! * `AvroRevivedInput --status`  prints `ready`, `needs-enabling` or `not-installed`
//! * `AvroRevivedInput --install` prints `ok` or `error: <reason>`

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::ImStatus;

const HELPER_BUNDLE: &str = "AvroRevivedInput.app";
const HELPER_EXE: &str = "AvroRevivedInput";

pub fn input_method_status() -> ImStatus {
    let Some(helper) = helper() else {
        return ImStatus::NotInstalled;
    };
    match run(&helper, "--status") {
        Ok(out) => parse_status(&out),
        Err(e) => ImStatus::Unknown(e),
    }
}

pub fn enable_input_method() -> Result<(String, String), String> {
    let helper = helper().ok_or_else(|| format!("{HELPER_BUNDLE} was not found inside the app"))?;
    let out = run(&helper, "--install")?;
    parse_install(&out)?;
    let (bn, en) = how_to_switch();
    Ok((
        format!("বাংলা লেখা চালু হয়েছে। {bn} প্রথমবার কাজ না করলে একবার লগ আউট করে আবার লগ ইন করুন।"),
        format!(
            "Bangla typing is turned on. {en} If it does not work the first time, log out and log in again once."
        ),
    ))
}

pub fn open_system_keyboard_settings() -> Result<(), String> {
    let status = Command::new("open")
        .arg("x-apple.systempreferences:com.apple.Keyboard-Settings.extension")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("could not run open: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("open failed ({status})"))
    }
}

pub fn how_to_switch() -> (&'static str, &'static str) {
    (
        "বাংলা আর ইংরেজির মধ্যে বদলাতে Control চাবি চেপে ধরে Space চাপুন, অথবা 🌐 (গ্লোব) চাবি চাপুন।",
        "To switch between Bangla and English, hold Control and press Space, or press the 🌐 (Globe) key.",
    )
}

/// Path of the input method helper executable, if it exists.
fn helper() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let exe = exe.canonicalize().unwrap_or(exe);
    helper_path(&exe).filter(|p| p.is_file())
}

/// `<App>.app/Contents/MacOS/<exe>` →
/// `<App>.app/Contents/Resources/AvroRevivedInput.app/Contents/MacOS/AvroRevivedInput`.
fn helper_path(main_exe: &Path) -> Option<PathBuf> {
    let macos_dir = main_exe.parent()?;
    if macos_dir.file_name()? != "MacOS" {
        return None;
    }
    let contents = macos_dir.parent()?;
    if contents.file_name()? != "Contents" {
        return None;
    }
    Some(
        contents
            .join("Resources")
            .join(HELPER_BUNDLE)
            .join("Contents/MacOS")
            .join(HELPER_EXE),
    )
}

fn run(helper: &Path, arg: &str) -> Result<String, String> {
    let out = Command::new(helper)
        .arg(arg)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("could not run {}: {e}", helper.display()))?;
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() || !stdout.trim().is_empty() {
        Ok(stdout)
    } else {
        Err(format!(
            "{} {arg} failed ({}): {}",
            HELPER_EXE,
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// Interpret the last non-empty line printed by `--status`.
fn parse_status(output: &str) -> ImStatus {
    match last_line(output) {
        "ready" => ImStatus::Ready,
        "needs-enabling" => ImStatus::NeedsEnabling,
        "not-installed" => ImStatus::NotInstalled,
        other => ImStatus::Unknown(format!("unexpected status from {HELPER_EXE}: {other:?}")),
    }
}

/// Interpret the last non-empty line printed by `--install`.
fn parse_install(output: &str) -> Result<(), String> {
    let line = last_line(output);
    if line == "ok" {
        Ok(())
    } else if let Some(reason) = line.strip_prefix("error:") {
        Err(reason.trim().to_string())
    } else {
        Err(format!("unexpected answer from {HELPER_EXE}: {line:?}"))
    }
}

fn last_line(output: &str) -> &str {
    output
        .lines()
        .map(str::trim)
        .rfind(|l| !l.is_empty())
        .unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_nested_helper() {
        let exe =
            Path::new("/Applications/Avro Keyboard Revived.app/Contents/MacOS/AvroKeyboardRevived");
        assert_eq!(
            helper_path(exe).unwrap(),
            Path::new(
                "/Applications/Avro Keyboard Revived.app/Contents/Resources/AvroRevivedInput.app/Contents/MacOS/AvroRevivedInput"
            )
        );
        assert_eq!(
            helper_path(Path::new("/usr/local/bin/avro-keyboard-revived")),
            None
        );
    }

    #[test]
    fn parses_status() {
        assert_eq!(parse_status("ready\n"), ImStatus::Ready);
        assert_eq!(
            parse_status("log line\nneeds-enabling\n"),
            ImStatus::NeedsEnabling
        );
        assert_eq!(parse_status("not-installed"), ImStatus::NotInstalled);
        assert!(matches!(parse_status(""), ImStatus::Unknown(_)));
    }

    #[test]
    fn parses_install() {
        assert_eq!(parse_install("ok\n"), Ok(()));
        assert_eq!(
            parse_install("error: permission denied\n"),
            Err("permission denied".into())
        );
        assert!(parse_install("").is_err());
    }
}

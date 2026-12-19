//! `--install`, `--uninstall` and `--status`, run by the settings app (or
//! from a terminal). They do not need the InputMethodKit server.
//!
//! macOS only loads input methods from `~/Library/Input Methods` or
//! `/Library/Input Methods`, so the bundle that contains this executable is
//! copied to `~/Library/Input Methods/AvroRevivedInput.app`, registered with
//! Text Input Sources, enabled and selected.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

use objc2::rc::autoreleasepool;
use objc2_app_kit::NSRunningApplication;
use objc2_foundation::NSString;

use super::tis;
use crate::text::{IM_BUNDLE_ID, IM_BUNDLE_NAME, Status};

fn home() -> Result<PathBuf, String> {
    std::env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| "HOME is not set".to_string())
}

/// `~/Library/Input Methods/AvroRevivedInput.app`
fn installed_bundle() -> Result<PathBuf, String> {
    Ok(home()?.join("Library/Input Methods").join(IM_BUNDLE_NAME))
}

/// The `.app` bundle containing this executable
/// (`X.app/Contents/MacOS/AvroRevivedInput`).
fn own_bundle() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("cannot find this program: {e}"))?;
    let exe = exe.canonicalize().unwrap_or(exe);
    let bundle = exe
        .parent()
        .filter(|p| p.ends_with("Contents/MacOS"))
        .and_then(Path::parent)
        .and_then(Path::parent)
        .filter(|b| {
            b.extension().is_some_and(|e| e == "app") && b.join("Contents/Info.plist").is_file()
        })
        .ok_or_else(|| format!("{} is not inside an .app bundle", exe.display()))?;
    Ok(bundle.to_path_buf())
}

fn same_path(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// Copy `src` to `dest` with `ditto` (keeps the code signature, symlinks
/// and extended attributes), replacing an older copy.
fn copy_bundle(src: &Path, dest: &Path) -> Result<(), String> {
    let parent = dest.parent().ok_or("invalid destination")?;
    fs::create_dir_all(parent).map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    let tmp = parent.join(format!(".{IM_BUNDLE_NAME}.new-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let out = Command::new("/usr/bin/ditto")
        .arg(src)
        .arg(&tmp)
        .stdout(Stdio::null())
        .output()
        .map_err(|e| format!("cannot run ditto: {e}"))?;
    if !out.status.success() {
        let _ = fs::remove_dir_all(&tmp);
        return Err(format!(
            "copying the input method failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    if dest.exists() {
        fs::remove_dir_all(dest).map_err(|e| {
            let _ = fs::remove_dir_all(&tmp);
            format!("cannot remove the old {}: {e}", dest.display())
        })?;
    }
    fs::rename(&tmp, dest).map_err(|e| {
        let _ = fs::remove_dir_all(&tmp);
        format!("cannot move the input method into place: {e}")
    })
}

/// Remove the download quarantine, so Gatekeeper does not block the copy
/// that macOS launches on its own (it cannot show "Open Anyway" for it).
fn remove_quarantine(path: &Path) {
    let _ = Command::new("/usr/bin/xattr")
        .args(["-d", "-r", "com.apple.quarantine"])
        .arg(path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// Quit running copies of the input method (except this process) so macOS
/// starts the new version on the next key press.
fn stop_running_instances() {
    let me = std::process::id() as i32;
    autoreleasepool(|_| {
        let apps = NSRunningApplication::runningApplicationsWithBundleIdentifier(
            &NSString::from_str(IM_BUNDLE_ID),
        );
        for app in apps.iter() {
            if app.processIdentifier() != me {
                log::info!(
                    "stopping running input method (pid {})",
                    app.processIdentifier()
                );
                app.forceTerminate();
            }
        }
    });
}

pub fn install() -> Result<(), String> {
    avro_shared::logging::init("input-method");
    let dest = installed_bundle()?;
    let src = own_bundle()?;
    log::info!("install: {} -> {}", src.display(), dest.display());
    if !same_path(&src, &dest) {
        copy_bundle(&src, &dest)?;
        stop_running_instances();
    }
    remove_quarantine(&dest);
    autoreleasepool(|_| enable_and_select(&dest))
}

fn enable_and_select(bundle: &Path) -> Result<(), String> {
    tis::register(bundle)?;
    // The new source can take a moment to show up after registering.
    let mut sources = Vec::new();
    for _ in 0..20 {
        sources = tis::sources_of_bundle(IM_BUNDLE_ID);
        if !sources.is_empty() {
            break;
        }
        sleep(Duration::from_millis(250));
    }
    if sources.is_empty() {
        return Err("macOS did not list the input method yet; please log out and log back in, then run this again".into());
    }
    for s in &sources {
        if !s.is_enabled() && s.is_enable_capable() {
            s.enable().map_err(|st| {
                format!("TISEnableInputSource({}) failed with status {st}", s.id())
            })?;
        }
    }
    // Enabled is what matters; if selecting fails the user can pick it in
    // the menu bar.
    if let Some(s) = sources.iter().find(|s| s.is_select_capable())
        && let Err(st) = s.select()
    {
        log::warn!("TISSelectInputSource({}) failed with status {st}", s.id());
    }
    log::info!(
        "install: enabled {}",
        sources
            .iter()
            .map(tis::Source::id)
            .collect::<Vec<_>>()
            .join(", ")
    );
    Ok(())
}

pub fn uninstall() -> Result<(), String> {
    avro_shared::logging::init("input-method");
    let dest = installed_bundle()?;
    autoreleasepool(|_| {
        for s in tis::sources_of_bundle(IM_BUNDLE_ID) {
            if s.is_enabled()
                && let Err(st) = s.disable()
            {
                log::warn!("TISDisableInputSource({}) failed with status {st}", s.id());
            }
        }
    });
    stop_running_instances();
    if dest.exists() {
        fs::remove_dir_all(&dest).map_err(|e| format!("cannot remove {}: {e}", dest.display()))?;
    }
    log::info!("uninstalled {}", dest.display());
    Ok(())
}

pub fn status() -> Status {
    let user = installed_bundle()
        .map(|p| p.join("Contents/Info.plist").is_file())
        .unwrap_or(false);
    let system = Path::new("/Library/Input Methods")
        .join(IM_BUNDLE_NAME)
        .join("Contents/Info.plist")
        .is_file();
    let enabled = autoreleasepool(|_| {
        tis::sources_of_bundle(IM_BUNDLE_ID)
            .iter()
            .any(tis::Source::is_enabled)
    });
    Status::from_facts(user || system, enabled)
}

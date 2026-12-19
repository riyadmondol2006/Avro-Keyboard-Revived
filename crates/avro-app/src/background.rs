//! Scheduled update checks.
//!
//! Started by the operating system's scheduler, not kept running:
//! * Windows: a daily scheduled task (created by the installer) runs
//!   `AvroKeyboardRevived.exe --check-updates --system` as SYSTEM.
//! * Linux: a daily systemd timer (installed with the package) runs
//!   `avro-keyboard-revived --check-updates --system` as root.
//! * macOS: a per-user LaunchAgent (created by the app) runs
//!   `AvroKeyboardRevived --check-updates` once a day.

use std::time::{SystemTime, UNIX_EPOCH};

use avro_shared::Config;

use crate::updater::{self, Check, Installed};

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Check once; when `install` is true and an update exists (and automatic
/// updates are on), install it.
pub fn check_once(install: bool) {
    let system = std::env::args().any(|a| a == "--system");
    updater::set_system_mode(system);
    let Some(_lock) = updater::lock() else {
        log::info!("another update check is running");
        return;
    };
    updater::cleanup_previous_update();
    let mut cfg = if system { None } else { Some(Config::load()) };
    let automatic = match &cfg {
        Some(c) => c.updates.automatic,
        None => updater::policy_allows_updates(),
    };
    if !automatic {
        log::info!("automatic updates are turned off");
        return;
    }
    match updater::check() {
        Ok(Check::UpToDate) => log::info!("up to date ({})", avro_shared::VERSION),
        Ok(Check::Available(rel)) => {
            let skipped = cfg
                .as_ref()
                .is_some_and(|c| c.updates.skipped_version == rel.version);
            if skipped {
                log::info!("update {} skipped by the user", rel.version);
            } else if install {
                log::info!("installing update {}", rel.version);
                match updater::install(&rel, &|_| {}) {
                    Ok(Installed::Done) | Ok(Installed::InstallerStarted) => {
                        log::info!("update {} installed", rel.version)
                    }
                    Ok(Installed::NeedsUserAction(msg)) => {
                        log::warn!("update needs the user: {msg}")
                    }
                    Err(e) => log::error!("update failed: {e}"),
                }
            } else {
                log::info!("update {} is available", rel.version);
            }
        }
        Err(e) => log::warn!("update check failed: {e}"),
    }
    if let Some(c) = cfg.as_mut() {
        // Change just this on the file (never over newer or damaged
        // settings).
        let t = now();
        if let Err(e) = Config::update(|f| f.updates.last_check = t) {
            log::warn!("could not record the update check: {e}");
        }
        c.updates.last_check = t;
    }
}

/// Make sure the daily update check is scheduled (macOS LaunchAgent).
/// Windows and Linux get theirs from the installer/package.
pub fn ensure_scheduled_check() {
    #[cfg(target_os = "macos")]
    macos::ensure_launch_agent();
}

#[cfg(target_os = "macos")]
mod macos {
    use std::path::PathBuf;
    use std::process::Command;

    const LABEL: &str = "io.github.riyadmondol2006.AvroKeyboardRevived.updater";

    pub fn ensure_launch_agent() {
        let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
            return;
        };
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        // Only for the installed app, not for development builds.
        if !exe.to_string_lossy().contains(".app/Contents/MacOS/") {
            return;
        }
        let dir = home.join("Library/LaunchAgents");
        let plist = dir.join(format!("{LABEL}.plist"));
        let body = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>{LABEL}</string>
  <key>ProgramArguments</key>
  <array><string>{}</string><string>--check-updates</string></array>
  <key>StartInterval</key><integer>86400</integer>
  <key>RunAtLoad</key><true/>
  <key>ProcessType</key><string>Background</string>
  <key>LowPriorityIO</key><true/>
</dict>
</plist>
"#,
            exe.display()
        );
        if std::fs::read_to_string(&plist).ok().as_deref() == Some(body.as_str()) {
            return;
        }
        let _ = std::fs::create_dir_all(&dir);
        if std::fs::write(&plist, body).is_ok() {
            let uid = Command::new("id")
                .arg("-u")
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .unwrap_or_default();
            let target = format!("gui/{uid}");
            let _ = Command::new("launchctl")
                .args(["bootout", &target])
                .arg(&plist)
                .status();
            let _ = Command::new("launchctl")
                .args(["bootstrap", &target])
                .arg(&plist)
                .status();
        }
    }
}

//! Automatic updates from GitHub Releases.
//!
//! STUB — implemented separately. The UI only uses the public API below.

#![allow(dead_code)]

/// A release published on GitHub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// Version without the leading `v`, e.g. `1.2.0`.
    pub version: String,
    /// Release notes (Markdown).
    pub notes: String,
    /// Web page of the release.
    pub page_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Check {
    UpToDate,
    Available(Release),
}

/// Progress while downloading, 0.0 ..= 1.0.
pub type Progress = f32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Installed {
    /// Update installed; the app should restart itself (done by the updater
    /// on platforms where that is possible) — show a "done" message.
    Done,
    /// An installer was started; this app should quit now.
    InstallerStarted,
    /// The user has to finish the update (message explains how).
    NeedsUserAction(String),
}

/// Check GitHub for a newer version. Blocking (run it off the UI thread).
pub fn check() -> Result<Check, String> {
    Err("not implemented yet".into())
}

/// Download, verify and install `release`. Blocking.
pub fn install(_release: &Release, _progress: &dyn Fn(Progress)) -> Result<Installed, String> {
    Err("not implemented yet".into())
}

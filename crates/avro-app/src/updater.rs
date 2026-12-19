//! Automatic updates from GitHub Releases.
//!
//! Every release carries `SHA256SUMS.txt` and `SHA256SUMS.txt.sig`, an
//! Ed25519 signature made with the project's release key (kept as a GitHub
//! Actions secret). An update is installed only if
//! 1. the signature over `SHA256SUMS.txt` verifies with the public key built
//!    into this program, and
//! 2. the downloaded file's SHA-256 matches the signed list.
//!
//! Installation per platform:
//! * **Windows** — the Inno Setup installer is run silently. Updates are
//!   normally applied by a daily scheduled task running as SYSTEM (created
//!   by the installer), so no administrator prompt appears. That task waits
//!   for the installer and puts the previous program back if it fails.
//! * **macOS** — the app bundle is replaced in place and the input method is
//!   re-installed; a per-user LaunchAgent runs the daily check.
//! * **Linux** — the matching .deb/.rpm is installed by a daily systemd
//!   timer running as root (installed with the package).

#![allow(dead_code)]

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use avro_shared::{GITHUB_REPO, VERSION};
use base64::Engine as _;
use ed25519_dalek::{Signature, VerifyingKey};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};

/// Public half of the release signing key (Ed25519, base64).
pub const RELEASE_PUBLIC_KEY: &str = "kEkqkiR6gbjCJ8LWKkiE1Nqu8c7mMTsCfID3sA4nwrk=";

/// A release published on GitHub.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Release {
    /// Version without the leading `v`, e.g. `1.2.0`.
    pub version: String,
    /// Release notes (Markdown).
    pub notes: String,
    /// Web page of the release.
    pub page_url: String,
    pub(crate) assets: Vec<Asset>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub(crate) struct Asset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<Asset>,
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

fn agent() -> ureq::Agent {
    static PROVIDER: std::sync::Once = std::sync::Once::new();
    PROVIDER.call_once(|| {
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(600)))
        .timeout_connect(Some(Duration::from_secs(20)))
        .user_agent(format!("AvroKeyboardRevived-updater/{VERSION}"))
        .build()
        .into()
}

fn current_version() -> Version {
    Version::parse(VERSION).unwrap_or_else(|_| Version::new(0, 0, 0))
}

/// Parse a tag like `v1.2.3` into a version.
pub fn parse_tag(tag: &str) -> Option<Version> {
    Version::parse(tag.trim().trim_start_matches(['v', 'V'])).ok()
}

/// `latest.json`, attached to every release. It is fetched through
/// github.com's normal download links, which (unlike the GitHub API) have no
/// 60-requests-per-hour limit per IP address — important where many people
/// share one public IP address (mobile and home internet behind CGNAT).
#[derive(Debug, Deserialize)]
struct Manifest {
    version: String,
    #[serde(default)]
    notes: String,
    page_url: String,
    #[serde(default)]
    assets: Vec<Asset>,
}

fn decide(
    version: &str,
    notes: String,
    page_url: String,
    assets: Vec<Asset>,
) -> Result<Check, String> {
    let Some(v) = parse_tag(version) else {
        return Err(format!("release {version} is not a version number"));
    };
    if v <= current_version() {
        return Ok(Check::UpToDate);
    }
    Ok(Check::Available(Release {
        version: v.to_string(),
        notes,
        page_url,
        assets,
    }))
}

fn check_manifest() -> Result<Check, String> {
    let url = format!("https://github.com/{GITHUB_REPO}/releases/latest/download/latest.json");
    let m: Manifest = agent()
        .get(&url)
        .call()
        .map_err(|e| format!("could not reach GitHub: {e}"))?
        .body_mut()
        .read_json()
        .map_err(|e| format!("unexpected update information: {e}"))?;
    decide(&m.version, m.notes, m.page_url, m.assets)
}

fn check_api() -> Result<Check, String> {
    let url = format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest");
    let mut resp = agent()
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("could not reach GitHub: {e}"))?;
    let rel: GhRelease = resp
        .body_mut()
        .read_json()
        .map_err(|e| format!("unexpected answer from GitHub: {e}"))?;
    if rel.draft || rel.prerelease {
        return Ok(Check::UpToDate);
    }
    decide(
        &rel.tag_name,
        rel.body.unwrap_or_default(),
        rel.html_url,
        rel.assets,
    )
}

/// Check GitHub for a newer version. Blocking (run it off the UI thread).
pub fn check() -> Result<Check, String> {
    clear_downloads();
    match check_manifest() {
        Ok(c) => Ok(c),
        Err(e) => {
            log::info!("latest.json unavailable ({e}); asking the GitHub API");
            check_api()
        }
    }
}

/// Which release file this installation needs.
fn wanted_asset(release: &Release) -> Result<&Asset, String> {
    let v = &release.version;
    let names: Vec<String> = if cfg!(target_os = "windows") {
        // One installer for 32- and 64-bit Windows 7-11 (older releases
        // only had the "-x64-setup" name).
        vec![
            format!("AvroKeyboardRevived-{v}-windows-setup.exe"),
            format!("AvroKeyboardRevived-{v}-windows-x64-setup.exe"),
        ]
    } else if cfg!(target_os = "macos") {
        vec![format!(
            "AvroKeyboardRevived-{v}-macos-universal.app.tar.gz"
        )]
    } else {
        match linux_package_kind() {
            Some(LinuxPkg::Deb) => vec![
                format!("avro-keyboard-revived_{v}-1_amd64.deb"),
                format!("avro-keyboard-revived_{v}_amd64.deb"),
            ],
            Some(LinuxPkg::Rpm) => vec![format!("avro-keyboard-revived-{v}-1.x86_64.rpm")],
            None => vec![],
        }
    };
    names
        .iter()
        .find_map(|n| release.assets.iter().find(|a| &a.name == n))
        .ok_or_else(|| "this release has no file for this computer".to_string())
}

fn download(
    url: &str,
    dest: &Path,
    expected_size: u64,
    progress: &dyn Fn(Progress),
) -> Result<(), String> {
    let mut resp = agent()
        .get(url)
        .call()
        .map_err(|e| format!("download failed: {e}"))?;
    let total = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(expected_size)
        .max(1);
    let mut reader = resp
        .body_mut()
        .with_config()
        .limit(512 * 1024 * 1024)
        .reader();
    let tmp = dest.with_extension("part");
    let mut out =
        fs::File::create(&tmp).map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
    let mut buf = vec![0u8; 64 * 1024];
    let mut done = 0u64;
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("download interrupted: {e}"))?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])
            .map_err(|e| format!("cannot write update: {e}"))?;
        done += n as u64;
        progress((done as f32 / total as f32).min(1.0));
    }
    out.flush().map_err(|e| e.to_string())?;
    drop(out);
    fs::rename(&tmp, dest).map_err(|e| e.to_string())
}

fn fetch_text(url: &str) -> Result<String, String> {
    agent()
        .get(url)
        .call()
        .map_err(|e| format!("download failed: {e}"))?
        .body_mut()
        .read_to_string()
        .map_err(|e| e.to_string())
}

/// Verify `sums` against the base64 signature with the built-in key.
pub fn verify_signature(sums: &str, signature_b64: &str) -> Result<(), String> {
    verify_with_key(RELEASE_PUBLIC_KEY, sums, signature_b64)
}

pub fn verify_with_key(public_b64: &str, sums: &str, signature_b64: &str) -> Result<(), String> {
    let b64 = base64::engine::general_purpose::STANDARD;
    let pk: [u8; 32] = b64
        .decode(public_b64.trim())
        .ok()
        .and_then(|v| v.try_into().ok())
        .ok_or("this build has no valid update key")?;
    let key = VerifyingKey::from_bytes(&pk).map_err(|_| "invalid update key")?;
    let sig: [u8; 64] = b64
        .decode(signature_b64.trim())
        .ok()
        .and_then(|v| v.try_into().ok())
        .ok_or("the update signature is malformed")?;
    key.verify_strict(sums.as_bytes(), &Signature::from_bytes(&sig))
        .map_err(|_| {
            "the update is not signed by Avro Keyboard Revived — refusing to install".to_string()
        })
}

/// SHA-256 listed for `name` in a `sha256sum`-style file.
pub fn expected_hash(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|l| {
        let (hash, file) = l.split_once(char::is_whitespace)?;
        (file.trim().trim_start_matches('*') == name).then(|| hash.trim().to_ascii_lowercase())
    })
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut f = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Download the update for this computer and verify it. Returns the path
/// of the verified file.
pub fn download_verified(
    release: &Release,
    progress: &dyn Fn(Progress),
) -> Result<PathBuf, String> {
    let asset = wanted_asset(release)?;
    let sums_asset = release
        .assets
        .iter()
        .find(|a| a.name == "SHA256SUMS.txt")
        .ok_or("the release has no checksum list")?;
    let sig_asset = release
        .assets
        .iter()
        .find(|a| a.name == "SHA256SUMS.txt.sig")
        .ok_or("the release is not signed — refusing to install")?;
    let sums = fetch_text(&sums_asset.browser_download_url)?;
    let sig = fetch_text(&sig_asset.browser_download_url)?;
    verify_signature(&sums, &sig)?;
    let want =
        expected_hash(&sums, &asset.name).ok_or("the file is missing from the checksum list")?;

    let dir = downloads_dir().ok_or("no place to store the download")?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let dest = dir.join(&asset.name);
    download(&asset.browser_download_url, &dest, asset.size, progress)?;
    let got = sha256_file(&dest)?;
    if got != want {
        let _ = fs::remove_file(&dest);
        return Err("the downloaded file is damaged (checksum mismatch); please try again".into());
    }
    Ok(dest)
}

/// Download, verify and install `release`. Blocking.
pub fn install(release: &Release, progress: &dyn Fn(Progress)) -> Result<Installed, String> {
    let file = download_verified(release, progress)?;
    platform_install(&file)
}

// ---------------------------------------------------------------------------
// System mode: the scheduled task / timer running with admin rights.

static SYSTEM_MODE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_system_mode(on: bool) {
    SYSTEM_MODE.store(on, std::sync::atomic::Ordering::Relaxed);
}

fn is_system_mode() -> bool {
    SYSTEM_MODE.load(std::sync::atomic::Ordering::Relaxed)
}

/// Where downloaded updates are kept.
fn downloads_dir() -> Option<PathBuf> {
    if is_system_mode() {
        Some(system_updates_dir())
    } else {
        avro_shared::paths::updates_dir()
    }
}

/// Delete installers left from earlier updates (each is several megabytes;
/// nothing else ever removes them). Files still in use, like an installer
/// that is running right now, cannot be deleted and are skipped.
fn clear_downloads() {
    let Some(entries) = downloads_dir().and_then(|d| fs::read_dir(d).ok()) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        // Leave files from the last hour: another check may be downloading
        // right now (only Windows has the update lock).
        let recent = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_none_or(|age| age < std::time::Duration::from_secs(3600));
        if path.is_file() && !recent && path.file_name().is_some_and(|n| n != LOCK_FILE) {
            let _ = fs::remove_file(&path);
        }
    }
}

const LOCK_FILE: &str = "update.lock";

/// Held while an automatic update runs (see [`lock`]).
pub struct UpdateLock(#[allow(dead_code)] Option<fs::File>);

/// Only one automatic update at a time: on Windows the daily task and the
/// task after start-up may run together, and two installers at once would
/// fight over the program file. `None` if another update is running.
pub fn lock() -> Option<UpdateLock> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = downloads_dir()?;
        let _ = fs::create_dir_all(&dir);
        // No sharing: a second process cannot open the file until the first
        // one exits (Windows closes it even if the process is killed).
        match fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .share_mode(0)
            .open(dir.join(LOCK_FILE))
        {
            Ok(f) => Some(UpdateLock(Some(f))),
            Err(e) if e.raw_os_error() == Some(32) => None, // ERROR_SHARING_VIOLATION
            // Cannot lock (e.g. no permission): carry on as before.
            Err(_) => Some(UpdateLock(None)),
        }
    }
    #[cfg(not(target_os = "windows"))]
    Some(UpdateLock(None))
}

fn system_updates_dir() -> PathBuf {
    if cfg!(target_os = "windows") {
        // Next to the program in Program Files: writable only by
        // administrators/SYSTEM, so nobody can swap the verified installer
        // before SYSTEM runs it. (%ProgramData% is user-writable here.)
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("updates")))
            .unwrap_or_else(|| PathBuf::from("C:\\Windows\\Temp\\AvroKeyboardRevived"))
    } else {
        PathBuf::from("/var/cache/avro-keyboard-revived")
    }
}

/// Machine-wide "install updates automatically" switch read by the system
/// task (Windows: `%ProgramData%\Avro Keyboard Revived\automatic-updates`,
/// Linux: `/etc/avro-keyboard-revived/automatic-updates`). Missing file =
/// on.
pub fn policy_file() -> Option<PathBuf> {
    if cfg!(target_os = "windows") {
        std::env::var_os("ProgramData").map(|p| {
            PathBuf::from(p)
                .join("Avro Keyboard Revived")
                .join("automatic-updates")
        })
    } else if cfg!(target_os = "linux") {
        Some(PathBuf::from(
            "/etc/avro-keyboard-revived/automatic-updates",
        ))
    } else {
        None
    }
}

pub fn policy_allows_updates() -> bool {
    policy_file()
        .and_then(|p| fs::read_to_string(p).ok())
        .map(|s| {
            !matches!(
                s.trim().to_ascii_lowercase().as_str(),
                "off" | "false" | "no" | "0"
            )
        })
        .unwrap_or(true)
}

/// Turn the machine-wide switch on/off (called when the user changes the
/// setting). On Linux this asks for the administrator password.
pub fn set_policy(on: bool) -> Result<(), String> {
    let Some(path) = policy_file() else {
        return Ok(());
    };
    let value = if on { "on\n" } else { "off\n" };
    if cfg!(target_os = "linux") {
        let status = std::process::Command::new("pkexec")
            .args([
                "/bin/sh",
                "-c",
                &format!(
                    "mkdir -p /etc/avro-keyboard-revived && printf '{}' > {}",
                    value.trim_end(),
                    path.display()
                ),
            ])
            .status()
            .map_err(|e| e.to_string())?;
        return if status.success() {
            Ok(())
        } else {
            Err("not changed (administrator password needed)".into())
        };
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    fs::write(&path, value).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// Platform specific installation.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinuxPkg {
    Deb,
    Rpm,
}

/// How Avro Keyboard Revived was installed on this Linux system.
pub fn linux_package_kind() -> Option<LinuxPkg> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    let ok = |cmd: &str, args: &[&str]| {
        std::process::Command::new(cmd)
            .args(args)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    };
    if ok("dpkg-query", &["-W", "avro-keyboard-revived"]) {
        Some(LinuxPkg::Deb)
    } else if ok("rpm", &["-q", "avro-keyboard-revived"]) {
        Some(LinuxPkg::Rpm)
    } else {
        None
    }
}

/// How long an update may take before the SYSTEM task stops waiting.
#[cfg(target_os = "windows")]
const INSTALLER_TIME_LIMIT: Duration = Duration::from_secs(30 * 60);

#[cfg(target_os = "windows")]
fn platform_install(file: &Path) -> Result<Installed, String> {
    if is_system_mode() {
        install_as_system(file)
    } else {
        start_installer_for_user(file)
    }
}

/// The user clicked "Install" in the settings window. Inno Setup's setup.exe
/// starts as the user and asks for administrator permission itself (so a
/// plain start works; it does not need "run as administrator"). It closes
/// the floating bar and replaces this program after this window has closed;
/// `/RELAUNCH=1` makes it start the bar again, which a silent install would
/// otherwise skip.
///
/// This program is not moved aside here: without administrator rights it
/// cannot be (it lives in Program Files), and a moved program that nobody
/// waits for would be lost if the user cancels the installer.
#[cfg(target_os = "windows")]
fn start_installer_for_user(file: &Path) -> Result<Installed, String> {
    const ARGS: [&str; 6] = [
        "/SILENT",
        "/SUPPRESSMSGBOXES",
        "/NORESTART",
        "/SP-",
        "/UPDATE=1",
        "/RELAUNCH=1",
    ];
    match std::process::Command::new(file).args(ARGS).spawn() {
        Ok(_) => Ok(Installed::InstallerStarted),
        // ERROR_ELEVATION_REQUIRED: an installer that asks for administrator
        // rights in its manifest cannot be started directly; start it the
        // way Explorer does, which shows Windows' prompt.
        Err(e) if e.raw_os_error() == Some(740) => {
            avro_tsf::register::shell_open(&file.to_string_lossy(), &ARGS.join(" "))
                .map(|()| Installed::InstallerStarted)
                .map_err(|e| format!("could not start the installer: {e}"))
        }
        Err(e) => Err(format!("could not start the installer: {e}")),
    }
}

/// The daily SYSTEM task. Nobody is watching, so wait for the installer and
/// make sure the program is still there afterwards: the scheduled tasks and
/// the sign-in entry all start it.
#[cfg(target_os = "windows")]
fn install_as_system(file: &Path) -> Result<Installed, String> {
    let exe = std::env::current_exe().map_err(|e| format!("cannot find this program: {e}"))?;
    let old = exe.with_extension("exe.old");
    // A running .exe cannot be overwritten but it can be renamed: move this
    // program (and the floating bars started from it) aside so the installer
    // can put the new version in place.
    let _ = fs::remove_file(&old);
    let moved = fs::rename(&exe, &old).is_ok();
    let result = run_installer(file);
    if result.is_ok() && exe.exists() {
        let _ = fs::remove_file(file);
        return Ok(Installed::Done);
    }
    // Failed, cancelled or killed: put the previous version back.
    if moved && !exe.exists() {
        match fs::rename(&old, &exe) {
            Ok(()) => log::info!("the update failed; the previous version was put back"),
            Err(e) => log::error!("could not put back {}: {e}", exe.display()),
        }
    }
    Err(match result {
        Err(e) => e,
        Ok(()) => "the installer finished but the program is missing".into(),
    })
}

/// Run the installer silently and wait for it.
#[cfg(target_os = "windows")]
fn run_installer(file: &Path) -> Result<(), String> {
    let mut child = std::process::Command::new(file)
        .args([
            "/VERYSILENT",
            "/SUPPRESSMSGBOXES",
            "/NORESTART",
            "/SP-",
            "/UPDATE=1",
        ])
        .spawn()
        .map_err(|e| format!("could not start the installer: {e}"))?;
    let started = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => return Err(format!("the installer failed ({status})")),
            Ok(None) if started.elapsed() > INSTALLER_TIME_LIMIT => {
                let _ = child.kill();
                return Err("the installer did not finish in time".into());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(500)),
            Err(e) => return Err(format!("lost track of the installer: {e}")),
        }
    }
}

/// Remove the copy left behind by a previous update (see
/// `install_as_system`), but only when the program itself is in place: if
/// an update was cut short, that copy may be the only one left.
#[cfg(target_os = "windows")]
pub fn cleanup_previous_update() {
    if let Ok(exe) = std::env::current_exe()
        && exe.is_file()
    {
        let _ = fs::remove_file(exe.with_extension("exe.old"));
    }
}

#[cfg(target_os = "macos")]
fn platform_install(file: &Path) -> Result<Installed, String> {
    use std::process::Command;
    // .../Avro Keyboard Revived.app/Contents/MacOS/AvroKeyboardRevived
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let bundle = exe
        .ancestors()
        .find(|p| p.extension().is_some_and(|e| e == "app"))
        .ok_or("cannot find the application bundle")?
        .to_path_buf();
    let staging = file.with_extension("staging");
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging).map_err(|e| e.to_string())?;
    let st = Command::new("/usr/bin/tar")
        .arg("-xzf")
        .arg(file)
        .arg("-C")
        .arg(&staging)
        .status()
        .map_err(|e| e.to_string())?;
    if !st.success() {
        return Err("could not unpack the update".into());
    }
    let new_app = fs::read_dir(&staging)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|e| e == "app"))
        .ok_or("the update does not contain the app")?;
    let backup = bundle.with_extension("app.old");
    let _ = fs::remove_dir_all(&backup);
    if fs::rename(&bundle, &backup).is_err() {
        let _ = Command::new("/usr/bin/open").arg(&staging).status();
        return Ok(Installed::NeedsUserAction(
            "The new version was downloaded. Drag “Avro Keyboard Revived” into Applications to finish.".into(),
        ));
    }
    if let Err(e) = fs::rename(&new_app, &bundle) {
        let _ = fs::rename(&backup, &bundle);
        return Err(format!("could not replace the app: {e}"));
    }
    let _ = fs::remove_dir_all(&backup);
    let _ = fs::remove_dir_all(&staging);
    let _ = Command::new("/usr/bin/xattr")
        .args(["-dr", "com.apple.quarantine"])
        .arg(&bundle)
        .status();
    // Update the input method copy in ~/Library/Input Methods and restart it.
    let im = bundle.join("Contents/Resources/AvroRevivedInput.app/Contents/MacOS/AvroRevivedInput");
    let _ = Command::new(im).arg("--install").status();
    let _ = Command::new("/usr/bin/pkill")
        .args(["-x", "AvroRevivedInput"])
        .status();
    Ok(Installed::Done)
}

#[cfg(target_os = "linux")]
fn platform_install(file: &Path) -> Result<Installed, String> {
    use std::process::Command;
    let is_deb = file.extension().is_some_and(|e| e == "deb");
    let root = rustix_is_root();
    let mut cmd = if root {
        Command::new(if is_deb { "dpkg" } else { "rpm" })
    } else {
        Command::new("pkexec")
    };
    if !root {
        cmd.arg(if is_deb { "dpkg" } else { "rpm" });
    }
    if is_deb {
        cmd.arg("-i");
    } else {
        cmd.args(["-U", "--replacepkgs"]);
    }
    let status = cmd
        .arg(file)
        .status()
        .map_err(|e| format!("could not run the package installer: {e}"))?;
    if !status.success() {
        return Err("the package could not be installed".into());
    }
    // Restart the input method engine; IBus starts the new one on demand.
    let _ = Command::new("pkill")
        .args(["-f", "ibus-engine-avro-revived"])
        .status();
    Ok(Installed::Done)
}

#[cfg(target_os = "linux")]
fn rustix_is_root() -> bool {
    std::process::Command::new("id")
        .arg("-u")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "0")
        .unwrap_or(false)
}

#[cfg(not(target_os = "windows"))]
pub fn cleanup_previous_update() {}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
fn platform_install(_file: &Path) -> Result<Installed, String> {
    Err("automatic installation is not supported on this system".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    #[test]
    fn tags() {
        assert_eq!(parse_tag("v1.2.3"), Some(Version::new(1, 2, 3)));
        assert_eq!(parse_tag("1.0.0"), Some(Version::new(1, 0, 0)));
        assert!(parse_tag("nightly").is_none());
    }

    #[test]
    fn manifest_parses() {
        let json = r#"{"version":"9.9.9","notes":"n","page_url":"https://x","assets":[{"name":"a","browser_download_url":"https://x/a","size":3}]}"#;
        let m: Manifest = serde_json::from_str(json).unwrap();
        match decide(&m.version, m.notes, m.page_url, m.assets).unwrap() {
            Check::Available(r) => assert_eq!((r.version.as_str(), r.assets.len()), ("9.9.9", 1)),
            Check::UpToDate => panic!("9.9.9 must be newer"),
        }
        assert_eq!(
            decide("v0.0.1", String::new(), String::new(), Vec::new()).unwrap(),
            Check::UpToDate
        );
    }

    #[test]
    fn checksum_lookup() {
        let sums = "abc123  file-a.exe\nDEF456 *file-b.deb\n";
        assert_eq!(expected_hash(sums, "file-a.exe").as_deref(), Some("abc123"));
        assert_eq!(expected_hash(sums, "file-b.deb").as_deref(), Some("def456"));
        assert!(expected_hash(sums, "nope").is_none());
    }

    #[test]
    fn signature_verification() {
        let b64 = base64::engine::general_purpose::STANDARD;
        let sk = SigningKey::from_bytes(&[7u8; 32]);
        let pk = b64.encode(sk.verifying_key().to_bytes());
        let msg = "abc  file\n";
        let sig = b64.encode(sk.sign(msg.as_bytes()).to_bytes());
        assert!(verify_with_key(&pk, msg, &sig).is_ok());
        assert!(verify_with_key(&pk, "tampered", &sig).is_err());
    }
}

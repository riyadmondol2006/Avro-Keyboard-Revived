//! Minimal file logger (no extra dependencies). Logs go to
//! `<data dir>/logs/<component>.log`, capped at ~512 KB (the old log is
//! kept as `.old`). Users can attach these files to bug reports.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use log::{LevelFilter, Log, Metadata, Record};

const MAX_SIZE: u64 = 512 * 1024;

struct FileLogger {
    path: Mutex<Option<PathBuf>>,
    stderr: bool,
}

impl Log for FileLogger {
    fn enabled(&self, _: &Metadata) -> bool {
        true
    }

    fn log(&self, record: &Record) {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let line = format!(
            "{secs} {:<5} {}: {}\n",
            record.level(),
            record.target(),
            record.args()
        );
        if self.stderr {
            eprint!("{line}");
        }
        let guard = self.path.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(path) = guard.as_ref() {
            if fs::metadata(path)
                .map(|m| m.len() > MAX_SIZE)
                .unwrap_or(false)
            {
                let _ = fs::rename(path, path.with_extension("log.old"));
            }
            if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
                let _ = f.write_all(line.as_bytes());
            }
        }
    }

    fn flush(&self) {}
}

/// Initialise logging for `component` (e.g. `ibus-engine`, `settings`).
/// Safe to call more than once.
pub fn init(component: &str) {
    let path = crate::paths::log_dir().and_then(|d| {
        fs::create_dir_all(&d).ok()?;
        Some(d.join(format!("{component}.log")))
    });
    let stderr = std::env::var_os("AVRO_REVIVED_LOG_STDERR").is_some();
    let logger = Box::new(FileLogger {
        path: Mutex::new(path),
        stderr,
    });
    if log::set_boxed_logger(logger).is_ok() {
        let level = if std::env::var_os("AVRO_REVIVED_DEBUG").is_some() {
            LevelFilter::Debug
        } else {
            LevelFilter::Info
        };
        log::set_max_level(level);
    }
}

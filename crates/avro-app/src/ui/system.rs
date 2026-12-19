//! Helpers that touch the outside world: running blocking work on a
//! background thread, and opening files or web pages in the default program.

use std::future::Future;
use std::panic::AssertUnwindSafe;
use std::path::Path;
use std::process::{Command, Stdio};

use iced::futures::channel::oneshot;

/// Run blocking `work` on its own thread; the future resolves with its
/// result. A panic in `work` becomes an error instead of a silent hang.
pub fn background<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> impl Future<Output = Result<T, String>> {
    let (tx, rx) = oneshot::channel();
    let spawned = std::thread::Builder::new()
        .name("avro-settings-worker".into())
        .spawn(move || {
            let result = std::panic::catch_unwind(AssertUnwindSafe(work))
                .unwrap_or_else(|_| Err("internal error (the background task crashed)".into()));
            let _ = tx.send(result);
        });
    async move {
        if let Err(e) = spawned {
            return Err(format!("could not start a background task: {e}"));
        }
        rx.await
            .unwrap_or_else(|_| Err("internal error (the background task stopped)".into()))
    }
}

type Job = Box<dyn FnOnce() + Send>;

/// One background thread that runs file jobs (saving the configuration,
/// the word list, ...) strictly in the order they were sent, so a quick
/// series of changes can never be written out of order.
pub struct Worker {
    tx: std::sync::mpsc::Sender<Job>,
}

impl Worker {
    pub fn new() -> Self {
        let (tx, rx) = std::sync::mpsc::channel::<Job>();
        let spawned = std::thread::Builder::new()
            .name("avro-settings-io".into())
            .spawn(move || {
                while let Ok(job) = rx.recv() {
                    job();
                }
            });
        if let Err(e) = spawned {
            log::error!("could not start the file worker: {e}");
        }
        Self { tx }
    }

    /// Queue `work`; the future resolves with its result. The future does
    /// not borrow the worker, so it can be handed to an iced `Task`.
    pub fn run<T, F>(&self, work: F) -> impl Future<Output = Result<T, String>> + use<T, F>
    where
        T: Send + 'static,
        F: FnOnce() -> Result<T, String> + Send + 'static,
    {
        let (tx, rx) = oneshot::channel();
        let job: Job = Box::new(move || {
            let result = std::panic::catch_unwind(AssertUnwindSafe(work))
                .unwrap_or_else(|_| Err("internal error (the file task crashed)".into()));
            let _ = tx.send(result);
        });
        let sent = self.tx.send(job).is_ok();
        async move {
            if !sent {
                return Err("internal error (the file worker is not running)".into());
            }
            rx.await
                .unwrap_or_else(|_| Err("internal error (the file task stopped)".into()))
        }
    }
}

/// Open a file, folder or web address with the default program
/// (`xdg-open` on Linux, `open` on macOS, `start` on Windows).
pub fn open(target: &str) -> Result<(), String> {
    let mut cmd = open_command(target);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("could not open {target}: {e}"))?;
    // Reap the helper process when it exits.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(target_os = "windows")]
fn open_command(target: &str) -> Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut cmd = Command::new("cmd");
    // The empty "" is the window title `start` expects before the target.
    cmd.args(["/C", "start", "", target])
        .creation_flags(CREATE_NO_WINDOW);
    cmd
}

#[cfg(target_os = "macos")]
fn open_command(target: &str) -> Command {
    let mut cmd = Command::new("open");
    cmd.arg(target);
    cmd
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn open_command(target: &str) -> Command {
    let mut cmd = Command::new("xdg-open");
    cmd.arg(target);
    cmd
}

pub fn open_path(path: &Path) -> Result<(), String> {
    open(&path.to_string_lossy())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_returns_result_and_survives_panics() {
        let ok = iced::futures::executor::block_on(background(|| Ok(41 + 1)));
        assert_eq!(ok, Ok(42));
        let err: Result<(), String> =
            iced::futures::executor::block_on(background(|| panic!("boom")));
        assert!(err.is_err());
    }

    #[test]
    fn worker_runs_jobs_in_order() {
        let worker = Worker::new();
        let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let futures: Vec<_> = (0..20)
            .map(|i| {
                let log = log.clone();
                worker.run(move || {
                    log.lock().unwrap().push(i);
                    Ok(i)
                })
            })
            .collect();
        for (i, f) in futures.into_iter().enumerate() {
            assert_eq!(iced::futures::executor::block_on(f), Ok(i));
        }
        assert_eq!(*log.lock().unwrap(), (0..20).collect::<Vec<_>>());
    }
}

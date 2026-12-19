//! A TSF edit session that runs a Rust closure with the edit cookie.

use std::cell::RefCell;

use windows::Win32::UI::TextServices::{
    ITfContext, ITfEditSession, ITfEditSession_Impl, TF_CONTEXT_EDIT_CONTEXT_FLAGS, TF_ES_SYNC,
};
use windows_core::{ComObject, HRESULT, implement};

use crate::util::guard;

type Job = Box<dyn FnOnce(u32) -> windows_core::Result<()>>;

#[implement(ITfEditSession, Agile = false)]
struct EditSession {
    job: RefCell<Option<Job>>,
}

impl ITfEditSession_Impl for EditSession_Impl {
    fn DoEditSession(&self, ec: u32) -> windows_core::Result<()> {
        guard("DoEditSession", || {
            let job = self.job.borrow_mut().take();
            match job {
                Some(f) => f(ec),
                None => Ok(()),
            }
        })
    }
}

/// Ask `context` for an edit session and run `job` in it. Returns the
/// session's own result (`phrSession`).
///
/// A synchronous request (made while handling a key) can be refused, for
/// example with `TF_E_SYNCHRONOUS` while the application holds a lock. The
/// job has then not run, but the engine has already used the key: the word
/// would be lost. So the same job (with its text) is queued again as an
/// asynchronous session, which the application runs as soon as it can,
/// in order with any later sessions.
pub fn request(
    context: &ITfContext,
    client_id: u32,
    flags: TF_CONTEXT_EDIT_CONTEXT_FLAGS,
    job: impl FnOnce(u32) -> windows_core::Result<()> + 'static,
) -> windows_core::Result<HRESULT> {
    let session = ComObject::new(EditSession {
        job: RefCell::new(Some(Box::new(job))),
    });
    let iface: ITfEditSession = session.to_interface();
    let first = unsafe { context.RequestEditSession(client_id, &iface, flags) };
    let ran = session.job.borrow().is_none();
    if ran || !flags.contains(TF_ES_SYNC) {
        return first;
    }
    log::debug!("synchronous edit session refused ({first:?}); queueing it");
    let queued = TF_CONTEXT_EDIT_CONTEXT_FLAGS(flags.0 & !TF_ES_SYNC.0);
    unsafe { context.RequestEditSession(client_id, &iface, queued) }
}

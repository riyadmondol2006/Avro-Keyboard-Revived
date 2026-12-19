//! A TSF edit session that runs a Rust closure with the edit cookie.

use std::cell::RefCell;

use windows::Win32::UI::TextServices::{
    ITfContext, ITfEditSession, ITfEditSession_Impl, TF_CONTEXT_EDIT_CONTEXT_FLAGS,
};
use windows_core::{HRESULT, implement};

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

/// Ask `context` for an edit session and run `job` in it.
/// Returns the session's own result when it ran synchronously.
pub fn request(
    context: &ITfContext,
    client_id: u32,
    flags: TF_CONTEXT_EDIT_CONTEXT_FLAGS,
    job: impl FnOnce(u32) -> windows_core::Result<()> + 'static,
) -> windows_core::Result<HRESULT> {
    let session: ITfEditSession = EditSession {
        job: RefCell::new(Some(Box::new(job))),
    }
    .into();
    unsafe { context.RequestEditSession(client_id, &session, flags) }
}

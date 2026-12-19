//! Small helpers.

use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::thread::LocalKey;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{E_FAIL, LRESULT};
use windows::Win32::System::Variant::{VARIANT, VT_I4};

/// Encode a Rust string as a UTF-16 slice (no terminator).
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// Encode with a NUL terminator.
pub fn wide_z(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Run `f`, turning a Rust panic into `E_FAIL`: a panic must never unwind
/// into the application that loaded us.
pub fn guard<T>(
    what: &str,
    f: impl FnOnce() -> windows_core::Result<T>,
) -> windows_core::Result<T> {
    catch_panic(what, f).unwrap_or_else(|| Err(E_FAIL.into()))
}

/// [`guard`] for window procedures: a panic in an `extern "system"`
/// function would abort the whole program the window lives in.
pub fn guard_proc(what: &str, f: impl FnOnce() -> LRESULT) -> LRESULT {
    catch_panic(what, f).unwrap_or_default()
}

/// Run `f`; on a panic, log it and return `None`.
fn catch_panic<T>(what: &str, f: impl FnOnce() -> T) -> Option<T> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(r) => Some(r),
        Err(e) => {
            let msg = e
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| e.downcast_ref::<String>().cloned())
                .unwrap_or_default();
            log::error!("panic in {what}: {msg}");
            None
        }
    }
}

/// Keeps a message that could repeat on every key press from filling the
/// log: at most one every half minute, with a count of the ones left out.
pub struct LogLimit {
    last: Cell<Option<Instant>>,
    skipped: Cell<u32>,
}

impl LogLimit {
    pub const fn new() -> Self {
        Self {
            last: Cell::new(None),
            skipped: Cell::new(0),
        }
    }
}

/// Log a warning unless `limit` logged one in the last 30 seconds.
pub fn warn_limited(limit: &'static LocalKey<LogLimit>, msg: std::fmt::Arguments<'_>) {
    let skipped = limit.with(|l| {
        let now = Instant::now();
        if l.last
            .get()
            .is_some_and(|t| now.duration_since(t) < Duration::from_secs(30))
        {
            l.skipped.set(l.skipped.get().saturating_add(1));
            None
        } else {
            l.last.set(Some(now));
            Some(l.skipped.replace(0))
        }
    });
    match skipped {
        Some(0) => log::warn!("{msg}"),
        Some(n) => log::warn!("{msg} (and {n} more since the last report)"),
        None => {}
    }
}

/// A `VT_I4` VARIANT (compartment values).
pub fn variant_i4(v: i32) -> VARIANT {
    let mut var = VARIANT::default();
    unsafe {
        let inner = &mut *var.Anonymous.Anonymous;
        inner.vt = VT_I4;
        inner.Anonymous.lVal = v;
    }
    var
}

/// The value of a `VT_I4` VARIANT; `None` for any other (or empty) value.
pub fn variant_as_i4(v: &VARIANT) -> Option<i32> {
    unsafe {
        let inner = &*v.Anonymous.Anonymous;
        (inner.vt == VT_I4).then_some(inner.Anonymous.lVal)
    }
}

/// `CoTaskMemFree` from ole32.dll, looked up at run time.
///
/// The `windows` crate declares it in combase.dll, which Windows 7 does not
/// have (a call there would end the program being typed in). A static
/// import from ole32.dll is not enough: the linker merges both declarations
/// of the same name and keeps combase's. ole32.dll is already loaded in
/// every program that uses text services.
pub unsafe fn co_task_mem_free(p: *const core::ffi::c_void) {
    use std::sync::OnceLock;
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    type FreeFn = unsafe extern "system" fn(*const core::ffi::c_void);
    static FREE: OnceLock<Option<FreeFn>> = OnceLock::new();
    let free = *FREE.get_or_init(|| unsafe {
        let ole32 = LoadLibraryW(windows_core::w!("ole32.dll")).ok()?;
        let f = GetProcAddress(ole32, windows_core::s!("CoTaskMemFree"))?;
        Some(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            FreeFn,
        >(f))
    });
    if let Some(free) = free
        && !p.is_null()
    {
        unsafe { free(p) }
    }
}

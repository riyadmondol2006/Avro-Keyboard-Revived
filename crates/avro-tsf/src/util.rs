//! Small helpers.

use std::panic::{AssertUnwindSafe, catch_unwind};

use windows::Win32::Foundation::E_FAIL;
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
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(r) => r,
        Err(e) => {
            let msg = e
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| e.downcast_ref::<String>().cloned())
                .unwrap_or_default();
            log::error!("panic in {what}: {msg}");
            Err(E_FAIL.into())
        }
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

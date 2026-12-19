//! The local date, for the engine's date suggestions
//! ([`avro_core::Engine::set_today`]).

/// Today's date `(year, month 1-12, day)` in the local time zone, or
/// `None` if the system cannot tell.
#[cfg(unix)]
pub fn local_today() -> Option<(i32, u32, u32)> {
    // SAFETY: `time` accepts a null pointer; `localtime_r` gets valid
    // pointers to a time value and to a `tm` it fills in.
    let tm = unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&now, &mut tm).is_null() {
            return None;
        }
        tm
    };
    Some((
        tm.tm_year.checked_add(1900)?,
        u32::try_from(tm.tm_mon + 1).ok()?,
        u32::try_from(tm.tm_mday).ok()?,
    ))
}

/// Today's date `(year, month 1-12, day)` in the local time zone.
#[cfg(windows)]
pub fn local_today() -> Option<(i32, u32, u32)> {
    #[repr(C)]
    #[derive(Default)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLocalTime(time: *mut SystemTime);
    }
    let mut st = SystemTime::default();
    // SAFETY: GetLocalTime fills in the SYSTEMTIME it is given.
    unsafe { GetLocalTime(&mut st) };
    Some((i32::from(st.year), u32::from(st.month), u32::from(st.day)))
}

#[cfg(not(any(unix, windows)))]
pub fn local_today() -> Option<(i32, u32, u32)> {
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn today_is_a_real_date() {
        let (y, m, d) = super::local_today().expect("local date");
        assert!(y >= 2024, "{y}");
        assert!((1..=12).contains(&m));
        assert!((1..=31).contains(&d));
    }
}

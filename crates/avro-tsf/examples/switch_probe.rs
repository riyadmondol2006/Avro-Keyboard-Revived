//! Diagnostic for CI: which way of switching another program's keyboard to
//! the Avro keyboard actually works on this Windows? Prints one line per
//! method; never fails. Prerequisite: the DLL is registered.

#[cfg(not(windows))]
fn main() {
    eprintln!("Windows only");
}

#[cfg(windows)]
fn main() {
    win::run();
}

#[cfg(windows)]
mod win {
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    use avro_tsf::guids::*;
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    use windows::Win32::UI::TextServices::*;
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows_core::{BOOL, PCWSTR, w};

    const SPI_GETTHREADLOCALINPUTSETTINGS: u32 = 0x104E;
    const SPI_SETTHREADLOCALINPUTSETTINGS: u32 = 0x104F;
    const BN_BD_OVER_US: isize = 0x0409_0845;

    fn hkl_of(hwnd: HWND) -> u32 {
        unsafe {
            let tid = GetWindowThreadProcessId(hwnd, None);
            GetKeyboardLayout(tid).0 as usize as u32
        }
    }

    fn thread_local_input() -> Option<bool> {
        let mut v = BOOL(0);
        unsafe {
            SystemParametersInfoW(
                SYSTEM_PARAMETERS_INFO_ACTION(SPI_GETTHREADLOCALINPUTSETTINGS),
                0,
                Some(&mut v as *mut BOOL as *mut _),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
            .ok()?;
        }
        Some(v.as_bool())
    }

    fn set_thread_local_input(on: bool) {
        unsafe {
            let r = SystemParametersInfoW(
                SYSTEM_PARAMETERS_INFO_ACTION(SPI_SETTHREADLOCALINPUTSETTINGS),
                0,
                Some(on as usize as *mut _),
                SPIF_SENDCHANGE,
            );
            println!("set per-window keyboards = {on}: {r:?}");
        }
    }

    fn notepad() -> Option<(std::process::Child, HWND)> {
        let child = std::process::Command::new("notepad.exe").spawn().ok()?;
        let start = Instant::now();
        loop {
            if let Ok(h) = unsafe { FindWindowW(w!("Notepad"), PCWSTR::null()) }
                && !h.0.is_null()
            {
                sleep(Duration::from_millis(800));
                unsafe {
                    let _ = SetForegroundWindow(h);
                }
                sleep(Duration::from_millis(500));
                return Some((child, h));
            }
            if start.elapsed() > Duration::from_secs(20) {
                return None;
            }
            sleep(Duration::from_millis(200));
        }
    }

    fn focus_child(main: HWND) -> HWND {
        unsafe {
            let tid = GetWindowThreadProcessId(main, None);
            let mut gti = GUITHREADINFO {
                cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
                ..Default::default()
            };
            if GetGUIThreadInfo(tid, &mut gti).is_ok() && !gti.hwndFocus.0.is_null() {
                gti.hwndFocus
            } else {
                main
            }
        }
    }

    fn post(hwnd: HWND, wparam: usize, hkl: isize) {
        unsafe {
            let _ = PostMessageW(
                Some(hwnd),
                WM_INPUTLANGCHANGEREQUEST,
                WPARAM(wparam),
                LPARAM(hkl),
            );
        }
    }

    fn session_switch() -> String {
        unsafe {
            match CoCreateInstance::<_, ITfInputProcessorProfileMgr>(
                &CLSID_TF_InputProcessorProfiles,
                None,
                CLSCTX_INPROC_SERVER,
            ) {
                Ok(mgr) => format!(
                    "{:?}",
                    mgr.ActivateProfile(
                        TF_PROFILETYPE_INPUTPROCESSOR,
                        LANGID_BN_BD,
                        &CLSID_TEXT_SERVICE,
                        &PROFILE_BN_BD,
                        HKL::default(),
                        TF_IPPMF_FORSESSION | TF_IPPMF_ENABLEPROFILE,
                    )
                ),
                Err(e) => format!("{e}"),
            }
        }
    }

    fn try_method(name: &str, method: impl Fn(HWND) -> String) {
        let Some((mut child, main)) = notepad() else {
            println!("{name}: notepad did not start");
            return;
        };
        post(main, 0, 0x0409_0409);
        sleep(Duration::from_millis(800));
        let before = hkl_of(main);
        let note = method(main);
        sleep(Duration::from_millis(1500));
        let after = hkl_of(main);
        println!(
            "{name}: before {before:08x}, after {after:08x} -> {} ({note})",
            if after & 0xffff == 0x0845 {
                "WORKS"
            } else {
                "no"
            }
        );
        let _ = child.kill();
        sleep(Duration::from_millis(500));
    }

    pub fn run() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let _ = avro_tsf::register::enable_for_current_user();
        let original = thread_local_input();
        println!("per-window keyboards (thread-local input): {original:?}");
        let mut list = [HKL::default(); 16];
        let n = unsafe { GetKeyboardLayoutList(Some(&mut list)) }.max(0) as usize;
        println!(
            "keyboards: {}",
            list[..n]
                .iter()
                .map(|h| format!("{:08x}", h.0 as usize as u32))
                .collect::<Vec<_>>()
                .join(" ")
        );

        for global in [false, true] {
            if global {
                set_thread_local_input(false);
                println!("per-window keyboards now: {:?}", thread_local_input());
            }
            let tag = if global { "global" } else { "default" };
            try_method(&format!("[{tag}] session switch"), |_| session_switch());
            try_method(&format!("[{tag}] post to window"), |h| {
                post(h, 0, BN_BD_OVER_US);
                String::new()
            });
            try_method(&format!("[{tag}] post to focused child"), |h| {
                post(focus_child(h), 0, BN_BD_OVER_US);
                String::new()
            });
            try_method(&format!("[{tag}] post 'next language'"), |h| {
                let mut seen = Vec::new();
                for _ in 0..4 {
                    post(h, 2, 0); // INPUTLANGCHANGE_FORWARD
                    sleep(Duration::from_millis(500));
                    let k = hkl_of(h);
                    seen.push(format!("{k:08x}"));
                    if k & 0xffff == 0x0845 {
                        break;
                    }
                }
                seen.join(",")
            });
            try_method(&format!("[{tag}] session switch + post"), |h| {
                let r = session_switch();
                post(h, 0, BN_BD_OVER_US);
                r
            });
        }
        if let Some(v) = original {
            set_thread_local_input(v);
        }
    }
}

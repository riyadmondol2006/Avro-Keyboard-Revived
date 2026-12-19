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

    fn session_switch(lang: u16, profile: &windows_core::GUID, extra: u32) -> String {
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
                        lang,
                        &CLSID_TEXT_SERVICE,
                        profile,
                        HKL::default(),
                        TF_IPPMF_FORSESSION | TF_IPPMF_ENABLEPROFILE | extra,
                    )
                ),
                Err(e) => format!("{e}"),
            }
        }
    }

    /// `InstallLayoutOrTip` from input.dll (flags 1 = uninstall).
    fn layout_or_tip(spec: &str, flags: u32) -> bool {
        use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
        type F = unsafe extern "system" fn(PCWSTR, u32) -> BOOL;
        unsafe {
            let Ok(lib) = LoadLibraryW(w!("input.dll")) else {
                return false;
            };
            let Some(f) = GetProcAddress(lib, windows_core::s!("InstallLayoutOrTip")) else {
                return false;
            };
            let f: F = std::mem::transmute::<unsafe extern "system" fn() -> isize, F>(f);
            let wide: Vec<u16> = spec.encode_utf16().chain(Some(0)).collect();
            f(PCWSTR(wide.as_ptr()), flags).as_bool()
        }
    }

    fn alt_shift() {
        let key = |vk: VIRTUAL_KEY, up: bool| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: unsafe { MapVirtualKeyW(vk.0 as u32, MAPVK_VK_TO_VSC) } as u16,
                    dwFlags: if up {
                        KEYEVENTF_KEYUP
                    } else {
                        KEYBD_EVENT_FLAGS(0)
                    },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        let keys = [
            key(VK_LMENU, false),
            key(VK_LSHIFT, false),
            key(VK_LSHIFT, true),
            key(VK_LMENU, true),
        ];
        unsafe {
            SendInput(&keys, std::mem::size_of::<INPUT>() as i32);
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
            if after >> 16 == 0x0409 && matches!(after & 0xffff, 0x0845 | 0x0445) {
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

        let methods = |tag: &str| {
            try_method(&format!("[{tag}] session switch bn-BD"), |_| {
                session_switch(LANGID_BN_BD, &PROFILE_BN_BD, 0)
            });
            try_method(
                &format!("[{tag}] session switch bn-BD, any language"),
                |_| {
                    session_switch(
                        LANGID_BN_BD,
                        &PROFILE_BN_BD,
                        TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE,
                    )
                },
            );
            try_method(&format!("[{tag}] session switch bn-IN"), |_| {
                session_switch(LANGID_BN_IN, &PROFILE_BN_IN, 0)
            });
            try_method(&format!("[{tag}] post 04090845"), |h| {
                post(h, 0, BN_BD_OVER_US);
                String::new()
            });
            try_method(&format!("[{tag}] post 04090445"), |h| {
                post(h, 0, 0x0409_0445);
                String::new()
            });
            try_method(&format!("[{tag}] left Alt+Shift"), |h| {
                let mut seen = Vec::new();
                for _ in 0..6 {
                    alt_shift();
                    sleep(Duration::from_millis(600));
                    let k = hkl_of(h);
                    seen.push(format!("{k:08x}"));
                    if k == 0x0409_0845 {
                        break;
                    }
                }
                seen.join(",")
            });
            try_method(&format!("[{tag}] post 'next language'"), |h| {
                let mut seen = Vec::new();
                for _ in 0..6 {
                    post(h, 2, 0); // INPUTLANGCHANGE_FORWARD
                    sleep(Duration::from_millis(500));
                    let k = hkl_of(h);
                    seen.push(format!("{k:08x}"));
                    if k >> 16 == 0x0409 && matches!(k & 0xffff, 0x0845 | 0x0445) {
                        break;
                    }
                }
                seen.join(",")
            });
        };
        methods("as found");
        // Is Windows' own Bengali INSCRIPT keyboard in the list what stops
        // the switch? Remove it (only on this test machine) and try again.
        if list[..n].iter().any(|h| h.0 as usize as u32 == 0x0445_0445) {
            let removed = layout_or_tip("0445:00000445", 1);
            println!("removed the INSCRIPT keyboard: {removed}");
            methods("without INSCRIPT");
            // Put it back, so the floating-bar test after this one runs on
            // the machine as it was.
            println!(
                "put the INSCRIPT keyboard back: {}",
                layout_or_tip("0445:00000445", 0)
            );
        }
        if let Some(v) = original {
            set_thread_local_input(v);
        }
    }
}

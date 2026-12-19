//! End-to-end test of the floating bar on a real Windows desktop (CI).
//!
//! Prerequisite: the DLL is registered (`regsvr32 avro_tsf.dll`).
//! With the ordinary English (US) keyboard active, one click on the bar's
//! big button must switch typing in Notepad to Bangla (switching the
//! keyboard too), and a second click back to English — without Notepad
//! losing the keyboard focus. The bar is left running so the caller can
//! measure its memory and CPU use.
//!
//!   e2e_topbar.exe <path to avro-keyboard-revived.exe>

#[cfg(not(windows))]
fn main() {
    eprintln!("Windows only");
}

#[cfg(windows)]
fn main() {
    std::process::exit(win::run());
}

#[cfg(windows)]
mod win {
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    use windows::Win32::UI::TextServices::*;
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows_core::{GUID, PCWSTR, w};

    fn send(input: INPUT) {
        unsafe {
            SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
        }
    }

    fn key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
        INPUT {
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
        }
    }

    fn type_ascii(s: &str) {
        for c in s.chars() {
            let vk = match c {
                'a'..='z' => VIRTUAL_KEY(c.to_ascii_uppercase() as u16),
                ' ' => VK_SPACE,
                _ => continue,
            };
            send(key(vk, false));
            sleep(Duration::from_millis(40));
            send(key(vk, true));
            sleep(Duration::from_millis(60));
        }
    }

    fn mouse(flags: MOUSE_EVENT_FLAGS) -> INPUT {
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: 0,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    fn click_at(x: i32, y: i32) {
        unsafe {
            let _ = SetCursorPos(x, y);
        }
        sleep(Duration::from_millis(150));
        send(mouse(MOUSEEVENTF_LEFTDOWN));
        sleep(Duration::from_millis(60));
        send(mouse(MOUSEEVENTF_LEFTUP));
        sleep(Duration::from_millis(100));
        // Move away so the tooltip does not cover anything.
        unsafe {
            let _ = SetCursorPos(x, y - 200);
        }
    }

    fn find_window(class: PCWSTR, timeout: Duration) -> Option<HWND> {
        let start = Instant::now();
        loop {
            if let Ok(h) = unsafe { FindWindowW(class, PCWSTR::null()) }
                && !h.0.is_null()
            {
                return Some(h);
            }
            if start.elapsed() > timeout {
                return None;
            }
            sleep(Duration::from_millis(200));
        }
    }

    fn find_editor(main: HWND) -> Option<HWND> {
        for class in [w!("Edit"), w!("RichEditD2DPT"), w!("RICHEDIT50W")] {
            if let Ok(h) = unsafe { FindWindowExW(Some(main), None, class, PCWSTR::null()) }
                && !h.0.is_null()
            {
                return Some(h);
            }
        }
        None
    }

    fn read_text(edit: HWND) -> String {
        unsafe {
            let len = SendMessageW(edit, WM_GETTEXTLENGTH, None, None).0 as usize;
            let mut buf = vec![0u16; len + 1];
            let n = SendMessageW(
                edit,
                WM_GETTEXT,
                Some(WPARAM(buf.len())),
                Some(LPARAM(buf.as_mut_ptr() as isize)),
            )
            .0 as usize;
            String::from_utf16_lossy(&buf[..n])
        }
    }

    /// The keyboard id (HKL) of the window's thread: the low half is its
    /// language, the high half the layout underneath.
    fn keyboard_id(hwnd: HWND) -> u32 {
        unsafe {
            let tid = GetWindowThreadProcessId(hwnd, None);
            GetKeyboardLayout(tid).0 as usize as u32
        }
    }

    fn keyboard_language(hwnd: HWND) -> u16 {
        (keyboard_id(hwnd) & 0xffff) as u16
    }

    /// Screen point inside the bar's বাংলা / English button (right of the
    /// square logo).
    fn mode_button(bar: HWND) -> (i32, i32) {
        let mut rc = RECT::default();
        unsafe {
            let _ = GetWindowRect(bar, &mut rc);
        }
        let h = rc.bottom - rc.top;
        println!(
            "bar at ({}, {}), {} x {}",
            rc.left,
            rc.top,
            rc.right - rc.left,
            h
        );
        (rc.left + h + h / 2, rc.top + h / 2)
    }

    pub fn run() -> i32 {
        let Some(exe) = std::env::args().nth(1) else {
            println!("usage: e2e_topbar <avro-keyboard-revived.exe>");
            return 2;
        };
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        if let Err(e) = avro_tsf::register::enable_for_current_user() {
            println!("InstallLayoutOrTip failed: {e}");
        }

        let mut bar_process = match std::process::Command::new(&exe).arg("--topbar").spawn() {
            Ok(c) => c,
            Err(e) => {
                println!("cannot start the floating bar: {e}");
                return 2;
            }
        };
        let Some(bar) = find_window(w!("AvroRevivedTopBar"), Duration::from_secs(20)) else {
            println!("floating bar window not found");
            let _ = bar_process.kill();
            return 1;
        };
        let visible = unsafe { IsWindowVisible(bar).as_bool() };
        println!("floating bar visible: {visible}");

        let mut notepad = match std::process::Command::new("notepad.exe").spawn() {
            Ok(c) => c,
            Err(e) => {
                println!("cannot start notepad: {e}");
                return 2;
            }
        };
        let Some(main) = find_window(w!("Notepad"), Duration::from_secs(20)) else {
            println!("notepad window not found");
            let _ = notepad.kill();
            return 2;
        };
        sleep(Duration::from_secs(1));
        unsafe {
            let _ = SetForegroundWindow(main);
        }
        sleep(Duration::from_secs(1));
        let Some(edit) = find_editor(main) else {
            println!("editor control not found");
            let _ = notepad.kill();
            return 2;
        };

        // Notepad starts with the Avro keyboard (the previous test left it
        // on): switch it to the ordinary English (US) keyboard.
        let english = HKL(0x0409_0409 as _);
        unsafe {
            if let Ok(mgr) = CoCreateInstance::<_, ITfInputProcessorProfileMgr>(
                &CLSID_TF_InputProcessorProfiles,
                None,
                CLSCTX_INPROC_SERVER,
            ) {
                let r = mgr.ActivateProfile(
                    TF_PROFILETYPE_KEYBOARDLAYOUT,
                    0x0409,
                    &GUID::zeroed(),
                    &GUID::zeroed(),
                    english,
                    TF_IPPMF_FORSESSION,
                );
                println!("English (US) keyboard for the session: {r:?}");
            }
        }
        sleep(Duration::from_millis(800));
        if keyboard_language(main) != 0x0409 {
            unsafe {
                let _ = PostMessageW(
                    Some(main),
                    WM_INPUTLANGCHANGEREQUEST,
                    WPARAM(0),
                    LPARAM(english.0 as isize),
                );
            }
            sleep(Duration::from_millis(800));
        }
        println!("Notepad's keyboard: {:08x}", keyboard_id(main));

        type_ascii("ok ");
        sleep(Duration::from_millis(600));
        let before = read_text(edit);
        println!("English keyboard, typed 'ok ' -> {before:?}");

        // One click: Bangla.
        let (x, y) = mode_button(bar);
        click_at(x, y);
        sleep(Duration::from_secs(2));
        let focus_kept = unsafe { GetForegroundWindow() } == main;
        println!("Notepad still has the focus after the click: {focus_kept}");
        println!(
            "Notepad's keyboard after the click: {:08x}",
            keyboard_id(main)
        );
        type_ascii("ami ");
        sleep(Duration::from_millis(800));
        let bangla = read_text(edit);
        println!("after one click, typed 'ami ' -> {bangla:?}");

        // Second click: English again.
        click_at(x, y);
        sleep(Duration::from_secs(1));
        type_ascii("ok ");
        sleep(Duration::from_millis(800));
        let english = read_text(edit);
        println!("after a second click, typed 'ok ' -> {english:?}");

        let _ = notepad.kill();
        let ok = visible
            && focus_kept
            && before == "ok "
            && bangla == "ok আমি "
            && english == "ok আমি ok ";
        println!(
            "{}",
            if ok {
                "TOP BAR E2E PASSED"
            } else {
                "TOP BAR E2E FAILED"
            }
        );
        if ok { 0 } else { 1 }
    }
}

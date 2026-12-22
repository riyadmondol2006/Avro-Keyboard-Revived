//! End-to-end test of the floating bar on a real Windows desktop (CI).
//!
//! Prerequisite: the DLL is registered (`regsvr32 avro_tsf.dll`).
//! With the ordinary English (US) keyboard active, one click on বাংলা in
//! the bar must switch typing in Notepad to Bangla (switching the keyboard
//! too), and a click on English back, without Notepad losing the keyboard
//! focus. Then the same with the F12 key: from the English (US) keyboard to
//! Bangla, and back. Shift+F12 must switch the old Bijoy output on and off.
//! The bar is left running so the caller can measure its memory and CPU use.
//!
//!   e2e_topbar.exe <path to avro-keyboard-revived.exe> [f12-first]
//!
//! With `f12-first` it only checks F12 in a fresh Notepad where Avro has
//! never been on, and that it was the bar that heard the key. In the full
//! test Avro can still be on in the background on some computers, and then
//! the text service gets the key instead.
//!
//! With `AVRO_E2E_SHOTS=<folder>` it runs `<folder>\\shot.ps1 <name>` (if
//! there is one) at interesting moments, to take pictures of the screen.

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

    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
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

    const PART_BANGLA: usize = 1;
    const PART_ENGLISH: usize = 2;
    const PART_MENU: usize = 5;

    /// Screen point in the middle of a part of the bar.
    fn part(bar: HWND, part: usize) -> (i32, i32) {
        let p =
            unsafe { SendMessageW(bar, avro_tsf::topbar::WM_APP_PART, Some(WPARAM(part)), None) }.0;
        let (x, y) = ((p & 0xffff) as i16 as i32, (p >> 16) as i16 as i32);
        println!("part {part} of the bar is at ({x}, {y})");
        (x, y)
    }

    fn tap(keys: &[VIRTUAL_KEY]) {
        for k in keys {
            send(key(*k, false));
            sleep(Duration::from_millis(40));
        }
        for k in keys.iter().rev() {
            send(key(*k, true));
            sleep(Duration::from_millis(40));
        }
    }

    /// Take a picture of the screen, if the caller asked for pictures.
    fn picture(name: &str) {
        let Ok(dir) = std::env::var("AVRO_E2E_SHOTS") else {
            return;
        };
        let script = format!("{dir}\\shot.ps1");
        let r = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                &script,
                name,
            ])
            .status();
        println!("picture {name}: {r:?}");
    }

    /// How often the bar has turned the Avro keyboard on, from its log.
    fn times_bar_turned_avro_on() -> usize {
        avro_shared::paths::log_dir()
            .and_then(|d| std::fs::read_to_string(d.join("topbar.log")).ok())
            .map_or(0, |log| {
                log.matches("switching to Bangla (the Bangla keyboard is off)")
                    .count()
            })
    }

    /// Make the ordinary English (US) keyboard the active one.
    fn english_keyboard(main: HWND) {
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
    }

    pub fn run() -> i32 {
        let Some(exe) = std::env::args().nth(1) else {
            println!("usage: e2e_topbar <avro-keyboard-revived.exe>");
            return 2;
        };
        let f12_first = std::env::args().nth(2).as_deref() == Some("f12-first");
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
        english_keyboard(main);

        let mut expected = String::new();
        let mut failed = Vec::new();
        // Type `keys` and check that `gives` was added.
        let mut check = |what: &str, keys: &str, gives: &str| {
            type_ascii(keys);
            sleep(Duration::from_millis(800));
            expected += gives;
            let text = read_text(edit);
            println!("{what}: typed {keys:?} -> {text:?}");
            if text != expected {
                failed.push(what.to_string());
                expected = text;
            }
        };
        check("English keyboard", "ok ", "ok ");

        if f12_first {
            sleep(Duration::from_millis(1500));
            let before = times_bar_turned_avro_on();
            tap(&[VK_F12]);
            sleep(Duration::from_secs(2));
            check("F12 where Avro was never on", "ami ", "আমি ");
            let heard = times_bar_turned_avro_on() == before + 1;
            println!("the bar heard the key: {heard}");
            tap(&[VK_F12]);
            sleep(Duration::from_millis(500));
            check("F12 again", "ok ", "ok ");
            let _ = notepad.kill();
            let _ = bar_process.kill();
            println!("failed: {failed:?}");
            let ok = heard && failed.is_empty();
            println!("F12 FIRST {}", if ok { "PASSED" } else { "FAILED" });
            return if ok { 0 } else { 1 };
        }

        // One click: Bangla.
        let (x, y) = part(bar, PART_BANGLA);
        click_at(x, y);
        sleep(Duration::from_secs(2));
        let focus_kept = unsafe { GetForegroundWindow() } == main;
        println!("Notepad still has the focus after the click: {focus_kept}");
        println!(
            "Notepad's keyboard after the click: {:08x}",
            keyboard_id(main)
        );
        check("a click on বাংলা", "ami ", "আমি ");
        // Again: nothing changes.
        click_at(x, y);
        sleep(Duration::from_millis(500));
        check("another click on বাংলা", "ami ", "আমি ");
        picture("bangla");
        type_ascii("ami");
        sleep(Duration::from_millis(800));
        picture("suggestions");
        check("the word with suggestions", " ", "আমি ");

        let (x, y) = part(bar, PART_ENGLISH);
        click_at(x, y);
        sleep(Duration::from_secs(1));
        check("a click on English", "ok ", "ok ");

        // F12 while the English keyboard is active: the bar listens.
        english_keyboard(main);
        sleep(Duration::from_millis(1500));
        picture("english");
        let before = times_bar_turned_avro_on();
        tap(&[VK_F12]);
        sleep(Duration::from_secs(2));
        println!(
            "who heard F12: {}",
            if times_bar_turned_avro_on() > before {
                "the bar"
            } else {
                "the text service (Avro was still on)"
            }
        );
        println!("Notepad's keyboard after F12: {:08x}", keyboard_id(main));
        check("F12 from the English keyboard", "ami ", "আমি ");
        // Now the text service gets the key itself.
        sleep(Duration::from_millis(1500));
        tap(&[VK_F12]);
        sleep(Duration::from_millis(500));
        check("F12 again", "ok ", "ok ");
        tap(&[VK_F12]);
        sleep(Duration::from_millis(500));
        check("F12 once more", "ami ", "আমি ");

        // Shift+F12: old Bijoy text, and back.
        tap(&[VK_SHIFT, VK_F12]);
        sleep(Duration::from_millis(700));
        picture("bijoy");
        check("Shift+F12", "ami ", "Avwg ");
        tap(&[VK_SHIFT, VK_F12]);
        sleep(Duration::from_millis(700));
        check("Shift+F12 again", "ami ", "আমি ");

        let (x, y) = part(bar, PART_MENU);
        click_at(x, y);
        sleep(Duration::from_millis(700));
        picture("menu");
        tap(&[VK_ESCAPE]);

        let _ = notepad.kill();
        println!("failed: {failed:?}");
        let ok = visible && focus_kept && failed.is_empty();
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

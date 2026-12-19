//! End-to-end test of the text service on a real Windows desktop (CI).
//!
//! Prerequisite: the DLL is registered (`regsvr32 avro_tsf.dll`).
//! The test activates "Bangla — Avro Keyboard Revived" for the session,
//! types into Notepad with simulated key presses and reads the text back.
//!
//!   cargo run -p avro-tsf --example e2e_notepad --release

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

    use avro_tsf::guids::*;
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    use windows::Win32::UI::TextServices::*;
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows_core::{PCWSTR, w};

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

    fn press(vk: VIRTUAL_KEY) {
        unsafe {
            SendInput(&[key(vk, false)], std::mem::size_of::<INPUT>() as i32);
            sleep(Duration::from_millis(40));
            SendInput(&[key(vk, true)], std::mem::size_of::<INPUT>() as i32);
            sleep(Duration::from_millis(60));
        }
    }

    fn vk_for(c: char) -> Option<VIRTUAL_KEY> {
        match c {
            'a'..='z' => Some(VIRTUAL_KEY(c.to_ascii_uppercase() as u16)),
            ' ' => Some(VK_SPACE),
            _ => None,
        }
    }

    fn type_ascii(s: &str) {
        for vk in s.chars().filter_map(vk_for) {
            press(vk);
        }
    }

    /// Every key down and up of `s` in one go, with no pause in between: a
    /// fast typist whose keys queue up while the program is still busy.
    fn type_fast(s: &str) {
        let inputs: Vec<INPUT> = s
            .chars()
            .filter_map(vk_for)
            .flat_map(|vk| [key(vk, false), key(vk, true)])
            .collect();
        let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
        if sent as usize != inputs.len() {
            println!("SendInput sent {sent} of {} key events", inputs.len());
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

    pub fn run() -> i32 {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        println!("installed: {}", avro_tsf::register::is_installed());
        if let Err(e) = avro_tsf::register::enable_for_current_user() {
            println!("InstallLayoutOrTip failed: {e}");
        }
        println!(
            "enabled for user: {}",
            avro_tsf::register::is_enabled_for_current_user()
        );

        let mut child = match std::process::Command::new("notepad.exe").spawn() {
            Ok(c) => c,
            Err(e) => {
                println!("cannot start notepad: {e}");
                return 2;
            }
        };
        let start = Instant::now();
        let main = loop {
            let h = unsafe { FindWindowW(w!("Notepad"), PCWSTR::null()) };
            if let Ok(h) = h
                && !h.0.is_null()
            {
                break h;
            }
            if start.elapsed() > Duration::from_secs(20) {
                println!("notepad window not found");
                let _ = child.kill();
                return 2;
            }
            sleep(Duration::from_millis(200));
        };
        sleep(Duration::from_secs(1));
        unsafe {
            let _ = SetForegroundWindow(main);
        }
        sleep(Duration::from_millis(500));

        // Switch the session to our input method.
        unsafe {
            match CoCreateInstance::<_, ITfInputProcessorProfileMgr>(
                &CLSID_TF_InputProcessorProfiles,
                None,
                CLSCTX_INPROC_SERVER,
            ) {
                Ok(mgr) => {
                    let r = mgr.ActivateProfile(
                        TF_PROFILETYPE_INPUTPROCESSOR,
                        LANGID_BN_BD,
                        &CLSID_TEXT_SERVICE,
                        &PROFILE_BN_BD,
                        HKL::default(),
                        TF_IPPMF_FORSESSION | TF_IPPMF_ENABLEPROFILE,
                    );
                    println!("ActivateProfile: {r:?}");
                }
                Err(e) => println!("profile manager unavailable: {e}"),
            }
            let _ = SetForegroundWindow(main);
        }
        sleep(Duration::from_secs(2));

        let Some(edit) = find_editor(main) else {
            println!("editor control not found");
            let _ = child.kill();
            return 2;
        };

        type_ascii("ami bangla ");
        sleep(Duration::from_millis(800));
        let bangla = read_text(edit);
        println!("typed 'ami bangla ' -> {bangla:?}");

        // F12 switches to English.
        press(VK_F12);
        sleep(Duration::from_millis(500));
        type_ascii("ok ");
        sleep(Duration::from_millis(800));
        let all = read_text(edit);
        println!("after F12 + 'ok ' -> {all:?}");

        // Back to Bangla; Enter after a word commits it and makes a new line.
        press(VK_F12);
        sleep(Duration::from_millis(500));
        type_ascii("tumi");
        press(VK_RETURN);
        type_ascii("ki");
        press(VK_SPACE);
        sleep(Duration::from_millis(800));
        let last = read_text(edit);
        println!("after F12 + 'tumi<Enter>ki ' -> {last:?}");

        // Fast typing: the Space after each word must stay between the
        // words, not land after the next word's first letters.
        press(VK_RETURN);
        sleep(Duration::from_millis(300));
        type_fast("ami tumi ki ");
        sleep(Duration::from_millis(1500));
        let fast = read_text(edit);
        println!("after <Enter> + 'ami tumi ki ' typed fast -> {fast:?}");
        let fast_line = fast
            .strip_prefix(last.as_str())
            .map(|t| t.trim_start_matches(['\r', '\n']));

        let _ = child.kill();
        let ok = bangla == "আমি বাংলা "
            && all == "আমি বাংলা ok "
            && last.starts_with("আমি বাংলা ok তুমি")
            && (last.ends_with("\r\nকি ") || last.ends_with("\nকি ") || last.ends_with("\rকি "))
            && fast_line == Some("আমি তুমি কি ");
        println!("{}", if ok { "E2E PASSED" } else { "E2E FAILED" });
        if ok { 0 } else { 1 }
    }
}

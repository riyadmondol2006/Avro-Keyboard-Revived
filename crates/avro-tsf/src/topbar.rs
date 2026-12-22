//! The floating bar (the classic Avro "Top Bar", rebuilt).
//!
//! A small always-on-top bar with one switch, **বাংলা | English**. It shows
//! what typing gives and changes it with one click, even when the Avro
//! keyboard is not the active keyboard yet (it switches to it). A gear opens
//! the menu. The bar can be dragged anywhere and remembers its place; until
//! then it sits at the top of the screen, where the original Avro had it.
//! [`crate::bar_look`] draws it.
//!
//! It runs as its own small process, `AvroKeyboardRevived.exe --topbar`,
//! started at sign-in. It never takes the keyboard focus away from the
//! program being typed in (`WS_EX_NOACTIVATE`), hides itself while a video
//! or game is full screen, warns when Caps Lock is on (it changes the
//! Bangla letters), and uses no CPU while idle apart from a cheap
//! once-a-second check. The first time it starts for a user it points out
//! the switch once.
//!
//! The same process also listens for the Bangla / English key while another
//! keyboard is active ([`crate::hotkey`]). For that it keeps running, out of
//! sight, when the user hides the bar.
//!
//! The Bangla/English mode is the TSF global compartment the text service
//! uses ([`COMPARTMENT_MODE`]), so the bar and every program always agree.

use std::cell::{Cell, RefCell};
use std::sync::OnceLock;

use avro_core::PHONETIC_LAYOUT_ID;
use avro_shared::config::ConfigWatcher;
use avro_shared::{Config, UiLanguage};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, LRESULT, POINT, RECT,
    WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL,
    MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint, MonitorFromWindow, ScreenToClient,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoUninitialize,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::Controls::{
    ICC_WIN95_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx, TOOLTIPS_CLASSW, TTF_SUBCLASS,
    TTM_ADDTOOLW, TTM_DELTOOLW, TTM_POP, TTM_SETMAXTIPWIDTH, TTS_ALWAYSTIP, TTS_NOPREFIX,
    TTTOOLINFOW, WM_MOUSELEAVE,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, GetKeyboardLayout, GetKeyboardLayoutList, HKL, INPUT, INPUT_0, INPUT_KEYBOARD,
    KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC, MapVirtualKeyW,
    ReleaseCapture, SendInput, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
    VIRTUAL_KEY, VK_CAPITAL, VK_LMENU, VK_LSHIFT,
};
use windows::Win32::UI::TextServices::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{GUID, HRESULT, Interface, PCWSTR, PWSTR, implement, s, w};

use crate::bar_look::{Bubble, Layout, Look, PARTS, Part};
use crate::candidate::{dpi, make_font, work_area};
use crate::guids::{
    CLSID_TEXT_SERVICE, COMPARTMENT_ACTIVE, COMPARTMENT_MODE, COMPARTMENT_RELOAD, LANGID_BN_BD,
    LANGID_BN_IN,
};
use crate::hotkey::{self, GlobalKey};
use crate::menu::{self, Menu};
use crate::paint::Rect;
use crate::register::{self, PROFILES};
use crate::service::{MODE_BANGLA, MODE_ENGLISH};
use crate::util::{guard_proc, variant_as_i4, variant_i4, wide_z};

const CLASS: PCWSTR = w!("AvroRevivedTopBar");
const HINT_CLASS: PCWSTR = w!("AvroRevivedTopBarHint");
const MUTEX: PCWSTR = w!("Local\\AvroKeyboardRevived.TopBar");

/// Something changed; `wparam` says what ([`Change`]).
const WM_APP_REFRESH: u32 = WM_APP + 1;
/// Read the settings again now (from the settings window or a second
/// `--topbar` launch).
const WM_APP_SETTINGS: u32 = WM_APP + 2;
/// For tests: the middle of the part numbered `wparam` in [`PARTS`], in
/// screen coordinates (`y << 16 | x`), or -1 if it is not there.
pub const WM_APP_PART: u32 = WM_APP + 3;
/// The Bangla / English key was pressed while another keyboard is active.
const WM_APP_KEY: u32 = WM_APP + 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Change {
    /// The Bangla / English mode, or the keyboard.
    Mode = 0,
    /// Another window came to the front.
    Foreground = 1,
    /// A program changed our settings file.
    Settings = 2,
}

const TIMER_TICK: usize = 1;
const TIMER_ACTIVATION: usize = 2;
const TIMER_HINT: usize = 3;
const TIMER_SLIDE: usize = 4;
const TIMER_SETTLE: usize = 5;

/// How long one way of switching the keyboard gets before the next is tried.
const SWITCH_CHECK_MS: u32 = 600;

/// How long Avro must be off before the bar says so.
const SETTLE: std::time::Duration = std::time::Duration::from_millis(300);

/// How long the switch slides.
const SLIDE_MS: f32 = 150.0;

/// How long the first-run hint stays (it also goes when clicked, or when
/// the bar is used).
const HINT_MS: u32 = 10_000;

/// Name of the window class (other programs use it to find the bar).
pub fn window_class() -> PCWSTR {
    CLASS
}

/// Is the bar running in this Windows session?
pub fn is_running() -> bool {
    unsafe { FindWindowW(CLASS, PCWSTR::null()).is_ok_and(|h| !h.0.is_null()) }
}

/// Should the bar's process run with these settings? It also has the
/// Bangla / English key to listen for when the bar itself is hidden.
pub fn is_wanted(config: &Config) -> bool {
    config.ui.show_top_bar || hotkey::global_key(&config.ui.toggle_shortcut).is_some()
}

/// Tell a running bar that the settings changed. It shows, hides or closes
/// itself to match.
pub fn settings_changed() {
    unsafe {
        if let Ok(h) = FindWindowW(CLASS, PCWSTR::null())
            && !h.0.is_null()
        {
            let _ = PostMessageW(Some(h), WM_APP_SETTINGS, WPARAM(0), LPARAM(0));
        }
    }
}

// ---------------------------------------------------------------------------
// Words on the bar

struct Words {
    bn: bool,
}

impl Words {
    fn pick(&self, bn: &'static str, en: &'static str) -> &'static str {
        if self.bn { bn } else { en }
    }
}

/// Built-in typing styles: (id, Bangla name, English name).
const LAYOUTS: [(&str, &str, &str); 6] = [
    (PHONETIC_LAYOUT_ID, "অভ্র ফোনেটিক", "Avro Phonetic"),
    ("avro-easy", "অভ্র ইজি", "Avro Easy"),
    ("bornona", "বর্ণনা", "Bornona"),
    ("munir-optima", "মুনীর অপটিমা", "Munir Optima"),
    ("national-jatiya", "জাতীয়", "National (Jatiya)"),
    ("probhat", "প্রভাত", "Probhat"),
];

fn layout_label(id: &str, bn: bool) -> String {
    LAYOUTS
        .iter()
        .find(|(i, _, _)| *i == id)
        .map(|(_, b, e)| if bn { *b } else { *e }.to_string())
        .unwrap_or_else(|| id.to_string())
}

// ---------------------------------------------------------------------------
// TSF: the shared Bangla/English mode

#[implement(
    ITfCompartmentEventSink,
    ITfInputProcessorProfileActivationSink,
    Agile = false
)]
struct Sink;

fn post_refresh(what: Change) {
    let hwnd = BAR_HWND.with(|h| h.get());
    if !hwnd.0.is_null() {
        unsafe {
            let _ = PostMessageW(Some(hwnd), WM_APP_REFRESH, WPARAM(what as usize), LPARAM(0));
        }
    }
}

impl ITfCompartmentEventSink_Impl for Sink_Impl {
    fn OnChange(&self, rguid: *const GUID) -> windows_core::Result<()> {
        let settings = !rguid.is_null() && unsafe { *rguid } == COMPARTMENT_RELOAD;
        post_refresh(if settings {
            Change::Settings
        } else {
            Change::Mode
        });
        Ok(())
    }
}

impl ITfInputProcessorProfileActivationSink_Impl for Sink_Impl {
    fn OnActivated(
        &self,
        _dwprofiletype: u32,
        _langid: u16,
        _clsid: *const GUID,
        _catid: *const GUID,
        _guidprofile: *const GUID,
        _hkl: HKL,
        _dwflags: u32,
    ) -> windows_core::Result<()> {
        post_refresh(Change::Mode);
        Ok(())
    }
}

struct Tsf {
    tm: ITfThreadMgr,
    client: u32,
    mode: ITfCompartment,
    reload: Option<ITfCompartment>,
    /// Which thread uses the Avro keyboard, as our text service tells.
    active: Option<ITfCompartment>,
    mode_cookie: u32,
    reload_cookie: u32,
    active_cookie: u32,
    profile_cookie: u32,
}

impl Tsf {
    fn new() -> windows_core::Result<Self> {
        unsafe {
            let tm: ITfThreadMgr =
                CoCreateInstance(&CLSID_TF_ThreadMgr, None, CLSCTX_INPROC_SERVER)?;
            let mut client = 0;
            match tm.cast::<ITfThreadMgrEx>() {
                // Do not load input methods into this process.
                Ok(ex) => ex.ActivateEx(&mut client, TF_TMAE_NOACTIVATETIP)?,
                Err(_) => client = tm.Activate()?,
            }
            let gcm = tm.GetGlobalCompartment()?;
            let mode = gcm.GetCompartment(&COMPARTMENT_MODE)?;
            let reload = gcm.GetCompartment(&COMPARTMENT_RELOAD).ok();
            let active = gcm.GetCompartment(&COMPARTMENT_ACTIVE).ok();
            let sink: ITfCompartmentEventSink = Sink.into();
            let advise = |c: &ITfCompartment| {
                c.cast::<ITfSource>()
                    .and_then(|s| s.AdviseSink(&ITfCompartmentEventSink::IID, &sink))
                    .unwrap_or(TF_INVALID_COOKIE)
            };
            let mode_cookie = advise(&mode);
            let reload_cookie = reload.as_ref().map_or(TF_INVALID_COOKIE, advise);
            let active_cookie = active.as_ref().map_or(TF_INVALID_COOKIE, advise);
            let psink: ITfInputProcessorProfileActivationSink = sink.cast()?;
            let profile_cookie = tm
                .cast::<ITfSource>()
                .and_then(|s| s.AdviseSink(&ITfInputProcessorProfileActivationSink::IID, &psink))
                .unwrap_or(TF_INVALID_COOKIE);
            Ok(Self {
                tm,
                client,
                mode,
                reload,
                active,
                mode_cookie,
                reload_cookie,
                active_cookie,
                profile_cookie,
            })
        }
    }

    /// The shared mode is Bangla (an unset value means Bangla too).
    fn mode_is_bangla(&self) -> bool {
        let v = unsafe { self.mode.GetValue().ok() };
        v.and_then(|v| variant_as_i4(&v)) != Some(MODE_ENGLISH)
    }

    /// The thread our text service says it is typing in.
    fn active_thread(&self) -> Option<u32> {
        let v = unsafe { self.active.as_ref()?.GetValue().ok()? };
        variant_as_i4(&v).map(|t| t as u32).filter(|t| *t != 0)
    }

    fn set_mode(&self, bangla: bool) {
        let v = variant_i4(if bangla { MODE_BANGLA } else { MODE_ENGLISH });
        unsafe {
            if let Err(e) = self.mode.SetValue(self.client, &v) {
                log::warn!("could not set the mode: {e}");
            }
        }
    }

    /// Tell every program's text service to re-read the settings file now.
    fn announce_settings_changed(&self) {
        if let Some(r) = &self.reload {
            // Any value different from the last one wakes every program.
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as i32)
                .unwrap_or(1);
            unsafe {
                let _ = r.SetValue(self.client, &variant_i4(stamp));
            }
        }
    }
}

impl Drop for Tsf {
    fn drop(&mut self) {
        unsafe {
            for (compartment, cookie) in [
                (Some(&self.mode), self.mode_cookie),
                (self.reload.as_ref(), self.reload_cookie),
                (self.active.as_ref(), self.active_cookie),
            ] {
                if cookie != TF_INVALID_COOKIE
                    && let Some(s) = compartment.and_then(|c| c.cast::<ITfSource>().ok())
                {
                    let _ = s.UnadviseSink(cookie);
                }
            }
            if self.profile_cookie != TF_INVALID_COOKIE
                && let Ok(s) = self.tm.cast::<ITfSource>()
            {
                let _ = s.UnadviseSink(self.profile_cookie);
            }
            let _ = self.tm.Deactivate();
        }
    }
}

/// The window the user is typing in; `None` if it is one of ours (or none).
fn foreground_window() -> Option<HWND> {
    unsafe {
        let fg = GetForegroundWindow();
        let mut pid = 0u32;
        let tid = GetWindowThreadProcessId(fg, Some(&mut pid));
        (tid != 0 && pid != std::process::id()).then_some(fg)
    }
}

/// Does `thread` handle the keyboard for the foreground window `window`?
/// Usually it is the window's own thread, but a program can keep the focus
/// in another one, and Store apps sit in a frame that belongs to Windows.
fn types_into(thread: u32, window: HWND) -> bool {
    let owner = |h: HWND| unsafe { GetWindowThreadProcessId(h, None) };
    if owner(window) == thread {
        return true;
    }
    let mut info = GUITHREADINFO {
        cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        if GetGUIThreadInfo(0, &mut info).is_ok() && owner(info.hwndFocus) == thread {
            return true;
        }
        FindWindowExW(
            Some(window),
            None,
            w!("Windows.UI.Core.CoreWindow"),
            PCWSTR::null(),
        )
        .is_ok_and(|core| owner(core) == thread)
    }
}

/// Is the Avro keyboard on where the user types? Our text service says so
/// itself; the keyboard id is only asked for programs that still run the
/// text service of an older version, which does not.
fn avro_is_on(tsf: Option<&Tsf>, window: HWND) -> bool {
    if tsf
        .and_then(|t| t.active_thread())
        .is_some_and(|thread| types_into(thread, window))
    {
        return true;
    }
    let hkl = window_hkl(window);
    // "Bangla (India)" with a US layout underneath can be a plain keyboard
    // that types English, so it proves nothing.
    is_avro_hkl(hkl) && (hkl & 0xffff) as u16 != LANGID_BN_IN
}

/// Is this keyboard id (language in the low half, layout underneath in the
/// high half) the Avro keyboard? Windows 8+ lists it with the US layout
/// underneath (`04090845`, `04090445`); Windows' own Bangla layouts
/// (INSCRIPT `04450445`) are not Avro. Windows 7 has one keyboard per
/// language, so there the language decides.
///
/// A Bangla language with the US layout is only Avro if the Avro keyboard
/// is turned on for that language: Windows can list "Bangla (India)" with
/// a plain US layout too (seen on CI), and that types English.
fn is_avro_hkl(hkl: u32) -> bool {
    let (language, layout) = (hkl & 0xffff, hkl >> 16);
    let languages = avro_languages(false);
    let on = match language as u16 {
        LANGID_BN_BD => languages & 1 != 0,
        LANGID_BN_IN => languages & 2 != 0,
        _ => false,
    };
    on && (layout == 0x0409 || register::is_windows7_or_older())
}

thread_local! {
    static AVRO_LANGUAGES: Cell<Option<(std::time::Instant, u32)>> = const { Cell::new(None) };
}

/// The languages the Avro keyboard is turned on for (bit 0: Bangladesh,
/// bit 1: India). Asked again at most every half minute (`refresh` now).
fn avro_languages(refresh: bool) -> u32 {
    AVRO_LANGUAGES.with(|c| {
        if !refresh
            && let Some((t, v)) = c.get()
            && t.elapsed() < std::time::Duration::from_secs(30)
        {
            return v;
        }
        let v = unsafe {
            CoCreateInstance::<_, ITfInputProcessorProfiles>(
                &CLSID_TF_InputProcessorProfiles,
                None,
                CLSCTX_INPROC_SERVER,
            )
            .map(|profiles| {
                PROFILES
                    .iter()
                    .enumerate()
                    .filter(|(_, (lang, profile))| {
                        profiles
                            .IsEnabledLanguageProfile(&CLSID_TEXT_SERVICE, *lang, profile)
                            .is_ok_and(|b| b.as_bool())
                    })
                    .fold(0, |bits, (i, _)| bits | 1 << i)
            })
            .unwrap_or(0)
        };
        c.set(Some((std::time::Instant::now(), v)));
        v
    })
}

/// Press the system's "next input language" keys (left Alt + Shift), the
/// last resort when a window ignores the requests: it is what people do
/// themselves, so Windows always honours it.
fn press_language_hotkey() {
    log::info!("pressing left Alt + Shift");
    press(&[
        (VK_LMENU, false),
        (VK_LSHIFT, false),
        (VK_LSHIFT, true),
        (VK_LMENU, true),
    ]);
}

/// Send key presses (`false`) and releases (`true`).
fn press(keys: &[(VIRTUAL_KEY, bool)]) {
    let inputs: Vec<INPUT> = keys
        .iter()
        .map(|&(vk, up)| INPUT {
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
        })
        .collect();
    unsafe {
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

/// One way of switching the window to the Avro keyboard.
#[derive(Clone, Copy)]
enum Step {
    /// Ask Windows to use it everywhere.
    Everywhere(u16, GUID),
    /// Ask the window itself, as the system's own language switcher does.
    Window(HKL),
    /// Press the keys people press.
    Keys,
}

/// The ways to switch, best first. Adds the Avro keyboard to the user's
/// keyboards if it is not there. Empty: it is not installed properly.
///
/// Each one is checked before the next is tried, because which of them
/// Windows accepts depends on the computer (seen on the build machines).
fn ways_to_switch() -> Vec<Step> {
    if enabled_avro_profile().is_none() {
        log::info!("the Avro keyboard is not in the user's keyboards: adding it");
        if let Err(e) = register::enable_for_current_user() {
            log::warn!("could not add the keyboard: {e}");
        }
    }
    let Some((language, profile)) = enabled_avro_profile() else {
        return Vec::new();
    };
    avro_languages(true);
    let mut steps = vec![Step::Everywhere(language, profile)];
    steps.extend(avro_keyboard_entries().into_iter().map(Step::Window));
    // Enough presses to go once round every language in the list.
    let presses = unsafe { GetKeyboardLayoutList(None) }.clamp(1, 6) as usize;
    steps.extend(std::iter::repeat_n(Step::Keys, presses));
    steps
}

fn take_step(step: Step, window: HWND) {
    match step {
        Step::Everywhere(language, profile) => {
            let r = unsafe {
                CoCreateInstance::<_, ITfInputProcessorProfileMgr>(
                    &CLSID_TF_InputProcessorProfiles,
                    None,
                    CLSCTX_INPROC_SERVER,
                )
                .and_then(|mgr| {
                    mgr.ActivateProfile(
                        TF_PROFILETYPE_INPUTPROCESSOR,
                        language,
                        &CLSID_TEXT_SERVICE,
                        &profile,
                        HKL::default(),
                        TF_IPPMF_FORSESSION | TF_IPPMF_ENABLEPROFILE,
                    )
                })
            };
            log::info!("switching to the Avro keyboard everywhere: {r:?}");
        }
        Step::Window(hkl) => request_keyboard(window, hkl),
        // Only into the window the user is typing in.
        Step::Keys if foreground_window() == Some(window) => press_language_hotkey(),
        Step::Keys => {}
    }
}

/// The full keyboard id (HKL) of a window's thread, for the log.
fn window_hkl(hwnd: HWND) -> u32 {
    unsafe {
        let tid = GetWindowThreadProcessId(hwnd, None);
        GetKeyboardLayout(tid).0 as usize as u32
    }
}

/// The Avro keyboard's language and profile that is in the user's list.
fn enabled_avro_profile() -> Option<(u16, GUID)> {
    unsafe {
        let profiles = CoCreateInstance::<_, ITfInputProcessorProfiles>(
            &CLSID_TF_InputProcessorProfiles,
            None,
            CLSCTX_INPROC_SERVER,
        )
        .ok()?;
        PROFILES.iter().copied().find(|(lang, profile)| {
            profiles
                .IsEnabledLanguageProfile(&CLSID_TEXT_SERVICE, *lang, profile)
                .is_ok_and(|b| b.as_bool())
        })
    }
}

/// The Avro keyboard's entries in the user's keyboard list, Bangla
/// (Bangladesh) first, then Bangla (India).
fn avro_keyboard_entries() -> Vec<HKL> {
    let list = unsafe {
        let n = GetKeyboardLayoutList(None);
        let mut list = vec![HKL::default(); n.max(0) as usize];
        let n = GetKeyboardLayoutList(Some(&mut list));
        list.truncate(n.max(0) as usize);
        list
    };
    log::info!(
        "keyboards in the user's list: {}",
        list.iter()
            .map(|h| format!("{:08x}", h.0 as usize as u32))
            .collect::<Vec<_>>()
            .join(" ")
    );
    let mut avro: Vec<HKL> = list
        .into_iter()
        .filter(|h| is_avro_hkl(h.0 as usize as u32))
        .collect();
    avro.sort_by_key(|h| (h.0 as usize & 0xffff) as u16 != LANGID_BN_BD);
    avro
}

/// Ask the window being typed in to switch to `hkl`, the way the system's
/// own language switcher does.
fn request_keyboard(window: HWND, hkl: HKL) {
    log::info!(
        "asking the window to switch to {:08x}",
        hkl.0 as usize as u32
    );
    unsafe {
        let _ = PostMessageW(
            Some(window),
            WM_INPUTLANGCHANGEREQUEST,
            WPARAM(0),
            LPARAM(hkl.0 as isize),
        );
    }
}

type ShQueryUserNotificationStateFn = unsafe extern "system" fn(*mut i32) -> HRESULT;

/// What Windows itself says about notifications right now
/// (`SHQueryUserNotificationState`, Vista and later; looked up at run time
/// so the DLL imports nothing new). `None` if it cannot tell.
fn user_notification_state() -> Option<i32> {
    static F: OnceLock<Option<ShQueryUserNotificationStateFn>> = OnceLock::new();
    let f = (*F.get_or_init(|| unsafe {
        let shell32 = LoadLibraryW(w!("shell32.dll")).ok()?;
        let f = GetProcAddress(shell32, s!("SHQueryUserNotificationState"))?;
        Some(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            ShQueryUserNotificationStateFn,
        >(f))
    }))?;
    let mut state = 0;
    unsafe { f(&mut state) }.is_ok().then_some(state)
}

/// QUERY_USER_NOTIFICATION_STATE values meaning "do not disturb": a
/// full-screen program (QUNS_BUSY), a full-screen Direct3D game
/// (QUNS_RUNNING_D3D_FULL_SCREEN) or presentation mode
/// (QUNS_PRESENTATION_MODE).
const QUNS_BUSY: i32 = 2;
const QUNS_RUNNING_D3D_FULL_SCREEN: i32 = 3;
const QUNS_PRESENTATION_MODE: i32 = 4;

/// Is a program (a video, a game, a slide show) filling the bar's screen?
/// The window must cover the bar's monitor *and* Windows must agree that a
/// full-screen program is running: maximised windows that draw their own
/// title bar (browsers, editors) cover the screen too, and must keep the
/// bar.
fn fullscreen_app_on(bar: HWND) -> bool {
    covering_window_on(bar)
        && user_notification_state().is_none_or(|s| {
            matches!(
                s,
                QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE
            )
        })
}

/// Does the foreground window cover the whole monitor the bar is on?
fn covering_window_on(bar: HWND) -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() || fg == bar || fg == GetShellWindow() || fg == GetDesktopWindow() {
            return false;
        }
        let mut cls = [0u16; 32];
        let n = GetClassNameW(fg, &mut cls).max(0) as usize;
        let cls = String::from_utf16_lossy(&cls[..n]);
        if matches!(cls.as_str(), "WorkerW" | "Progman" | "Shell_TrayWnd") {
            return false;
        }
        // An ordinary maximised window keeps its title bar.
        let style = GetWindowLongW(fg, GWL_STYLE) as u32;
        if style & WS_CAPTION.0 == WS_CAPTION.0 {
            return false;
        }
        let mon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
        if mon != MonitorFromWindow(bar, MONITOR_DEFAULTTONEAREST) {
            return false;
        }
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let mut rc = RECT::default();
        if !GetMonitorInfoW(mon, &mut mi).as_bool() || GetWindowRect(fg, &mut rc).is_err() {
            return false;
        }
        let m = mi.rcMonitor;
        rc.left <= m.left && rc.top <= m.top && rc.right >= m.right && rc.bottom >= m.bottom
    }
}

// ---------------------------------------------------------------------------
// The window

struct Press {
    part: Option<Part>,
    start: POINT,
    origin: POINT,
    dragging: bool,
}

/// The switch on its way from one language to the other.
struct Slide {
    from: f32,
    start: std::time::Instant,
}

struct Bar {
    hwnd: HWND,
    tooltip: HWND,
    tsf: Option<Tsf>,
    watcher: ConfigWatcher,
    layout: Layout,
    hover: Option<Part>,
    press: Option<Press>,
    tracking_leave: bool,
    menu_open: bool,
    tooltips_on: bool,
    /// The Avro (or another Bangla) keyboard is active where the user types.
    keyboard_bangla: bool,
    /// Since when no program has said it uses Avro (see `read_state`).
    off_since: Option<std::time::Instant>,
    mode_bangla: bool,
    /// Where the switch is drawn: 0.0 on বাংলা, 1.0 on English.
    at: f32,
    slide: Option<Slide>,
    /// A video or game fills the screen: stay out of the way.
    fullscreen: bool,
    visible: bool,
    /// On the way to the Avro keyboard: the window, and what to try next if
    /// it does not get there.
    switching: Option<(HWND, std::vec::IntoIter<Step>)>,
    ticks: u32,
    /// The program file and its time when the bar started: a newer file
    /// means an automatic update replaced it.
    exe: Option<(std::path::PathBuf, std::time::SystemTime)>,
    /// Caps Lock is on (checked every second).
    caps_lock: bool,
    /// The Bangla / English key while another keyboard is active.
    key: GlobalKey,
    /// The one-time "click here" hint is still to be shown.
    hint_pending: bool,
    /// The hint window, while it is up.
    hint: HWND,
}

thread_local! {
    static BAR: RefCell<Option<Bar>> = const { RefCell::new(None) };
    static BAR_HWND: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    /// Start the (updated) program again after the bar closes.
    static RESTART: Cell<bool> = const { Cell::new(false) };
}

/// Run `f` on the bar's state. Returns `None` if called re-entrantly (a
/// message sent while the state is in use): callers then do nothing.
fn with_bar<R>(f: impl FnOnce(&mut Bar) -> R) -> Option<R> {
    BAR.with(|b| match b.try_borrow_mut() {
        Ok(mut b) => b.as_mut().map(f),
        Err(_) => None,
    })
}

/// What the state looked like, to see what changed.
#[derive(PartialEq, Clone, Copy)]
struct Seen {
    bangla: bool,
    keyboard: bool,
    caps: bool,
}

impl Bar {
    fn cfg(&self) -> &Config {
        self.watcher.config()
    }

    fn words(&self) -> Words {
        Words {
            bn: self.cfg().ui.language == UiLanguage::Bangla,
        }
    }

    /// What the bar shows: typing gives Bangla right now.
    fn shows_bangla(&self) -> bool {
        self.keyboard_bangla && self.mode_bangla
    }

    fn seen(&self) -> Seen {
        Seen {
            bangla: self.shows_bangla(),
            keyboard: self.keyboard_bangla,
            caps: self.caps_lock,
        }
    }

    /// Is the Avro keyboard on where the user types? `None`: in one of our
    /// own windows.
    fn avro_is_on(&self) -> Option<bool> {
        foreground_window().map(|w| avro_is_on(self.tsf.as_ref(), w))
    }

    /// Re-read the mode and the active keyboard. Returns true if what the
    /// bar shows changed.
    fn read_state(&mut self) -> bool {
        let before = self.seen();
        self.caps_lock = unsafe { GetKeyState(VK_CAPITAL.0 as i32) & 1 != 0 };
        match self.avro_is_on() {
            Some(true) => {
                self.keyboard_bangla = true;
                self.off_since = None;
            }
            // While a keyboard switch is on its way, trust it (checked again
            // shortly by `check_activation`).
            Some(false) if self.keyboard_bangla && self.switching.is_none() => {
                // Going from one program to the next, there is a moment when
                // neither has said it uses Avro: do not flicker.
                match self.off_since {
                    Some(t) if t.elapsed() >= SETTLE => {
                        log::info!("another keyboard is on");
                        self.keyboard_bangla = false;
                        self.off_since = None;
                    }
                    Some(_) => {}
                    None => self.off_since = Some(std::time::Instant::now()),
                }
                if self.off_since.is_some() {
                    let ms = SETTLE.as_millis() as u32 + 20;
                    unsafe {
                        SetTimer(Some(self.hwnd), TIMER_SETTLE, ms, None);
                    }
                }
            }
            _ => {}
        }
        if let Some(t) = &self.tsf {
            self.mode_bangla = t.mode_is_bangla();
        }
        before != self.seen()
    }

    /// The warnings are shown only when they matter: typing Bangla.
    fn look(&self) -> Look {
        let ui = &self.cfg().ui;
        Look {
            dpi: dpi(self.hwnd),
            size: ui.text_size.bar_scale(),
            high_contrast: ui.high_contrast,
            slide: self.at,
            caps: self.caps_lock && self.shows_bangla(),
            bijoy: self.cfg().typing.output_bijoy && self.shows_bangla(),
            hover: self.hover,
            pressed: self
                .press
                .as_ref()
                .filter(|p| !p.dragging)
                .and_then(|p| p.part),
        }
    }

    fn wants_visible(&self) -> bool {
        self.cfg().ui.show_top_bar && !self.fullscreen
    }

    /// Listen for the Bangla / English key only while no text service of
    /// ours gets it: another keyboard is active. Games keep all their keys.
    fn sync_key(&mut self) {
        let on = self.keyboard_bangla && self.switching.is_none();
        let wanted = if on || self.fullscreen {
            None
        } else {
            hotkey::global_key(&self.cfg().ui.toggle_shortcut)
        };
        self.key.set(self.hwnd, wanted, WM_APP_KEY);
    }

    fn tooltip_text(&self, part: Part) -> String {
        let w = self.words();
        let key = self.cfg().ui.toggle_shortcut.trim();
        let with_key = |text: &str| {
            if key.is_empty() {
                text.to_string()
            } else {
                format!("{text} ({key})")
            }
        };
        match part {
            Part::Grip => w.pick("টেনে সরান", "Drag to move").to_string(),
            Part::Bangla => with_key(w.pick("বাংলা লিখুন", "Type Bangla")),
            Part::English => with_key(w.pick("ইংরেজি লিখুন", "Type English")),
            Part::Caps => w
                .pick(
                    "Caps Lock চালু আছে, তাই বাংলা অক্ষর বদলে যাচ্ছে।\nবন্ধ করতে ক্লিক করুন।",
                    "Caps Lock is on, so the Bangla letters change.\nClick to turn it off.",
                )
                .to_string(),
            Part::Bijoy => w
                .pick(
                    "পুরনো বিজয় (ANSI) লেখা হচ্ছে।\nসাধারণ বাংলায় (ইউনিকোড) ফিরতে ক্লিক করুন।",
                    "Writing old Bijoy (ANSI) text.\nClick to go back to normal (Unicode) Bangla.",
                )
                .to_string(),
            Part::Menu => w.pick("মেনু", "Menu").to_string(),
        }
    }

    /// (tool id, rect, text) for every part: used to rebuild tooltips.
    fn tooltips(&self) -> Vec<(usize, RECT, String)> {
        PARTS
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                let r = to_rect(self.layout.rect(*p)?);
                Some((i + 1, r, self.tooltip_text(*p)))
            })
            .collect()
    }

    /// Where the visible bar goes: the saved place if it is still on a
    /// screen, else the top of the screen.
    fn position(&self, look: &Look) -> (i32, i32) {
        let (w, h) = (self.layout.body.w as i32, self.layout.body.h as i32);
        if let Some([x, y]) = self.cfg().ui.top_bar_position {
            let pt = POINT {
                x: x + w / 2,
                y: y + h / 2,
            };
            let on_screen = unsafe { !MonitorFromPoint(pt, MONITOR_DEFAULTTONULL).is_invalid() };
            if on_screen {
                return clamp_to_screen(x, y, w, h);
            }
        }
        // Without the warnings, so the switch stays put when one appears.
        let plain = Look {
            caps: false,
            bijoy: false,
            ..*look
        };
        default_position(plain.layout().body.w as i32, look.dpi)
    }
}

fn to_rect(r: Rect) -> RECT {
    RECT {
        left: r.x as i32,
        top: r.y as i32,
        right: r.right() as i32,
        bottom: r.bottom() as i32,
    }
}

fn clamp_to_screen(x: i32, y: i32, w: i32, h: i32) -> (i32, i32) {
    let wa = work_area(&RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    });
    (
        x.min(wa.right - w).max(wa.left),
        y.min(wa.bottom - h).max(wa.top),
    )
}

/// The place the original Avro's bar had: the top of the screen, left of the
/// buttons that close and shrink a full-size window.
fn default_position(w: i32, dpi: i32) -> (i32, i32) {
    let wa = unsafe {
        let mon = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(mon, &mut mi).as_bool() {
            mi.rcWork
        } else {
            work_area(&RECT::default())
        }
    };
    (
        (wa.right - 250 * dpi / 96 - w).max(wa.left),
        wa.top + 4 * dpi / 96,
    )
}

/// Draw the bar again where it is.
fn redraw(hwnd: HWND) {
    with_bar(|b| {
        if let Some(mut c) = b.look().draw(&b.layout) {
            c.present(hwnd, None);
        }
    });
}

/// Work out the size and place of the bar again and draw it. Must be called
/// without the state borrowed (it sends messages to the window).
fn apply_layout(hwnd: HWND) {
    // The hint points at the old place of the switch.
    close_hint(hwnd);
    let Some((tooltip, points, visible)) = with_bar(|b| {
        let look = b.look();
        b.layout = look.layout();
        let at = if b.press.as_ref().is_some_and(|p| p.dragging) {
            // Being dragged (e.g. onto a screen with another DPI): stay
            // under the mouse.
            None
        } else {
            let (x, y) = b.position(&look);
            let m = look.margin() as i32;
            Some((x - m, y - m))
        };
        if let Some(mut c) = look.draw(&b.layout) {
            c.present(hwnd, at);
        }
        b.visible = b.wants_visible();
        (b.tooltip, 10.0 * look.size, b.visible)
    }) else {
        return;
    };
    show_window(hwnd, visible);
    if !tooltip.0.is_null() {
        unsafe {
            let d = dpi(hwnd);
            let font = make_font(points, d, true, false);
            SendMessageW(
                tooltip,
                WM_SETFONT,
                Some(WPARAM(font.0 as usize)),
                Some(LPARAM(0)),
            );
            SendMessageW(
                tooltip,
                TTM_SETMAXTIPWIDTH,
                Some(WPARAM(0)),
                Some(LPARAM((420 * d / 96) as isize)),
            );
        }
    }
    update_tooltips(hwnd);
}

/// Show the bar above everything, or hide it.
fn show_window(hwnd: HWND, visible: bool) {
    let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            visible.then_some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            flags
                | if visible {
                    SWP_SHOWWINDOW
                } else {
                    SWP_HIDEWINDOW | SWP_NOZORDER
                },
        );
    }
}

fn set_tooltips(hwnd: HWND, tooltip: HWND, tips: &[(usize, RECT, String)]) {
    if tooltip.0.is_null() {
        return;
    }
    // TTTOOLINFOW without `lpReserved`: accepted by every comctl32 version.
    let size = std::mem::size_of::<TTTOOLINFOW>() - std::mem::size_of::<*mut core::ffi::c_void>();
    unsafe {
        for id in 1..=PARTS.len() {
            let ti = TTTOOLINFOW {
                cbSize: size as u32,
                hwnd,
                uId: id,
                ..Default::default()
            };
            SendMessageW(
                tooltip,
                TTM_DELTOOLW,
                Some(WPARAM(0)),
                Some(LPARAM(&ti as *const _ as isize)),
            );
        }
        for (id, rect, text) in tips {
            let mut text = wide_z(text);
            let ti = TTTOOLINFOW {
                cbSize: size as u32,
                uFlags: TTF_SUBCLASS,
                hwnd,
                uId: *id,
                rect: *rect,
                lpszText: PWSTR(text.as_mut_ptr()),
                ..Default::default()
            };
            SendMessageW(
                tooltip,
                TTM_ADDTOOLW,
                Some(WPARAM(0)),
                Some(LPARAM(&ti as *const _ as isize)),
            );
        }
    }
}

/// After a click the tooltips stay away until the mouse leaves the bar:
/// they would cover the menu.
fn allow_tooltips(hwnd: HWND, on: bool) {
    if with_bar(|b| std::mem::replace(&mut b.tooltips_on, on)) == Some(!on) {
        update_tooltips(hwnd);
    }
}

/// Give the tooltip window the texts and places of now (none while they are
/// kept away).
fn update_tooltips(hwnd: HWND) {
    let Some((tooltip, tips)) = with_bar(|b| {
        let tips = if b.tooltips_on {
            b.tooltips()
        } else {
            Vec::new()
        };
        (b.tooltip, tips)
    }) else {
        return;
    };
    set_tooltips(hwnd, tooltip, &tips);
    if tips.is_empty() && !tooltip.0.is_null() {
        unsafe {
            SendMessageW(tooltip, TTM_POP, None, None);
        }
    }
}

fn create_tooltip(hwnd: HWND) -> HWND {
    unsafe {
        let icc = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_WIN95_CLASSES,
        };
        let _ = InitCommonControlsEx(&icc);
        let Ok(tt) = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            TOOLTIPS_CLASSW,
            PCWSTR::null(),
            WS_POPUP | WINDOW_STYLE(TTS_ALWAYSTIP | TTS_NOPREFIX),
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            Some(hwnd),
            None,
            GetModuleHandleW(PCWSTR::null()).ok().map(|h| h.into()),
            None,
        ) else {
            return HWND::default();
        };
        tt
    }
}

// ---------------------------------------------------------------------------
// The switch slides

/// The user asked Windows for no animations.
fn animations_off() -> bool {
    let mut on = windows_core::BOOL(1);
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(&mut on as *mut _ as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
    }
    !on.as_bool()
}

/// Move the switch to where it belongs.
fn start_slide(hwnd: HWND) {
    let sliding = with_bar(|b| {
        let to = if b.shows_bangla() { 0.0 } else { 1.0 };
        if b.at == to {
            return false;
        }
        if !b.visible || animations_off() {
            b.at = to;
            b.slide = None;
            return false;
        }
        b.slide = Some(Slide {
            from: b.at,
            start: std::time::Instant::now(),
        });
        true
    })
    .unwrap_or(false);
    if sliding {
        unsafe {
            SetTimer(Some(hwnd), TIMER_SLIDE, 15, None);
        }
    }
}

fn on_slide(hwnd: HWND) {
    let done = with_bar(|b| {
        let to = if b.shows_bangla() { 0.0 } else { 1.0 };
        let Some(s) = &b.slide else {
            b.at = to;
            return true;
        };
        let t = s.start.elapsed().as_secs_f32() * 1000.0 / SLIDE_MS;
        if t >= 1.0 {
            b.at = to;
            b.slide = None;
            return true;
        }
        // Quick at first, then settling.
        let eased = 1.0 - (1.0 - t).powi(3);
        b.at = s.from + (to - s.from) * eased;
        false
    })
    .unwrap_or(true);
    if done {
        unsafe {
            let _ = KillTimer(Some(hwnd), TIMER_SLIDE);
        }
    }
    redraw(hwnd);
}

// ---------------------------------------------------------------------------
// Actions

fn save_config(change: impl FnOnce(&mut Config)) {
    // Change just this on the file, not our copy: the settings window may
    // have changed something else meanwhile. A damaged file is left alone.
    if let Err(e) = Config::update(change) {
        log::warn!("could not save the settings: {e}");
    }
}

/// Something in the settings file changed.
fn settings_file_changed(hwnd: HWND) {
    let Some(wanted) = with_bar(|b| {
        b.watcher.poll();
        is_wanted(b.cfg())
    }) else {
        return;
    };
    if !wanted {
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
        return;
    }
    with_bar(|b| b.sync_key());
    apply_layout(hwnd);
}

/// Change the settings file, then this and every other program.
fn change_settings(hwnd: HWND, change: impl FnOnce(&mut Config)) {
    save_config(change);
    with_bar(|b| {
        if let Some(t) = &b.tsf {
            t.announce_settings_changed();
        }
    });
    settings_file_changed(hwnd);
}

fn open_settings() {
    match std::env::current_exe() {
        Ok(exe) => {
            if let Err(e) = std::process::Command::new(exe).spawn() {
                log::warn!("could not open the settings: {e}");
            }
        }
        Err(e) => log::warn!("could not open the settings: {e}"),
    }
}

/// Switch to Bangla (`true`) or English typing.
fn set_bangla(hwnd: HWND, bangla: bool) {
    let Some(keyboard_bangla) = with_bar(|b| b.keyboard_bangla) else {
        return;
    };
    if !bangla && !keyboard_bangla {
        // Another keyboard is on: that already types English.
        return;
    }
    log::info!(
        "switching to {} (the Bangla keyboard is {})",
        if bangla { "Bangla" } else { "English" },
        if keyboard_bangla { "on" } else { "off" }
    );
    // The mode first, so that Avro starts in it.
    with_bar(|b| {
        if let Some(t) = &b.tsf {
            t.set_mode(bangla);
        }
        b.mode_bangla = bangla;
    });
    if bangla && !keyboard_bangla {
        let window = foreground_window().unwrap_or_default();
        log::info!("the window's keyboard: {:08x}", window_hkl(window));
        let mut steps = ways_to_switch().into_iter();
        let Some(first) = steps.next() else {
            log::warn!("the Avro keyboard is not in the user's keyboard list");
            // Not installed properly: the settings window explains and
            // offers a one-click fix.
            open_settings();
            return;
        };
        with_bar(|b| {
            b.switching = Some((window, steps));
            // Show the new state at once; `check_activation` confirms it.
            b.keyboard_bangla = true;
        });
        take_step(first, window);
        unsafe {
            SetTimer(Some(hwnd), TIMER_ACTIVATION, SWITCH_CHECK_MS, None);
        }
    }
    refresh(hwnd, Change::Mode);
}

/// Has the keyboard switch reached the window? If not, try the next way.
fn check_activation(hwnd: HWND) {
    unsafe {
        let _ = KillTimer(Some(hwnd), TIMER_ACTIVATION);
    }
    // (window, next step) while the Avro keyboard is not on yet.
    let next = with_bar(|b| {
        let (window, steps) = b.switching.as_mut()?;
        let window = *window;
        if avro_is_on(b.tsf.as_ref(), window) {
            log::info!("the Avro keyboard is on ({:08x})", window_hkl(window));
        } else if let Some(step) = steps.next() {
            log::info!("the window's keyboard is still {:08x}", window_hkl(window));
            return Some((window, step));
        } else {
            log::warn!("the window did not switch to the Avro keyboard");
        }
        b.switching = None;
        None
    })
    .flatten();
    if let Some((window, step)) = next {
        take_step(step, window);
        unsafe {
            SetTimer(Some(hwnd), TIMER_ACTIVATION, SWITCH_CHECK_MS, None);
        }
    }
    refresh(hwnd, Change::Mode);
}

/// Press Caps Lock for the user.
fn turn_caps_lock_off(hwnd: HWND) {
    if unsafe { GetKeyState(VK_CAPITAL.0 as i32) } & 1 != 0 {
        press(&[(VK_CAPITAL, false), (VK_CAPITAL, true)]);
    }
    with_bar(|b| b.caps_lock = false);
    apply_layout(hwnd);
}

fn hide_bar(hwnd: HWND) {
    let Some((bn, key)) = with_bar(|b| {
        let shortcut = &b.cfg().ui.toggle_shortcut;
        let key = hotkey::global_key(shortcut).map(|_| shortcut.trim().to_string());
        (b.words().bn, key)
    }) else {
        return;
    };
    let (text, title) = if bn {
        (
            match key {
                Some(k) => format!("বারটি লুকানো হবে। বাংলা/ইংরেজি বদলাতে {k} চাপবেন।\n\n"),
                None => "বারটি লুকানো হবে।\n\n".to_string(),
            } + "আবার দেখাতে: সেটিংস খুলে \"দেখতে কেমন\" পাতায় \"ভাসমান বার\" চালু করুন।",
            "বারটি লুকান",
        )
    } else {
        (
            match key {
                Some(k) => format!(
                    "The bar will be hidden. Press {k} to switch between Bangla and English.\n\n"
                ),
                None => "The bar will be hidden.\n\n".to_string(),
            } + "To bring it back, open the settings and turn on \"Floating bar\" on the \"Look\" page.",
            "Hide the bar",
        )
    };
    let text = wide_z(&text);
    let title = wide_z(title);
    let r = unsafe {
        MessageBoxW(
            Some(hwnd),
            PCWSTR(text.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OKCANCEL | MB_ICONINFORMATION | MB_TOPMOST | MB_SETFOREGROUND,
        )
    };
    if r == IDOK {
        change_settings(hwnd, |c| c.ui.show_top_bar = false);
    }
}

const CMD_LAYOUT: u32 = 10;
const CMD_SETTINGS: u32 = 30;
const CMD_RESET_POSITION: u32 = 31;
const CMD_HIDE: u32 = 32;

/// The typing styles as menu items (`CMD_LAYOUT + index`). Returns the ids
/// in order.
fn layout_menu(style: menu::Style, current: &str, bn: bool) -> (Menu, Vec<String>) {
    let mut ids: Vec<String> = LAYOUTS.iter().map(|(id, _, _)| id.to_string()).collect();
    if !ids.iter().any(|i| i == current) {
        ids.push(current.to_string());
    }
    let mut menu = Menu::new(style);
    for (i, id) in ids.iter().enumerate() {
        let detail = if id == PHONETIC_LAYOUT_ID {
            "ami = আমি"
        } else {
            ""
        };
        let text = layout_label(id, bn);
        menu.command(CMD_LAYOUT + i as u32, &text, detail, id == current);
    }
    (menu, ids)
}

/// The whole menu. `moved`: the bar is not in its usual place.
fn main_menu(style: menu::Style, layout: &str, bn: bool, moved: bool) -> (Menu, Vec<String>) {
    let w = Words { bn };
    let (sub, ids) = layout_menu(style, layout, bn);
    let mut menu = Menu::new(style);
    let settings = w.pick("সেটিংস ও সাহায্য", "Settings and help");
    menu.command(CMD_SETTINGS, settings, "", false);
    menu.submenu(w.pick("লেখার ধরন", "Typing style"), sub);
    menu.separator();
    if moved {
        let back = w.pick("বারটি আগের জায়গায় নিন", "Move the bar back");
        menu.command(CMD_RESET_POSITION, back, "", false);
    }
    menu.command(CMD_HIDE, w.pick("বারটি লুকান", "Hide the bar"), "", false);
    (menu, ids)
}

/// Pictures of the menu, for `shots`.
#[cfg(feature = "shots")]
pub(crate) fn menu_pictures(style: menu::Style) -> [Option<crate::paint::Canvas>; 2] {
    let layouts = layout_menu(style, PHONETIC_LAYOUT_ID, true).0;
    let main = main_menu(style, PHONETIC_LAYOUT_ID, true, true).0;
    [menu::picture(&main), menu::picture(&layouts)]
}

/// The menu, next to the bar (under it, or above it when the bar is low on
/// the screen). `x`: where the mouse is; the gear's menu lines up with the
/// bar's right edge instead.
fn show_menu(hwnd: HWND, x: Option<i32>) {
    let Some((style, bn, layout, moved, body)) = with_bar(|b| {
        let look = b.look();
        (
            menu::Style {
                dpi: look.dpi,
                size: look.size,
                high_contrast: look.high_contrast,
            },
            b.words().bn,
            b.cfg().typing.layout.clone(),
            b.cfg().ui.top_bar_position.is_some(),
            b.layout.body,
        )
    }) else {
        return;
    };
    let bar = to_screen(hwnd, body);
    let wa = work_area(&bar);
    let below = bar.top + bar.bottom < wa.top + wa.bottom;
    let gap = 4 * dpi(hwnd) / 96;
    let y = if below {
        bar.bottom + gap
    } else {
        bar.top - gap
    };
    let (x, side) = match x {
        Some(x) => (x, TPM_LEFTALIGN),
        None => (bar.right, TPM_RIGHTALIGN),
    };
    let side = side | if below { TPM_TOPALIGN } else { TPM_BOTTOMALIGN };

    let (menu, ids) = main_menu(style, &layout, bn, moved);
    allow_tooltips(hwnd, false);
    with_bar(|b| b.menu_open = true);
    // The bar becomes the foreground window while the menu is open, so that
    // a click elsewhere closes it; then the program gets the focus back.
    let cmd = unsafe {
        let previous = GetForegroundWindow();
        let _ = SetForegroundWindow(hwnd);
        let cmd = menu.track(hwnd, x, y, side);
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        if !previous.0.is_null() && previous != hwnd {
            let _ = SetForegroundWindow(previous);
        }
        cmd
    };
    drop(menu);
    with_bar(|b| b.menu_open = false);
    allow_tooltips(hwnd, true);
    match cmd {
        CMD_SETTINGS => open_settings(),
        CMD_RESET_POSITION => {
            save_config(|c| c.ui.top_bar_position = None);
            settings_file_changed(hwnd);
        }
        CMD_HIDE => hide_bar(hwnd),
        c if c >= CMD_LAYOUT && ((c - CMD_LAYOUT) as usize) < ids.len() => {
            let id = ids[(c - CMD_LAYOUT) as usize].clone();
            change_settings(hwnd, |c| c.typing.layout = id);
        }
        _ => {}
    }
}

fn to_screen(hwnd: HWND, r: Rect) -> RECT {
    let mut wr = RECT::default();
    unsafe {
        let _ = GetWindowRect(hwnd, &mut wr);
    }
    let r = to_rect(r);
    RECT {
        left: wr.left + r.left,
        top: wr.top + r.top,
        right: wr.left + r.right,
        bottom: wr.top + r.bottom,
    }
}

fn click(hwnd: HWND, part: Part) {
    match part {
        Part::Bangla => set_bangla(hwnd, true),
        Part::English => set_bangla(hwnd, false),
        Part::Caps => turn_caps_lock_off(hwnd),
        Part::Bijoy => change_settings(hwnd, |c| c.typing.output_bijoy = false),
        Part::Menu => show_menu(hwnd, None),
        // As the logo of the original bar did.
        Part::Grip => show_menu(hwnd, Some(to_screen(hwnd, Rect::default()).left)),
    }
}

/// The Bangla / English key was pressed while another keyboard is active.
fn on_key(hwnd: HWND) {
    let Some(bangla) = with_bar(|b| {
        b.read_state();
        b.shows_bangla()
    }) else {
        return;
    };
    set_bangla(hwnd, !bangla);
}

/// Re-read the state; hide over full-screen programs; redraw if needed.
fn refresh(hwnd: HWND, what: Change) {
    let Some((changed, relayout, visible, was_visible)) = with_bar(|b| {
        let changed = b.read_state();
        b.fullscreen = fullscreen_app_on(hwnd);
        b.sync_key();
        let look = b.look();
        let shown = |p| b.layout.rect(p).is_some();
        let relayout = look.caps != shown(Part::Caps) || look.bijoy != shown(Part::Bijoy);
        let was_visible = b.visible;
        b.visible = b.wants_visible();
        (changed, relayout, b.visible, was_visible)
    }) else {
        return;
    };
    if visible != was_visible {
        if !visible {
            close_hint(hwnd);
        }
        show_window(hwnd, visible);
    } else if visible && what == Change::Foreground {
        // Other always-on-top windows may have covered the bar.
        show_window(hwnd, true);
    }
    start_slide(hwnd);
    if relayout {
        // A warning appears or goes: the bar changes size.
        apply_layout(hwnd);
    } else if changed {
        redraw(hwnd);
        update_tooltips(hwnd);
    }
}

fn exe_stamp() -> Option<(std::path::PathBuf, std::time::SystemTime)> {
    let exe = std::env::current_exe().ok()?;
    let t = std::fs::metadata(&exe).ok()?.modified().ok()?;
    Some((exe, t))
}

/// Was the program replaced by an update (and finished writing)?
fn program_was_updated(exe: &Option<(std::path::PathBuf, std::time::SystemTime)>) -> bool {
    let Some((path, started)) = exe else {
        return false;
    };
    let Ok(now) = std::fs::metadata(path).and_then(|m| m.modified()) else {
        return false;
    };
    now != *started && now.elapsed().is_ok_and(|age| age.as_secs() >= 20)
}

fn on_tick(hwnd: HWND) {
    let (poll_config, updated) = with_bar(|b| {
        b.ticks = b.ticks.wrapping_add(1);
        (
            b.ticks.is_multiple_of(2),
            b.ticks.is_multiple_of(30) && program_was_updated(&b.exe),
        )
    })
    .unwrap_or((false, false));
    if updated {
        log::info!("the program was updated: restarting the floating bar");
        RESTART.with(|r| r.set(true));
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
        return;
    }
    if poll_config && with_bar(|b| b.watcher.poll()).unwrap_or(false) {
        settings_file_changed(hwnd);
    }
    refresh(hwnd, Change::Mode);
    // Give the desktop a moment to settle after sign-in, then point out
    // the switch once.
    let hint_due = with_bar(|b| b.hint_pending && b.ticks >= 2 && b.visible && b.press.is_none());
    if hint_due == Some(true) {
        show_hint(hwnd);
    }
}

fn lparam_point(lparam: LPARAM) -> POINT {
    POINT {
        x: (lparam.0 & 0xffff) as i16 as i32,
        y: ((lparam.0 >> 16) & 0xffff) as i16 as i32,
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    guard_proc("floating bar", || unsafe {
        match msg {
            WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
            WM_SETCURSOR => {
                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                let _ = ScreenToClient(hwnd, &mut pt);
                let part = with_bar(|b| b.layout.part_at(pt.x, pt.y)).flatten();
                let cursor = match part {
                    Some(Part::Grip) | None => IDC_SIZEALL,
                    Some(_) => IDC_HAND,
                };
                if let Ok(c) = LoadCursorW(None, cursor) {
                    SetCursor(Some(c));
                }
                LRESULT(1)
            }
            WM_MOUSEMOVE => {
                on_mouse_move(hwnd, lparam_point(lparam));
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                let busy = with_bar(|b| {
                    b.tracking_leave = false;
                    b.hover = None;
                    b.menu_open || b.press.is_some()
                });
                if busy == Some(false) {
                    allow_tooltips(hwnd, true);
                }
                redraw(hwnd);
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                // The user found the bar: the hint has done its job.
                close_hint(hwnd);
                allow_tooltips(hwnd, false);
                let pt = lparam_point(lparam);
                let mut screen = pt;
                let _ = ClientToScreen(hwnd, &mut screen);
                let mut wr = RECT::default();
                let _ = GetWindowRect(hwnd, &mut wr);
                with_bar(|b| {
                    b.press = Some(Press {
                        part: b.layout.part_at(pt.x, pt.y),
                        start: screen,
                        origin: POINT {
                            x: wr.left,
                            y: wr.top,
                        },
                        dragging: false,
                    });
                });
                SetCapture(hwnd);
                redraw(hwnd);
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let pt = lparam_point(lparam);
                let press = with_bar(|b| b.press.take()).flatten();
                let _ = ReleaseCapture();
                redraw(hwnd);
                match press {
                    Some(p) if p.dragging => {
                        let Some(body) = with_bar(|b| b.layout.body) else {
                            return LRESULT(0);
                        };
                        let r = to_screen(hwnd, body);
                        let (x, y) =
                            clamp_to_screen(r.left, r.top, r.right - r.left, r.bottom - r.top);
                        save_config(|c| c.ui.top_bar_position = Some([x, y]));
                        with_bar(|b| b.watcher.poll());
                        apply_layout(hwnd);
                    }
                    Some(Press {
                        part: Some(part), ..
                    }) if with_bar(|b| b.layout.part_at(pt.x, pt.y)).flatten() == Some(part) => {
                        click(hwnd, part);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_MEASUREITEM if menu::on_measure(lparam) => LRESULT(1),
            WM_DRAWITEM if menu::on_draw(lparam) => LRESULT(1),
            WM_CAPTURECHANGED => {
                with_bar(|b| b.press = None);
                LRESULT(0)
            }
            WM_RBUTTONUP => {
                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                show_menu(hwnd, Some(pt.x));
                LRESULT(0)
            }
            WM_TIMER => {
                match wparam.0 {
                    TIMER_TICK => on_tick(hwnd),
                    TIMER_ACTIVATION => check_activation(hwnd),
                    TIMER_HINT => close_hint(hwnd),
                    TIMER_SLIDE => on_slide(hwnd),
                    TIMER_SETTLE => {
                        let _ = KillTimer(Some(hwnd), TIMER_SETTLE);
                        refresh(hwnd, Change::Mode);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_HOTKEY | WM_APP_KEY => {
                on_key(hwnd);
                LRESULT(0)
            }
            WM_APP_REFRESH => {
                match wparam.0 {
                    1 => refresh(hwnd, Change::Foreground),
                    2 => {
                        if with_bar(|b| b.watcher.poll()).unwrap_or(false) {
                            settings_file_changed(hwnd);
                        }
                    }
                    _ => refresh(hwnd, Change::Mode),
                }
                LRESULT(0)
            }
            WM_APP_SETTINGS => {
                settings_file_changed(hwnd);
                LRESULT(0)
            }
            WM_APP_PART => {
                let r = PARTS
                    .get(wparam.0)
                    .and_then(|p| with_bar(|b| b.layout.rect(*p)).flatten());
                LRESULT(match r {
                    Some(r) => {
                        let r = to_screen(hwnd, r);
                        let (x, y) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
                        (y as isize) << 16 | (x as isize & 0xffff)
                    }
                    None => -1,
                })
            }
            WM_DPICHANGED | WM_DISPLAYCHANGE | WM_SETTINGCHANGE => {
                apply_layout(hwnd);
                LRESULT(0)
            }
            WM_ENDSESSION => {
                // Signing out, or an installer closing the bar.
                if wparam.0 != 0 {
                    let _ = DestroyWindow(hwnd);
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                close_hint(hwnd);
                with_bar(|b| b.key.release(hwnd));
                BAR_HWND.with(|h| h.set(HWND::default()));
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    })
}

fn on_mouse_move(hwnd: HWND, pt: POINT) {
    let mut screen = pt;
    unsafe {
        let _ = ClientToScreen(hwnd, &mut screen);
    }
    // A shaky click must not turn into a drag.
    let threshold = (10.0 * dpi(hwnd) as f32 / 96.0).round() as i32;
    let Some((changed, move_to)) = with_bar(|b| {
        if !b.tracking_leave {
            b.tracking_leave = true;
            let mut tme = TRACKMOUSEEVENT {
                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: hwnd,
                dwHoverTime: 0,
            };
            unsafe {
                let _ = TrackMouseEvent(&mut tme);
            }
        }
        let mut changed = false;
        let mut move_to = None;
        if let Some(p) = b.press.as_mut() {
            let dx = screen.x - p.start.x;
            let dy = screen.y - p.start.y;
            if !p.dragging && (dx.abs() > threshold || dy.abs() > threshold) {
                p.dragging = true;
                changed = true;
            }
            if p.dragging {
                move_to = Some((p.origin.x + dx, p.origin.y + dy));
            }
        }
        let hover = b.layout.part_at(pt.x, pt.y);
        if hover != b.hover {
            b.hover = hover;
            changed = true;
        }
        (changed, move_to)
    }) else {
        return;
    };
    if let Some((x, y)) = move_to {
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                None,
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
    if changed {
        redraw(hwnd);
    }
}

// ---------------------------------------------------------------------------
// The one-time hint

/// Point at the switch for a few seconds, never covering it. Shown once per
/// user: remembered in the settings file.
fn show_hint(bar: HWND) {
    let Some((title, detail, look, layout)) = with_bar(|b| {
        b.hint_pending = false;
        let w = b.words();
        let key = b.cfg().ui.toggle_shortcut.trim();
        let title = w.pick(
            "বাংলা আর ইংরেজি এখানে বদলান",
            "Switch between Bangla and English here",
        );
        let detail = match (key.is_empty(), w.bn) {
            (true, _) => String::new(),
            (false, true) => format!("কিবোর্ডের {key} চাপলেও হবে"),
            (false, false) => format!("The {key} key does it too"),
        };
        (title, detail, b.look(), b.layout.clone())
    }) else {
        return;
    };
    save_config(|c| c.ui.top_bar_hint_shown = true);
    // Our own change: do not reload because of it.
    with_bar(|b| b.watcher.poll());

    let bar_rc = to_screen(bar, layout.body);
    let wa = work_area(&bar_rc);
    let mut bubble = Bubble {
        title,
        detail: &detail,
        dpi: look.dpi,
        size: look.size,
        high_contrast: look.high_contrast,
        below: true,
    };
    let (w, h) = bubble.measure();
    let reach = (h + bubble.arrow_height()) as i32 + 2;
    bubble.below = bar_rc.bottom + reach <= wa.bottom;
    // The arrow points between the two languages.
    let target = layout
        .rect(Part::English)
        .map_or(bar_rc.left, |r| bar_rc.left + (r.x - layout.body.x) as i32);
    let x = (target - w as i32 / 2)
        .min(wa.right - w as i32)
        .max(wa.left);
    let Some(mut drawn) = bubble.draw((target - x) as f32) else {
        return;
    };
    let y = if bubble.below {
        bar_rc.bottom + 2 + bubble.arrow_height() as i32
    } else {
        bar_rc.top - reach
    };
    unsafe {
        let hinst = GetModuleHandleW(PCWSTR::null()).ok().map(|h| h.into());
        let Ok(hint) = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED,
            HINT_CLASS,
            PCWSTR::null(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            Some(bar),
            None,
            hinst,
            None,
        ) else {
            return;
        };
        let at = (x - drawn.body.x as i32, y - drawn.body.y as i32);
        drawn.canvas.present(hint, Some(at));
        show_window(hint, true);
        with_bar(|b| b.hint = hint);
        SetTimer(Some(bar), TIMER_HINT, HINT_MS, None);
    }
    log::info!("showed the first-run hint");
}

fn close_hint(bar: HWND) {
    let Some(hint) = with_bar(|b| std::mem::take(&mut b.hint)) else {
        return;
    };
    if hint.0.is_null() {
        return;
    }
    unsafe {
        let _ = KillTimer(Some(bar), TIMER_HINT);
        let _ = DestroyWindow(hint);
    }
}

unsafe extern "system" fn hint_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    guard_proc("floating bar hint", || unsafe {
        match msg {
            WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
            WM_LBUTTONDOWN | WM_RBUTTONDOWN => {
                // Clicked away: hide now (the bar's timer cleans up).
                let _ = ShowWindow(hwnd, SW_HIDE);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    })
}

unsafe extern "system" fn on_foreground_changed(
    _hook: HWINEVENTHOOK,
    _event: u32,
    _hwnd: HWND,
    _idobject: i32,
    _idchild: i32,
    _thread: u32,
    _time: u32,
) {
    post_refresh(Change::Foreground);
}

/// The installer turns the keyboard on only for the Windows user who
/// installed it. On a shared family computer every other user starts with
/// the bar but without the keyboard: on their first start (no settings file
/// yet), turn it on for them once. Someone who removes it later is left
/// alone, because by then their settings file exists.
fn enable_keyboard_for_new_user() {
    if !register::is_installed() || register::is_enabled_for_current_user() {
        return;
    }
    match register::enable_for_current_user() {
        Ok(()) => log::info!("first start for this user: turned the Avro keyboard on"),
        Err(e) => log::warn!("could not turn the Avro keyboard on for this user: {e}"),
    }
}

/// Run the floating bar until it is closed. Returns the exit code.
/// `at_sign_in`: started by Windows at sign-in (the installer's `Run`
/// entry), which the user can turn off in the settings.
pub fn run(at_sign_in: bool) -> i32 {
    unsafe {
        // One bar per sign-in: a second start just shows the first one.
        let mutex: Option<HANDLE> = CreateMutexW(None, false, MUTEX).ok();
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(h) = FindWindowW(CLASS, PCWSTR::null())
                && !h.0.is_null()
            {
                let _ = PostMessageW(Some(h), WM_APP_SETTINGS, WPARAM(0), LPARAM(0));
            }
            return 0;
        }

        // No settings file yet: the first start for this Windows user.
        let first_run = Config::modified().is_none();
        let watcher = ConfigWatcher::new();
        if !is_wanted(watcher.config()) {
            log::info!("the floating bar and its key are turned off");
            return 0;
        }
        if at_sign_in && !watcher.config().ui.start_with_windows {
            log::info!("not starting with Windows (turned off in the settings)");
            return 0;
        }

        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        if first_run {
            enable_keyboard_for_new_user();
        }
        let Ok(hinst) = GetModuleHandleW(PCWSTR::null()) else {
            return 1;
        };
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            // A double click counts as one click.
            style: CS_DBLCLKS,
            lpfnWndProc: Some(wndproc),
            hInstance: hinst.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        let hint_wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(hint_proc),
            hInstance: hinst.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: HINT_CLASS,
            ..Default::default()
        };
        RegisterClassExW(&hint_wc);
        let hint_pending = !watcher.config().ui.top_bar_hint_shown;
        let Ok(hwnd) = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED,
            CLASS,
            w!("Avro Keyboard Revived"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(hinst.into()),
            None,
        ) else {
            log::error!("could not create the floating bar");
            return 1;
        };
        BAR_HWND.with(|h| h.set(hwnd));

        let tsf = match Tsf::new() {
            Ok(t) => Some(t),
            Err(e) => {
                log::warn!("text services are not available: {e}");
                None
            }
        };
        let tooltip = create_tooltip(hwnd);
        BAR.with(|b| {
            *b.borrow_mut() = Some(Bar {
                hwnd,
                tooltip,
                tsf,
                watcher,
                layout: Layout::default(),
                hover: None,
                press: None,
                tracking_leave: false,
                menu_open: false,
                tooltips_on: true,
                keyboard_bangla: false,
                off_since: None,
                mode_bangla: true,
                at: 0.0,
                slide: None,
                fullscreen: false,
                visible: false,
                switching: None,
                ticks: 0,
                exe: exe_stamp(),
                caps_lock: false,
                key: GlobalKey::default(),
                hint_pending,
                hint: HWND::default(),
            })
        });
        with_bar(|b| {
            b.read_state();
            b.at = if b.shows_bangla() { 0.0 } else { 1.0 };
            b.sync_key();
        });
        apply_layout(hwnd);

        let hook = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(on_foreground_changed),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        SetTimer(Some(hwnd), TIMER_TICK, 1000, None);
        log::info!("floating bar started");

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        if !hook.is_invalid() {
            let _ = UnhookWinEvent(hook);
        }
        // Release the TSF objects before COM goes away.
        drop(BAR.with(|b| b.borrow_mut().take()));
        if com {
            CoUninitialize();
        }
        if RESTART.with(|r| r.get()) {
            if let Some(m) = mutex {
                let _ = CloseHandle(m);
            }
            if let Ok(exe) = std::env::current_exe()
                && let Err(e) = std::process::Command::new(exe).arg("--topbar").spawn()
            {
                log::warn!("could not restart the floating bar: {e}");
            }
        }
        0
    }
}

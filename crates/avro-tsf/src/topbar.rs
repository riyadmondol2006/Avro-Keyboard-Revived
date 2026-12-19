//! The floating bar (the classic Avro "Top Bar", rebuilt).
//!
//! A small always-on-top bar that shows, in big letters, whether typing
//! gives **বাংলা** or **English**, and switches with one click — even when
//! the Avro keyboard is not the active keyboard yet (it switches to it).
//! Next to it: the typing style (with a menu to change it), the settings
//! button and a button to make the bar smaller. It can be dragged anywhere
//! and remembers its place; right-click (or click the logo) for a menu.
//!
//! It runs as its own small process, `AvroKeyboardRevived.exe --topbar`,
//! started at sign-in. It never takes the keyboard focus away from the
//! program being typed in (`WS_EX_NOACTIVATE`), hides itself while a video
//! or game is full screen, warns when Caps Lock is on (it changes the
//! Bangla letters), and uses no CPU while idle apart from a cheap
//! once-a-second check. The first time it starts for a user it points out
//! the বাংলা / English button once.
//!
//! The Bangla/English mode is the TSF global compartment the text service
//! uses ([`COMPARTMENT_MODE`]), so the bar and every program always agree.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::OnceLock;

use avro_core::PHONETIC_LAYOUT_ID;
use avro_shared::config::ConfigWatcher;
use avro_shared::{Config, UiLanguage};
use windows::Win32::Foundation::{
    COLORREF, CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, LRESULT,
    POINT, RECT, WPARAM,
};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoUninitialize,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::Controls::{
    ICC_WIN95_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx, TOOLTIPS_CLASSW, TTF_SUBCLASS,
    TTM_ADDTOOLW, TTM_DELTOOLW, TTM_SETMAXTIPWIDTH, TTS_ALWAYSTIP, TTS_NOPREFIX, TTTOOLINFOW,
    WM_MOUSELEAVE,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, GetKeyboardLayout, GetKeyboardLayoutList, HKL, ReleaseCapture, SetCapture,
    TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_CAPITAL,
};
use windows::Win32::UI::TextServices::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{GUID, HRESULT, Interface, PCWSTR, PWSTR, implement, s, w};

use crate::candidate::{
    create_font, dpi, draw_text, fill, make_font, palette, rgb, text_size, work_area,
};
use crate::guids::{
    CLSID_TEXT_SERVICE, COMPARTMENT_MODE, COMPARTMENT_RELOAD, LANGID_BN_BD, LANGID_BN_IN,
};
use crate::register::{self, PROFILES};
use crate::service::{MODE_BANGLA, MODE_ENGLISH};
use crate::util::{guard_proc, variant_as_i4, variant_i4, wide_z};

const CLASS: PCWSTR = w!("AvroRevivedTopBar");
const HINT_CLASS: PCWSTR = w!("AvroRevivedTopBarHint");
const MUTEX: PCWSTR = w!("Local\\AvroKeyboardRevived.TopBar");

/// Re-read the mode / keyboard. `wparam` 1 = the foreground window changed.
const WM_APP_REFRESH: u32 = WM_APP + 1;
/// Sent by a second `--topbar` launch: make sure the bar is visible.
pub const WM_APP_SHOW: u32 = WM_APP + 2;

const TIMER_TICK: usize = 1;
const TIMER_ACTIVATION: usize = 2;
const TIMER_HINT: usize = 3;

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

/// Ask a running bar to close (used when the user turns it off).
pub fn close_running() {
    unsafe {
        if let Ok(h) = FindWindowW(CLASS, PCWSTR::null())
            && !h.0.is_null()
        {
            let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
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

fn post_refresh(foreground_changed: bool) {
    let hwnd = BAR_HWND.with(|h| h.get());
    if !hwnd.0.is_null() {
        unsafe {
            let _ = PostMessageW(
                Some(hwnd),
                WM_APP_REFRESH,
                WPARAM(foreground_changed as usize),
                LPARAM(0),
            );
        }
    }
}

impl ITfCompartmentEventSink_Impl for Sink_Impl {
    fn OnChange(&self, _rguid: *const GUID) -> windows_core::Result<()> {
        post_refresh(false);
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
        post_refresh(false);
        Ok(())
    }
}

struct Tsf {
    tm: ITfThreadMgr,
    client: u32,
    mode: ITfCompartment,
    reload: Option<ITfCompartment>,
    mode_cookie: u32,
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
            let sink: ITfCompartmentEventSink = Sink.into();
            let mode_cookie = mode
                .cast::<ITfSource>()
                .and_then(|s| s.AdviseSink(&ITfCompartmentEventSink::IID, &sink))
                .unwrap_or(TF_INVALID_COOKIE);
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
                mode_cookie,
                profile_cookie,
            })
        }
    }

    /// The shared mode is Bangla (an unset value means Bangla too).
    fn mode_is_bangla(&self) -> bool {
        let v = unsafe { self.mode.GetValue().ok() };
        v.and_then(|v| variant_as_i4(&v)) != Some(MODE_ENGLISH)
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
            if self.mode_cookie != TF_INVALID_COOKIE
                && let Ok(s) = self.mode.cast::<ITfSource>()
            {
                let _ = s.UnadviseSink(self.mode_cookie);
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

/// Language of the keyboard used by the window the user is typing in.
fn foreground_keyboard(bar: HWND) -> Option<u32> {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() || fg == bar {
            return None;
        }
        let mut pid = 0u32;
        let tid = GetWindowThreadProcessId(fg, Some(&mut pid));
        if tid == 0 || pid == std::process::id() {
            return None;
        }
        Some(GetKeyboardLayout(tid).0 as usize as u32)
    }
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
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP,
        MAPVK_VK_TO_VSC, MapVirtualKeyW, SendInput, VIRTUAL_KEY, VK_LMENU, VK_LSHIFT,
    };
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
    log::info!("pressing left Alt + Shift");
    unsafe {
        SendInput(&keys, std::mem::size_of::<INPUT>() as i32);
    }
}

/// Make sure the Avro keyboard is in the user's keyboards (adding it if
/// needed) and return its entries in the user's keyboard list, best first.
fn prepare_avro_keyboard() -> Vec<HKL> {
    if enabled_avro_profile().is_none() {
        log::info!("the Avro keyboard is not in the user's keyboards: adding it");
        if let Err(e) = register::enable_for_current_user() {
            log::warn!("could not add the keyboard: {e}");
        }
    }
    avro_languages(true);
    avro_keyboard_entries()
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
///
/// Which one Windows accepts depends on the machine (seen on CI: some
/// accept only the Bangladesh entry, others only the India one), so the bar
/// tries them in turn and checks each time.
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Logo,
    Mode,
    Layout,
    Settings,
    Size,
    /// The amber "Caps Lock" warning (only while it is on in Bangla).
    Caps,
}

/// Number of [`Part`]s (tooltip ids are 1 ..= this).
const PART_COUNT: usize = 6;

/// Label of the Caps Lock warning (the name printed on the key).
const CAPS_LABEL: &str = "Caps Lock";

struct Press {
    part: Option<Part>,
    start: POINT,
    origin: POINT,
    dragging: bool,
}

struct Bar {
    hwnd: HWND,
    tooltip: HWND,
    tsf: Option<Tsf>,
    watcher: ConfigWatcher,
    parts: Vec<(Part, RECT)>,
    size: (i32, i32),
    hover: Option<Part>,
    press: Option<Press>,
    tracking_leave: bool,
    /// The Avro (or another Bangla) keyboard is active where the user types.
    keyboard_bangla: bool,
    mode_bangla: bool,
    hidden_for_fullscreen: bool,
    /// After asking to switch keyboards: the window, to re-check it.
    pending_activation: HWND,
    /// The Avro keyboard entries still to try if the window did not take
    /// the one asked for.
    pending_keyboards: Vec<HKL>,
    /// Then: how many more times to press the language keys.
    hotkey_presses: u32,
    ticks: u32,
    /// The program file and its time when the bar started: a newer file
    /// means an automatic update replaced it.
    exe: Option<(std::path::PathBuf, std::time::SystemTime)>,
    icon: Option<(i32, HICON)>,
    /// Caps Lock is on (checked every second).
    caps_lock: bool,
    /// The "Caps Lock" warning is part of the current layout.
    caps_shown: bool,
    /// The one-time "click here" hint is still to be shown.
    hint_pending: bool,
    /// The hint window, while it is up.
    hint: HWND,
}

thread_local! {
    static BAR: RefCell<Option<Bar>> = const { RefCell::new(None) };
    static BAR_HWND: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    static SYMBOL_FONTS: RefCell<HashMap<i32, HFONT>> = RefCell::new(HashMap::new());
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

    /// Size units: pixels at the screen's DPI and the user's text size.
    fn unit(&self) -> f32 {
        dpi(self.hwnd) as f32 / 96.0 * self.cfg().ui.text_size.scale()
    }

    fn label_points(&self) -> f32 {
        11.0 * self.cfg().ui.text_size.scale()
    }

    /// Re-read the mode and the active keyboard. Returns true if what the
    /// bar shows changed.
    fn read_state(&mut self) -> bool {
        let before = (self.shows_bangla(), self.keyboard_bangla, self.caps_lock);
        self.caps_lock = unsafe { GetKeyState(VK_CAPITAL.0 as i32) & 1 != 0 };
        // While a keyboard switch is on its way, trust it (checked again
        // shortly by `check_activation`).
        if self.pending_activation.0.is_null()
            && let Some(hkl) = foreground_keyboard(self.hwnd)
        {
            self.keyboard_bangla = is_avro_hkl(hkl);
        }
        if let Some(t) = &self.tsf {
            self.mode_bangla = t.mode_is_bangla();
        }
        before != (self.shows_bangla(), self.keyboard_bangla, self.caps_lock)
    }

    /// Show the Caps Lock warning? Only when it matters: typing Bangla.
    fn wants_caps_warning(&self) -> bool {
        self.caps_lock && self.shows_bangla()
    }

    fn caps_points(&self) -> f32 {
        self.label_points() * 0.85
    }

    /// Compute the size of the bar and where each button is.
    fn layout(&mut self) {
        let u = self.unit();
        let px = |v: f32| (v * u).round() as i32;
        let d = dpi(self.hwnd);
        let compact = self.cfg().ui.top_bar_compact;
        let bn = self.words().bn;
        let layout_text = layout_label(&self.cfg().typing.layout, bn);
        let (mode_w, text_h, layout_w, caps_w) = unsafe {
            let hdc = GetDC(Some(self.hwnd));
            let bold = make_font(self.label_points(), d, true, true);
            let font = make_font(self.label_points(), d, true, false);
            let caps = make_font(self.caps_points(), d, false, true);
            let (bw, bh) = text_size(hdc, bold, "বাংলা");
            let (ew, eh) = text_size(hdc, bold, "English");
            let (lw, lh) = text_size(hdc, font, &layout_text);
            let (cw, _) = text_size(hdc, caps, CAPS_LABEL);
            ReleaseDC(Some(self.hwnd), hdc);
            (bw.max(ew), bh.max(eh).max(lh), lw, cw)
        };
        let inset = px(4.0);
        let gap = px(3.0);
        let inner_h = text_h + px(6.0);
        let h = inner_h + 2 * inset;
        let mut x = inset;
        let mut parts = Vec::new();
        let mut add = |part: Part, w: i32, parts: &mut Vec<(Part, RECT)>| {
            parts.push((
                part,
                RECT {
                    left: x,
                    top: inset,
                    right: x + w,
                    bottom: inset + inner_h,
                },
            ));
            x += w + gap;
        };
        add(Part::Logo, inner_h, &mut parts);
        add(Part::Mode, mode_w + px(28.0), &mut parts);
        if self.caps_shown {
            add(Part::Caps, caps_w + px(14.0), &mut parts);
        }
        if !compact {
            add(Part::Layout, layout_w + px(34.0), &mut parts);
            add(Part::Settings, inner_h, &mut parts);
        }
        // At least as wide as it is tall: an easy target for unsteady hands.
        add(Part::Size, inner_h.max(px(20.0)), &mut parts);
        let w = x - gap + inset;
        self.parts = parts;
        self.size = (w, h);
    }

    fn part_at(&self, x: i32, y: i32) -> Option<Part> {
        self.parts
            .iter()
            .find(|(_, r)| x >= r.left && x < r.right && y >= r.top && y < r.bottom)
            .map(|(p, _)| *p)
    }

    fn tooltip_text(&self, part: Part) -> String {
        let w = self.words();
        let key = self.cfg().ui.toggle_shortcut.trim().to_string();
        match part {
            Part::Logo => w
                .pick(
                    "Avro Keyboard Revived\nটেনে যেকোনো জায়গায় সরাতে পারেন।\nআরও কাজের জন্য এখানে ক্লিক করুন।",
                    "Avro Keyboard Revived\nDrag to move the bar anywhere.\nClick here for more.",
                )
                .to_string(),
            Part::Mode => {
                if self.shows_bangla() {
                    let mut s = w
                        .pick(
                            "এখন বাংলা লেখা হচ্ছে।\nইংরেজি লিখতে এখানে ক্লিক করুন",
                            "Typing Bangla now.\nClick here to type English",
                        )
                        .to_string();
                    if !key.is_empty() {
                        s += &if w.bn {
                            format!(", বা {key} চাপুন")
                        } else {
                            format!(", or press {key}")
                        };
                    }
                    s + w.pick("।", ".")
                } else if self.keyboard_bangla {
                    let mut s = w
                        .pick(
                            "এখন ইংরেজি লেখা হচ্ছে।\nবাংলা লিখতে এখানে ক্লিক করুন",
                            "Typing English now.\nClick here to type Bangla",
                        )
                        .to_string();
                    if !key.is_empty() {
                        s += &if w.bn {
                            format!(", বা {key} চাপুন")
                        } else {
                            format!(", or press {key}")
                        };
                    }
                    s + w.pick("।", ".")
                } else {
                    w.pick(
                        "এখন ইংরেজি লেখা হচ্ছে।\nবাংলা লিখতে এখানে ক্লিক করুন।",
                        "Typing English now.\nClick here to type Bangla.",
                    )
                    .to_string()
                }
            }
            Part::Layout => {
                let name = layout_label(&self.cfg().typing.layout, w.bn);
                if w.bn {
                    format!("লেখার ধরন: {name}\nবদলাতে ক্লিক করুন।")
                } else {
                    format!("Typing style: {name}\nClick to change it.")
                }
            }
            Part::Settings => w
                .pick("সেটিংস ও সাহায্য খুলুন", "Open settings and help")
                .to_string(),
            Part::Size => {
                if self.cfg().ui.top_bar_compact {
                    w.pick("সব বোতাম দেখান", "Show all buttons").to_string()
                } else {
                    w.pick("বার ছোট করুন", "Make the bar smaller").to_string()
                }
            }
            Part::Caps => w
                .pick(
                    "Caps Lock চালু আছে।\nএতে বাংলা অক্ষর বদলে যায় (ami লিখলে আমী হয়)।\nবন্ধ করতে কিবোর্ডের Caps Lock বোতামটি একবার চাপুন।",
                    "Caps Lock is on.\nIt changes the Bangla letters (ami gives আমী).\nPress the Caps Lock key once to turn it off.",
                )
                .to_string(),
        }
    }

    /// (tool id, rect, text) for every button: used to rebuild tooltips.
    fn tooltips(&self) -> Vec<(usize, RECT, String)> {
        self.parts
            .iter()
            .map(|(p, r)| (*p as usize + 1, *r, self.tooltip_text(*p)))
            .collect()
    }

    /// Where the bar goes: the saved place if it is still on a screen,
    /// else bottom-right above the taskbar, near the clock.
    fn position(&self) -> (i32, i32) {
        let (w, h) = self.size;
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
        default_position(w, h, self.unit())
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

fn default_position(w: i32, h: i32, unit: f32) -> (i32, i32) {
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
    let margin = (10.0 * unit).round() as i32;
    (wa.right - w - margin, wa.bottom - h - margin)
}

fn symbol_font(points: f32, dpi: i32) -> HFONT {
    let height = -((points * dpi as f32 / 72.0).round() as i32);
    SYMBOL_FONTS.with(|f| {
        *f.borrow_mut()
            .entry(height)
            .or_insert_with(|| create_font(height, "Segoe UI Symbol", false))
    })
}

fn load_logo(size: i32) -> Option<HICON> {
    unsafe {
        let hinst = GetModuleHandleW(PCWSTR::null()).ok()?;
        let h = LoadImageW(
            Some(hinst.into()),
            PCWSTR(100 as *const u16),
            IMAGE_ICON,
            size,
            size,
            LR_DEFAULTCOLOR,
        )
        .ok()?;
        Some(HICON(h.0))
    }
}

/// Apply the computed size: move/resize, round the corners, rebuild the
/// tooltips. Must be called without the state borrowed (it sends
/// messages to the window).
fn apply_layout(hwnd: HWND, show: bool) {
    // The hint points at the old place of the button.
    close_hint(hwnd);
    let Some((x, y, w, h, radius, tooltip, tips, hidden, points)) = with_bar(|b| {
        b.caps_shown = b.wants_caps_warning();
        b.layout();
        let (x, y) = if b.press.as_ref().is_some_and(|p| p.dragging) {
            // Being dragged (e.g. onto a screen with another DPI): stay
            // under the mouse.
            let mut wr = RECT::default();
            unsafe {
                let _ = GetWindowRect(hwnd, &mut wr);
            }
            (wr.left, wr.top)
        } else {
            b.position()
        };
        let r = (8.0 * b.unit()).round() as i32;
        (
            x,
            y,
            b.size.0,
            b.size.1,
            r,
            b.tooltip,
            b.tooltips(),
            b.hidden_for_fullscreen,
            b.label_points(),
        )
    }) else {
        return;
    };
    unsafe {
        let flags = if show && !hidden {
            SWP_NOACTIVATE | SWP_SHOWWINDOW
        } else {
            SWP_NOACTIVATE
        };
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), x, y, w, h, flags);
        let rgn = CreateRoundRectRgn(0, 0, w + 1, h + 1, radius, radius);
        // The window owns the region from now on.
        SetWindowRgn(hwnd, Some(rgn), true);
        let _ = InvalidateRect(Some(hwnd), None, false);
        if !tooltip.0.is_null() {
            let font = make_font(points, dpi(hwnd), true, false);
            SendMessageW(
                tooltip,
                WM_SETFONT,
                Some(WPARAM(font.0 as usize)),
                Some(LPARAM(0)),
            );
        }
    }
    set_tooltips(hwnd, tooltip, &tips);
}

fn set_tooltips(hwnd: HWND, tooltip: HWND, tips: &[(usize, RECT, String)]) {
    if tooltip.0.is_null() {
        return;
    }
    // TTTOOLINFOW without `lpReserved`: accepted by every comctl32 version.
    let size = std::mem::size_of::<TTTOOLINFOW>() - std::mem::size_of::<*mut core::ffi::c_void>();
    unsafe {
        for id in 1..=PART_COUNT {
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

fn create_tooltip(hwnd: HWND, points: f32) -> HWND {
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
        let d = dpi(hwnd);
        SendMessageW(
            tt,
            TTM_SETMAXTIPWIDTH,
            Some(WPARAM(0)),
            Some(LPARAM((420 * d / 96) as isize)),
        );
        let font = make_font(points, d, true, false);
        SendMessageW(
            tt,
            WM_SETFONT,
            Some(WPARAM(font.0 as usize)),
            Some(LPARAM(0)),
        );
        tt
    }
}

// ---------------------------------------------------------------------------
// Painting

fn round_rect(
    hdc: HDC,
    rc: &RECT,
    radius: i32,
    fill_color: COLORREF,
    border: Option<(COLORREF, i32)>,
) {
    unsafe {
        let brush = CreateSolidBrush(fill_color);
        let pen = match border {
            Some((c, w)) => CreatePen(PS_SOLID, w.max(1), c),
            None => CreatePen(PS_NULL, 0, fill_color),
        };
        let ob = SelectObject(hdc, brush.into());
        let op = SelectObject(hdc, pen.into());
        let _ = RoundRect(hdc, rc.left, rc.top, rc.right, rc.bottom, radius, radius);
        SelectObject(hdc, ob);
        SelectObject(hdc, op);
        let _ = DeleteObject(brush.into());
        let _ = DeleteObject(pen.into());
    }
}

fn triangle_down(hdc: HDC, cx: i32, cy: i32, size: i32, color: COLORREF) {
    unsafe {
        let brush = CreateSolidBrush(color);
        let pen = CreatePen(PS_SOLID, 1, color);
        let ob = SelectObject(hdc, brush.into());
        let op = SelectObject(hdc, pen.into());
        let pts = [
            POINT {
                x: cx - size,
                y: cy - size / 2,
            },
            POINT {
                x: cx + size,
                y: cy - size / 2,
            },
            POINT {
                x: cx,
                y: cy + size / 2 + 1,
            },
        ];
        let _ = Polygon(hdc, &pts);
        SelectObject(hdc, ob);
        SelectObject(hdc, op);
        let _ = DeleteObject(brush.into());
        let _ = DeleteObject(pen.into());
    }
}

const GREEN: (u8, u8, u8) = (11, 122, 85);
const GREEN_HOVER: (u8, u8, u8) = (14, 143, 100);

fn paint(hwnd: HWND) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut rc = RECT::default();
        let _ = GetClientRect(hwnd, &mut rc);
        let mem = CreateCompatibleDC(Some(hdc));
        let bmp = CreateCompatibleBitmap(hdc, rc.right.max(1), rc.bottom.max(1));
        let old_bmp = SelectObject(mem, bmp.into());
        let painted = with_bar(|b| paint_bar(b, mem, &rc)).is_some();
        if painted {
            let _ = BitBlt(hdc, 0, 0, rc.right, rc.bottom, Some(mem), 0, 0, SRCCOPY);
        } else {
            // Busy (re-entrant paint): try again in a moment.
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
        SelectObject(mem, old_bmp);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem);
        let _ = EndPaint(hwnd, &ps);
    }
}

fn paint_bar(b: &mut Bar, hdc: HDC, rc: &RECT) {
    let hc = b.cfg().ui.high_contrast;
    let pal = palette(hc);
    let u = b.unit();
    let px = |v: f32| ((v * u).round() as i32).max(1);
    let d = dpi(b.hwnd);
    let pts = b.label_points();
    let bold = make_font(pts, d, true, true);
    let font = make_font(pts, d, true, false);
    let radius = px(8.0);
    let hover_bg = if hc {
        rgb(40, 40, 40)
    } else {
        rgb(230, 242, 236)
    };
    let pressed = b
        .press
        .as_ref()
        .and_then(|p| (!p.dragging).then_some(p.part))
        .flatten();

    // Background and border.
    fill(hdc, rc, pal.bg);
    let border = RECT {
        right: rc.right - 1,
        bottom: rc.bottom - 1,
        ..*rc
    };
    round_rect(hdc, &border, radius, pal.bg, Some((pal.border, px(1.5))));

    let bangla = b.shows_bangla();
    let parts = b.parts.clone();
    for (part, r) in parts {
        let hot = b.hover == Some(part) || pressed == Some(part);
        match part {
            Part::Logo => {
                if hot {
                    round_rect(hdc, &r, radius, hover_bg, None);
                }
                let size = ((r.bottom - r.top) as f32 * 0.78) as i32;
                let icon = match b.icon {
                    Some((s, i)) if s == size => Some(i),
                    _ => {
                        let i = load_logo(size);
                        if let Some((_, old)) = b.icon.take() {
                            unsafe {
                                let _ = DestroyIcon(old);
                            }
                        }
                        b.icon = i.map(|i| (size, i));
                        i
                    }
                };
                let x = r.left + (r.right - r.left - size) / 2;
                let y = r.top + (r.bottom - r.top - size) / 2;
                match icon {
                    Some(i) => unsafe {
                        let _ = DrawIconEx(hdc, x, y, i, size, size, 0, None, DI_NORMAL);
                    },
                    None => {
                        let (g0, g1, g2) = GREEN;
                        round_rect(hdc, &r, radius, rgb(g0, g1, g2), None);
                        draw_text(hdc, bold, rgb(255, 255, 255), "অ", &r, DT_CENTER);
                    }
                }
            }
            Part::Mode => {
                let (bg, fg, edge) = if hc {
                    if bangla {
                        (rgb(255, 255, 0), rgb(0, 0, 0), None)
                    } else {
                        (
                            rgb(0, 0, 0),
                            rgb(255, 255, 255),
                            Some((rgb(255, 255, 255), px(1.5))),
                        )
                    }
                } else if bangla {
                    let (r0, g0, b0) = if hot { GREEN_HOVER } else { GREEN };
                    (rgb(r0, g0, b0), rgb(255, 255, 255), None)
                } else if hot {
                    (
                        rgb(218, 226, 222),
                        rgb(26, 26, 26),
                        Some((rgb(150, 160, 156), px(1.0))),
                    )
                } else {
                    (
                        rgb(236, 240, 238),
                        rgb(26, 26, 26),
                        Some((rgb(170, 180, 176), px(1.0))),
                    )
                };
                round_rect(hdc, &r, radius, bg, edge);
                let text = if bangla { "বাংলা" } else { "English" };
                draw_text(hdc, bold, fg, text, &r, DT_CENTER);
            }
            Part::Layout => {
                if hot {
                    round_rect(hdc, &r, radius, hover_bg, None);
                }
                let name = layout_label(&b.cfg().typing.layout, b.words().bn);
                let tr = RECT {
                    left: r.left + px(8.0),
                    right: r.right - px(20.0),
                    ..r
                };
                draw_text(hdc, font, pal.text, &name, &tr, DT_LEFT);
                let cy = (r.top + r.bottom) / 2;
                triangle_down(hdc, r.right - px(11.0), cy, px(4.0), pal.dim);
            }
            Part::Settings => {
                if hot {
                    round_rect(hdc, &r, radius, hover_bg, None);
                }
                let sym = symbol_font(pts * 1.15, d);
                draw_text(
                    hdc,
                    sym,
                    if hot { pal.text } else { pal.dim },
                    "\u{2699}",
                    &r,
                    DT_CENTER,
                );
            }
            Part::Size => {
                if hot {
                    round_rect(hdc, &r, radius, hover_bg, None);
                }
                let glyph = if b.cfg().ui.top_bar_compact {
                    "\u{203A}"
                } else {
                    "\u{2039}"
                };
                let f = make_font(pts * 1.2, d, false, true);
                draw_text(hdc, f, pal.dim, glyph, &r, DT_CENTER);
            }
            Part::Caps => {
                let (bg, fg, edge) = if hc {
                    (rgb(0, 0, 0), rgb(255, 255, 0), rgb(255, 255, 0))
                } else {
                    (rgb(255, 193, 7), rgb(51, 34, 0), rgb(176, 112, 0))
                };
                round_rect(hdc, &r, radius, bg, Some((edge, px(1.5))));
                let f = make_font(b.caps_points(), d, false, true);
                draw_text(hdc, f, fg, CAPS_LABEL, &r, DT_CENTER);
            }
        }
    }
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

/// Re-read the settings file (after we or the settings window changed it).
fn reload_config(hwnd: HWND) {
    let Some(show) = with_bar(|b| {
        b.watcher.poll();
        b.cfg().ui.show_top_bar
    }) else {
        return;
    };
    if !show {
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
        return;
    }
    apply_layout(hwnd, true);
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
    let Some((keyboard_bangla, has_tsf)) = with_bar(|b| (b.keyboard_bangla, b.tsf.is_some()))
    else {
        return;
    };
    log::info!(
        "switching to {} (the Bangla keyboard is {})",
        if bangla { "Bangla" } else { "English" },
        if keyboard_bangla { "on" } else { "off" }
    );
    if bangla && !keyboard_bangla {
        let fg = unsafe { GetForegroundWindow() };
        log::info!("the window's keyboard: {:08x}", window_hkl(fg));
        let mut entries = prepare_avro_keyboard();
        if entries.is_empty() {
            log::warn!("the Avro keyboard is not in the user's keyboard list");
            // Not installed properly: the settings window explains and
            // offers a one-click fix.
            open_settings();
            return;
        }
        request_keyboard(fg, entries.remove(0));
        // Enough presses to go once round every language in the list.
        let presses = unsafe { GetKeyboardLayoutList(None) }.clamp(1, 6) as u32;
        with_bar(|b| {
            b.pending_activation = fg;
            b.pending_keyboards = entries;
            b.hotkey_presses = presses;
        });
        unsafe {
            SetTimer(Some(hwnd), TIMER_ACTIVATION, 800, None);
        }
    }
    if has_tsf {
        with_bar(|b| {
            if let Some(t) = &b.tsf {
                t.set_mode(bangla);
            }
            // Show the new state at once; the next check confirms it.
            b.mode_bangla = bangla;
            if bangla {
                b.keyboard_bangla = true;
            }
        });
    }
    refresh(hwnd, false);
}

/// Has the keyboard switch reached the window? If not, ask for the next
/// Avro keyboard entry; when the window ignores them all, press the
/// language keys until the Avro keyboard is on.
fn check_activation(hwnd: HWND) {
    unsafe {
        let _ = KillTimer(Some(hwnd), TIMER_ACTIVATION);
    }
    let Some(fg) = with_bar(|b| b.pending_activation) else {
        return;
    };
    if fg.0.is_null() {
        return;
    }
    let hkl = window_hkl(fg);
    enum Next {
        Done,
        Ask(HKL),
        Press,
        GiveUp,
    }
    let next = if is_avro_hkl(hkl) {
        log::info!("the Avro keyboard is on ({hkl:08x})");
        Next::Done
    } else {
        with_bar(|b| {
            if !b.pending_keyboards.is_empty() {
                Next::Ask(b.pending_keyboards.remove(0))
            } else if b.hotkey_presses > 0 {
                b.hotkey_presses -= 1;
                Next::Press
            } else {
                Next::GiveUp
            }
        })
        .unwrap_or(Next::GiveUp)
    };
    let again = match next {
        Next::Ask(entry) => {
            log::info!("the window's keyboard is still {hkl:08x}");
            request_keyboard(fg, entry);
            true
        }
        Next::Press => {
            log::info!("the window's keyboard is still {hkl:08x}");
            // Only into the window the user is typing in.
            if unsafe { GetForegroundWindow() } == fg {
                press_language_hotkey();
                true
            } else {
                false
            }
        }
        Next::GiveUp => {
            log::warn!("the window did not switch to the Avro keyboard ({hkl:08x})");
            false
        }
        Next::Done => false,
    };
    if again {
        unsafe {
            SetTimer(Some(hwnd), TIMER_ACTIVATION, 700, None);
        }
    } else {
        with_bar(|b| {
            b.pending_activation = HWND::default();
            b.pending_keyboards.clear();
            b.hotkey_presses = 0;
        });
    }
    refresh(hwnd, false);
}

fn set_layout(hwnd: HWND, id: &str) {
    let id = id.to_string();
    save_config(|c| c.typing.layout = id);
    with_bar(|b| {
        if let Some(t) = &b.tsf {
            t.announce_settings_changed();
        }
    });
    reload_config(hwnd);
}

fn toggle_compact(hwnd: HWND) {
    save_config(|c| c.ui.top_bar_compact = !c.ui.top_bar_compact);
    reload_config(hwnd);
}

fn hide_bar(hwnd: HWND) {
    let bn = with_bar(|b| b.words().bn).unwrap_or(true);
    let (text, title) = if bn {
        (
            "ভাসমান বারটি লুকানো হবে।\n\nআবার দেখাতে চাইলে Avro Keyboard Revived খুলুন, তারপর \"চেহারা\" পাতায় \"ভাসমান বার দেখান\" চালু করুন।\n\nবারটি লুকাবেন?",
            "বার লুকান",
        )
    } else {
        (
            "The floating bar will be hidden.\n\nTo bring it back, open Avro Keyboard Revived and turn on \"Show the floating bar\" on the \"Look\" page.\n\nHide the bar?",
            "Hide the bar",
        )
    };
    let text = wide_z(text);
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
        save_config(|c| c.ui.show_top_bar = false);
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }
}

fn reset_position(hwnd: HWND) {
    save_config(|c| c.ui.top_bar_position = None);
    reload_config(hwnd);
}

/// Show a menu at (`x`, `y`) and return the chosen command. The bar is made
/// the foreground window while the menu is open (so a click elsewhere
/// closes it), then the previous window gets the focus back.
fn track_menu(hwnd: HWND, menu: HMENU, x: i32, y: i32, flags: TRACK_POPUP_MENU_FLAGS) -> u32 {
    unsafe {
        let previous = GetForegroundWindow();
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            flags | TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
            x,
            y,
            None,
            hwnd,
            None,
        );
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        if !previous.0.is_null() && previous != hwnd {
            let _ = SetForegroundWindow(previous);
        }
        cmd.0 as u32
    }
}

const CMD_BANGLA: u32 = 1;
const CMD_ENGLISH: u32 = 2;
const CMD_LAYOUT: u32 = 10;
const CMD_SETTINGS: u32 = 30;
const CMD_COMPACT: u32 = 31;
const CMD_RESET_POSITION: u32 = 32;
const CMD_HIDE: u32 = 33;

fn append(menu: HMENU, id: u32, text: &str, checked: bool) {
    let t = wide_z(text);
    let mut flags = MF_STRING;
    if checked {
        flags |= MF_CHECKED;
    }
    unsafe {
        let _ = AppendMenuW(menu, flags, id as usize, PCWSTR(t.as_ptr()));
    }
}

/// The typing styles as menu items (`CMD_LAYOUT + index`). Returns the ids
/// in order.
fn layout_menu(current: &str, bn: bool) -> (HMENU, Vec<String>) {
    let mut ids: Vec<String> = LAYOUTS.iter().map(|(id, _, _)| id.to_string()).collect();
    if !ids.iter().any(|i| i == current) {
        ids.push(current.to_string());
    }
    unsafe {
        let menu = CreatePopupMenu().unwrap_or_default();
        for (i, id) in ids.iter().enumerate() {
            let mut label = layout_label(id, bn);
            if id == PHONETIC_LAYOUT_ID {
                label += if bn {
                    "   (ami লিখলে আমি)"
                } else {
                    "   (type ami → আমি)"
                };
            }
            append(menu, CMD_LAYOUT + i as u32, &label, id == current);
        }
        (menu, ids)
    }
}

fn run_command(hwnd: HWND, cmd: u32, layout_ids: &[String]) {
    match cmd {
        CMD_BANGLA => set_bangla(hwnd, true),
        CMD_ENGLISH => set_bangla(hwnd, false),
        CMD_SETTINGS => open_settings(),
        CMD_COMPACT => toggle_compact(hwnd),
        CMD_RESET_POSITION => reset_position(hwnd),
        CMD_HIDE => hide_bar(hwnd),
        c if c >= CMD_LAYOUT && ((c - CMD_LAYOUT) as usize) < layout_ids.len() => {
            set_layout(hwnd, &layout_ids[(c - CMD_LAYOUT) as usize])
        }
        _ => {}
    }
}

fn show_main_menu(hwnd: HWND, at: POINT) {
    let Some((bn, bangla, layout, compact)) = with_bar(|b| {
        (
            b.words().bn,
            b.shows_bangla(),
            b.cfg().typing.layout.clone(),
            b.cfg().ui.top_bar_compact,
        )
    }) else {
        return;
    };
    let w = Words { bn };
    let (sub, ids) = layout_menu(&layout, bn);
    let cmd = unsafe {
        let menu = CreatePopupMenu().unwrap_or_default();
        append(menu, CMD_BANGLA, w.pick("বাংলা লিখুন", "Type Bangla"), bangla);
        append(
            menu,
            CMD_ENGLISH,
            w.pick("ইংরেজি লিখুন", "Type English"),
            !bangla,
        );
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let t = wide_z(w.pick("লেখার ধরন", "Typing style"));
        let _ = AppendMenuW(menu, MF_POPUP, sub.0 as usize, PCWSTR(t.as_ptr()));
        append(
            menu,
            CMD_SETTINGS,
            w.pick("সেটিংস ও সাহায্য…", "Settings and help…"),
            false,
        );
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        append(
            menu,
            CMD_COMPACT,
            if compact {
                w.pick("সব বোতাম দেখান", "Show all buttons")
            } else {
                w.pick("বার ছোট করুন", "Make the bar smaller")
            },
            false,
        );
        append(
            menu,
            CMD_RESET_POSITION,
            w.pick("বার আগের জায়গায় ফেরান", "Put the bar back in its place"),
            false,
        );
        append(menu, CMD_HIDE, w.pick("বারটি লুকান…", "Hide the bar…"), false);
        let cmd = track_menu(hwnd, menu, at.x, at.y, TPM_LEFTALIGN | TPM_BOTTOMALIGN);
        // Destroys the sub-menu too.
        let _ = DestroyMenu(menu);
        cmd
    };
    run_command(hwnd, cmd, &ids);
}

fn show_layout_menu(hwnd: HWND) {
    let Some((bn, layout, rect)) = with_bar(|b| {
        let r = b
            .parts
            .iter()
            .find(|(p, _)| *p == Part::Layout)
            .map(|(_, r)| *r)
            .unwrap_or_default();
        (b.words().bn, b.cfg().typing.layout.clone(), r)
    }) else {
        return;
    };
    let mut pt = POINT {
        x: rect.left,
        y: rect.top,
    };
    unsafe {
        let _ = ClientToScreen(hwnd, &mut pt);
    }
    let (menu, ids) = layout_menu(&layout, bn);
    let cmd = track_menu(hwnd, menu, pt.x, pt.y, TPM_LEFTALIGN | TPM_BOTTOMALIGN);
    unsafe {
        let _ = DestroyMenu(menu);
    }
    run_command(hwnd, cmd, &ids);
}

fn click(hwnd: HWND, part: Part) {
    match part {
        Part::Mode => {
            let bangla = with_bar(|b| b.shows_bangla()).unwrap_or(false);
            set_bangla(hwnd, !bangla);
        }
        Part::Layout => show_layout_menu(hwnd),
        Part::Settings => open_settings(),
        Part::Size => toggle_compact(hwnd),
        // Only a warning; the tooltip explains it.
        Part::Caps => {}
        Part::Logo => {
            let mut pt = POINT::default();
            unsafe {
                let _ = GetCursorPos(&mut pt);
            }
            show_main_menu(hwnd, pt);
        }
    }
}

/// Re-read the state; hide over full-screen programs; redraw if needed.
fn refresh(hwnd: HWND, foreground_changed: bool) {
    let Some((changed, relayout, hide, unhide, tips)) = with_bar(|b| {
        let changed = b.read_state();
        let relayout = b.wants_caps_warning() != b.caps_shown;
        let full = fullscreen_app_on(hwnd);
        let hide = full && !b.hidden_for_fullscreen;
        let unhide = !full && b.hidden_for_fullscreen;
        b.hidden_for_fullscreen = full;
        let tips = (changed && !relayout).then(|| (b.tooltip, b.tooltips()));
        (changed, relayout, hide, unhide, tips)
    }) else {
        return;
    };
    if relayout {
        // The Caps Lock warning appears or goes: the bar changes size.
        apply_layout(hwnd, false);
    }
    unsafe {
        if hide {
            close_hint(hwnd);
            let _ = ShowWindow(hwnd, SW_HIDE);
        } else if unhide {
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
        if (foreground_changed || unhide) && !hide {
            // Other always-on-top windows may have covered the bar.
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
        if changed {
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
    }
    if let Some((tt, tips)) = tips {
        set_tooltips(hwnd, tt, &tips);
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
            b.ticks % 2 == 0,
            b.ticks % 30 == 0 && program_was_updated(&b.exe),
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
    if poll_config {
        let changed = with_bar(|b| b.watcher.poll()).unwrap_or(false);
        if changed {
            reload_config(hwnd);
        }
    }
    refresh(hwnd, false);
    // Give the desktop a moment to settle after sign-in, then point out
    // the button once.
    let hint_due = with_bar(|b| {
        b.hint_pending && b.ticks >= 2 && !b.hidden_for_fullscreen && b.press.is_none()
    })
    .unwrap_or(false);
    if hint_due && unsafe { IsWindowVisible(hwnd).as_bool() } {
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
            WM_PAINT => {
                paint(hwnd);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_SETCURSOR => {
                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                let _ = ScreenToClient(hwnd, &mut pt);
                let part = with_bar(|b| b.part_at(pt.x, pt.y)).flatten();
                let cursor = match part {
                    Some(Part::Logo | Part::Caps) | None => IDC_SIZEALL,
                    Some(_) => IDC_HAND,
                };
                if let Ok(c) = LoadCursorW(None, cursor) {
                    SetCursor(Some(c));
                }
                LRESULT(1)
            }
            WM_MOUSEMOVE => {
                let pt = lparam_point(lparam);
                let mut screen = pt;
                let _ = ClientToScreen(hwnd, &mut screen);
                let r = with_bar(|b| {
                    let mut redraw = false;
                    let mut move_to = None;
                    if !b.tracking_leave {
                        b.tracking_leave = true;
                        let mut tme = TRACKMOUSEEVENT {
                            cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: hwnd,
                            dwHoverTime: 0,
                        };
                        let _ = TrackMouseEvent(&mut tme);
                    }
                    // A shaky click must not turn into a drag.
                    let threshold = (10.0 * dpi(hwnd) as f32 / 96.0).round() as i32;
                    if let Some(p) = b.press.as_mut() {
                        let dx = screen.x - p.start.x;
                        let dy = screen.y - p.start.y;
                        if !p.dragging && (dx.abs() > threshold || dy.abs() > threshold) {
                            p.dragging = true;
                            redraw = true;
                        }
                        if p.dragging {
                            move_to = Some((p.origin.x + dx, p.origin.y + dy));
                        }
                    }
                    let hover = b.part_at(pt.x, pt.y);
                    if hover != b.hover {
                        b.hover = hover;
                        redraw = true;
                    }
                    (redraw, move_to)
                });
                if let Some((redraw, move_to)) = r {
                    if let Some((x, y)) = move_to {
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
                    if redraw {
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                }
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                with_bar(|b| {
                    b.tracking_leave = false;
                    b.hover = None;
                });
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                // The user found the bar: the hint has done its job.
                close_hint(hwnd);
                let pt = lparam_point(lparam);
                let mut screen = pt;
                let _ = ClientToScreen(hwnd, &mut screen);
                let mut wr = RECT::default();
                let _ = GetWindowRect(hwnd, &mut wr);
                with_bar(|b| {
                    b.press = Some(Press {
                        part: b.part_at(pt.x, pt.y),
                        start: screen,
                        origin: POINT {
                            x: wr.left,
                            y: wr.top,
                        },
                        dragging: false,
                    });
                });
                SetCapture(hwnd);
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let pt = lparam_point(lparam);
                let press = with_bar(|b| b.press.take()).flatten();
                let _ = ReleaseCapture();
                let _ = InvalidateRect(Some(hwnd), None, false);
                if let Some(p) = press {
                    if p.dragging {
                        let mut wr = RECT::default();
                        let _ = GetWindowRect(hwnd, &mut wr);
                        let (x, y) = clamp_to_screen(
                            wr.left,
                            wr.top,
                            wr.right - wr.left,
                            wr.bottom - wr.top,
                        );
                        save_config(|c| c.ui.top_bar_position = Some([x, y]));
                        with_bar(|b| b.watcher.poll());
                        let _ = SetWindowPos(
                            hwnd,
                            None,
                            x,
                            y,
                            0,
                            0,
                            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                        );
                    } else if let Some(part) = p.part
                        && with_bar(|b| b.part_at(pt.x, pt.y)).flatten() == Some(part)
                    {
                        click(hwnd, part);
                    }
                }
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                with_bar(|b| b.press = None);
                LRESULT(0)
            }
            WM_RBUTTONUP | WM_CONTEXTMENU => {
                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                show_main_menu(hwnd, pt);
                LRESULT(0)
            }
            WM_TIMER => {
                match wparam.0 {
                    TIMER_TICK => on_tick(hwnd),
                    TIMER_ACTIVATION => check_activation(hwnd),
                    TIMER_HINT => close_hint(hwnd),
                    _ => {}
                }
                LRESULT(0)
            }
            WM_APP_REFRESH => {
                refresh(hwnd, wparam.0 == 1);
                LRESULT(0)
            }
            WM_APP_SHOW => {
                with_bar(|b| b.watcher.poll());
                apply_layout(hwnd, true);
                LRESULT(0)
            }
            WM_DPICHANGED | WM_DISPLAYCHANGE | WM_SETTINGCHANGE => {
                apply_layout(hwnd, false);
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
                BAR_HWND.with(|h| h.set(HWND::default()));
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    })
}

// ---------------------------------------------------------------------------
// The one-time hint: "click here to switch between Bangla and English"

/// What the hint window draws (client coordinates).
struct HintLook {
    text: String,
    font: HFONT,
    bg: COLORREF,
    fg: COLORREF,
    border: COLORREF,
    border_w: i32,
    /// The speech-bubble body, without the arrow.
    body: RECT,
    radius: i32,
    /// The arrow pointing at the button.
    arrow: [POINT; 3],
}

thread_local! {
    static HINT: RefCell<Option<HintLook>> = const { RefCell::new(None) };
}

/// The bubble shape: rounded body plus arrow.
fn hint_region(l: &HintLook) -> HRGN {
    unsafe {
        let shape = CreateRoundRectRgn(
            l.body.left,
            l.body.top,
            l.body.right + 1,
            l.body.bottom + 1,
            l.radius,
            l.radius,
        );
        let arrow = CreatePolygonRgn(&l.arrow, WINDING);
        let _ = CombineRgn(Some(shape), Some(shape), Some(arrow), RGN_OR);
        let _ = DeleteObject(arrow.into());
        shape
    }
}

/// Point at the বাংলা / English button for a few seconds, above the bar
/// (below it if the bar is at the top of the screen), never covering it.
/// Shown once per user: remembered in the settings file.
fn show_hint(bar: HWND) {
    let Some((text, points, hc, mode)) = with_bar(|b| {
        b.hint_pending = false;
        let mode = b
            .parts
            .iter()
            .find(|(p, _)| *p == Part::Mode)
            .map(|(_, r)| *r)
            .unwrap_or_default();
        let text = b.words().pick(
            "এখানে ক্লিক করে বাংলা আর ইংরেজি বদলান",
            "Click here to switch between Bangla and English",
        );
        (text, b.label_points(), b.cfg().ui.high_contrast, mode)
    }) else {
        return;
    };
    save_config(|c| c.ui.top_bar_hint_shown = true);
    // Our own change: do not reload because of it.
    with_bar(|b| b.watcher.poll());

    let d = dpi(bar);
    let px = |v: f32| (v * d as f32 / 96.0).round() as i32;
    let font = make_font(points, d, true, true);
    let (tw, th) = unsafe {
        let hdc = GetDC(Some(bar));
        let size = text_size(hdc, font, text);
        ReleaseDC(Some(bar), hdc);
        size
    };
    let pad = px(10.0);
    let (arrow_w, arrow_h) = (px(9.0), px(10.0));
    let radius = px(10.0);
    let w = tw + 2 * pad;
    let body_h = th + 2 * pad;
    let h = body_h + arrow_h;

    let mut bar_rc = RECT::default();
    unsafe {
        let _ = GetWindowRect(bar, &mut bar_rc);
    }
    let wa = work_area(&bar_rc);
    let gap = px(2.0);
    let above = bar_rc.top - h - gap >= wa.top;
    let cx = bar_rc.left + (mode.left + mode.right) / 2;
    let x = (cx - w / 2).min(wa.right - w).max(wa.left);
    let y = if above {
        bar_rc.top - h - gap
    } else {
        bar_rc.bottom + gap
    };
    let ax = (cx - x).clamp(
        radius + arrow_w,
        (w - radius - arrow_w).max(radius + arrow_w),
    );
    let (body, arrow) = if above {
        (
            RECT {
                left: 0,
                top: 0,
                right: w,
                bottom: body_h,
            },
            [
                POINT {
                    x: ax - arrow_w,
                    y: body_h - 1,
                },
                POINT {
                    x: ax + arrow_w,
                    y: body_h - 1,
                },
                POINT { x: ax, y: h },
            ],
        )
    } else {
        (
            RECT {
                left: 0,
                top: arrow_h,
                right: w,
                bottom: h,
            },
            [
                POINT {
                    x: ax - arrow_w,
                    y: arrow_h + 1,
                },
                POINT {
                    x: ax + arrow_w,
                    y: arrow_h + 1,
                },
                POINT { x: ax, y: 0 },
            ],
        )
    };
    let pal = palette(hc);
    let look = HintLook {
        text: text.to_string(),
        font,
        bg: pal.sel_bg,
        fg: pal.sel_text,
        border: if hc {
            rgb(255, 255, 255)
        } else {
            rgb(6, 84, 58)
        },
        border_w: px(2.0).max(1),
        body,
        radius,
        arrow,
    };
    let region = hint_region(&look);
    HINT.with(|l| *l.borrow_mut() = Some(look));
    unsafe {
        let hinst = GetModuleHandleW(PCWSTR::null()).ok().map(|h| h.into());
        let Ok(hint) = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            HINT_CLASS,
            PCWSTR::null(),
            WS_POPUP,
            x,
            y,
            w,
            h,
            Some(bar),
            None,
            hinst,
            None,
        ) else {
            let _ = DeleteObject(region.into());
            HINT.with(|l| *l.borrow_mut() = None);
            return;
        };
        // The window owns the region from now on.
        SetWindowRgn(hint, Some(region), false);
        let _ = SetWindowPos(
            hint,
            Some(HWND_TOPMOST),
            x,
            y,
            w,
            h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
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
    HINT.with(|l| *l.borrow_mut() = None);
}

fn paint_hint(hwnd: HWND) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);
        HINT.with(|l| {
            if let Some(l) = l.borrow().as_ref() {
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                fill(hdc, &rc, l.bg);
                let shape = hint_region(l);
                let brush = CreateSolidBrush(l.border);
                let _ = FrameRgn(hdc, shape, brush, l.border_w, l.border_w);
                let _ = DeleteObject(brush.into());
                let _ = DeleteObject(shape.into());
                draw_text(hdc, l.font, l.fg, &l.text, &l.body, DT_CENTER);
            }
        });
        let _ = EndPaint(hwnd, &ps);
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
            WM_PAINT => {
                paint_hint(hwnd);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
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
    post_refresh(true);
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
                let _ = PostMessageW(Some(h), WM_APP_SHOW, WPARAM(0), LPARAM(0));
            }
            return 0;
        }

        // No settings file yet: the first start for this Windows user.
        let first_run = Config::modified().is_none();
        let watcher = ConfigWatcher::new();
        if !watcher.config().ui.show_top_bar {
            log::info!("the floating bar is turned off");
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
            style: CS_DROPSHADOW | CS_DBLCLKS,
            lpfnWndProc: Some(wndproc),
            hInstance: hinst.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        let hint_wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_DROPSHADOW,
            lpfnWndProc: Some(hint_proc),
            hInstance: hinst.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: HINT_CLASS,
            ..Default::default()
        };
        RegisterClassExW(&hint_wc);
        let hint_pending = !watcher.config().ui.top_bar_hint_shown;
        let Ok(hwnd) = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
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
        let points = 11.0 * watcher.config().ui.text_size.scale();
        let tooltip = create_tooltip(hwnd, points);
        BAR.with(|b| {
            *b.borrow_mut() = Some(Bar {
                hwnd,
                tooltip,
                tsf,
                watcher,
                parts: Vec::new(),
                size: (1, 1),
                hover: None,
                press: None,
                tracking_leave: false,
                keyboard_bangla: false,
                mode_bangla: true,
                hidden_for_fullscreen: false,
                pending_activation: HWND::default(),
                pending_keyboards: Vec::new(),
                hotkey_presses: 0,
                ticks: 0,
                exe: exe_stamp(),
                icon: None,
                caps_lock: false,
                caps_shown: false,
                hint_pending,
                hint: HWND::default(),
            })
        });
        with_bar(|b| {
            b.read_state();
        });
        apply_layout(hwnd, true);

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
        if let Some(b) = BAR.with(|b| b.borrow_mut().take())
            && let Some((_, icon)) = b.icon
        {
            let _ = DestroyIcon(icon);
        }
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

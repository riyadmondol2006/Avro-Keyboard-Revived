//! The text input processor.
//!
//! Key flow: `OnTestKeyDown` decides (without side effects) whether we want
//! a key; `OnKeyDown` runs the [`Engine`] and applies the result in a
//! synchronous edit session:
//! * the word being typed is a TSF composition (the app shows it in place),
//! * `commit` text replaces the composition and ends it,
//! * Space after a word is typed together with the word, in the same edit
//!   session, so it can never land behind letters typed after it,
//! * other keys the engine does not consume (Enter, Tab, ...) are sent to
//!   the application again, after the committed text (see [`replay_key`]).
//!
//! The Bangla/English mode lives in a TSF *global compartment*, so it is the
//! same in every application (the old Avro switched per window).

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::mem::ManuallyDrop;
use std::rc::Rc;
use std::sync::Once;
use std::time::{Duration, Instant};

use avro_core::engine::InputMode;
use avro_core::{Engine, KeyCode, KeyInput};
use avro_shared::config::ConfigWatcher;
use avro_shared::{Config, UiLanguage, userdata};
use windows::Win32::Foundation::{LPARAM, RECT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::System::Variant::{VARIANT, VT_UNKNOWN};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyboardLayout, GetKeyboardLayoutNameW, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS,
    KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, SendInput, VIRTUAL_KEY,
};
use windows::Win32::UI::TextServices::*;
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetMessageExtraInfo, GetWindowThreadProcessId,
};
use windows_core::{BOOL, ComObject, GUID, IUnknown, IUnknownImpl, Interface, Ref, implement};

use crate::candidate::{self, Banner, CandidateWindow, Sign, Style};
use crate::edit;
use crate::guids::{
    COMPARTMENT_ACTIVE, COMPARTMENT_MODE, COMPARTMENT_RELOAD, PRESERVED_OUTPUT, PRESERVED_TOGGLE,
};
use crate::keys;
use crate::langbar::{ButtonHost, LangBarButton};
use crate::util::{LogLimit, guard, variant_as_i4, variant_i4, warn_limited, wide};

/// The settings needed while typing, copied out of the config file when it
/// changes, so a key press never copies the whole configuration.
#[derive(Debug, Clone, Copy, Default)]
struct UiPrefs {
    style: Style,
    show_mode_banner: bool,
}

impl UiPrefs {
    fn new(c: &Config) -> Self {
        Self {
            style: Style {
                points: c.ui.text_size.candidate_points(),
                high_contrast: c.ui.high_contrast,
                show_typed_letters: c.ui.show_typed_letters,
                bangla_ui: c.ui.language == UiLanguage::Bangla,
                caps_lock: false,
            },
            show_mode_banner: c.ui.show_mode_banner,
        }
    }
}

/// Our shortcuts: their ids and the names Windows shows.
const PRESERVED_KEYS: [(GUID, &str); 2] = [
    (PRESERVED_TOGGLE, "Switch Bangla / English"),
    (PRESERVED_OUTPUT, "Switch Unicode / Bijoy output"),
];

/// Values of [`COMPARTMENT_MODE`]. Empty (never set) means Bangla.
pub(crate) const MODE_ENGLISH: i32 = 0;
pub(crate) const MODE_BANGLA: i32 = 1;

/// Marks key presses we re-send ourselves ("AVRO").
const REPLAY_MAGIC: usize = 0x4156_524F;

thread_local! {
    static REPLAY_FAILURES: LogLimit = const { LogLimit::new() };
    static EDIT_FAILURES: LogLimit = const { LogLimit::new() };
}

/// Was the key being processed re-sent by us?
fn is_replayed_key() -> bool {
    unsafe { GetMessageExtraInfo().0 as usize == REPLAY_MAGIC }
}

/// TSF has already taken a key we claimed out of the application's queue.
/// When the engine did not use it (Enter or Tab ending a word, an unmapped
/// key, a shortcut), send it again: it arrives *after* the text we just
/// committed. It is queued behind keys already typed, so keys that just
/// type a character (Space) are inserted as text instead.
fn replay_key(wparam: WPARAM, lparam: LPARAM) {
    let scan = ((lparam.0 >> 16) & 0xff) as u16;
    let extended = (lparam.0 >> 24) & 1 == 1;
    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(wparam.0 as u16),
                wScan: scan,
                dwFlags: if extended {
                    KEYEVENTF_EXTENDEDKEY
                } else {
                    KEYBD_EVENT_FLAGS(0)
                },
                time: 0,
                dwExtraInfo: REPLAY_MAGIC,
            },
        },
    };
    // Fails where Windows blocks simulated input (a program running as
    // administrator, some sandboxed apps): the key is then lost.
    let sent = unsafe { SendInput(&[input], std::mem::size_of::<INPUT>() as i32) };
    if sent != 1 {
        let e = windows_core::Error::from_thread();
        warn_limited(
            &REPLAY_FAILURES,
            format_args!("could not send key {:#x} again: {e}", wparam.0),
        );
    }
}

// `Agile = false`: these objects live on one UI thread, and the
// free-threaded marshaler would need combase.dll, which Windows 7 lacks.
#[implement(
    ITfTextInputProcessorEx,
    ITfThreadMgrEventSink,
    ITfKeyEventSink,
    ITfCompositionSink,
    ITfCompartmentEventSink,
    ITfThreadFocusSink,
    Agile = false
)]
pub struct TextService {
    thread_mgr: RefCell<Option<ITfThreadMgr>>,
    client_id: Cell<u32>,
    thread_mgr_cookie: Cell<u32>,
    thread_focus_cookie: Cell<u32>,
    mode_cookie: Cell<u32>,
    mode_compartment: RefCell<Option<ITfCompartment>>,
    active_compartment: RefCell<Option<ITfCompartment>>,
    reload_cookie: Cell<u32>,
    reload_compartment: RefCell<Option<ITfCompartment>>,
    composition: RefCell<Option<ITfComposition>>,
    composition_context: RefCell<Option<ITfContext>>,
    engine: RefCell<Engine>,
    config: RefCell<Option<ConfigWatcher>>,
    ui: Cell<UiPrefs>,
    last_poll: Cell<Option<Instant>>,
    last_save: Cell<Option<Instant>>,
    candidates: RefCell<Option<CandidateWindow>>,
    banner: RefCell<Option<Banner>>,
    langbar: RefCell<Option<ComObject<LangBarButton>>>,
    /// Our two shortcuts (key and modifiers), in the order of
    /// [`PRESERVED_KEYS`].
    preserved: Cell<[Option<(u32, u32)>; 2]>,
    eaten: RefCell<HashSet<usize>>,
    text_rect: Cell<Option<RECT>>,
    /// The focused text field asks for a password (see
    /// [`is_password_field`]).
    password_context: RefCell<Option<ITfContext>>,
    /// Remembered choices are read on the first key press, not when the
    /// text service is loaded into a program.
    choices_loaded: Cell<bool>,
}

impl TextService {
    pub fn new() -> Self {
        Self {
            thread_mgr: RefCell::new(None),
            client_id: Cell::new(0),
            thread_mgr_cookie: Cell::new(TF_INVALID_COOKIE),
            thread_focus_cookie: Cell::new(TF_INVALID_COOKIE),
            mode_cookie: Cell::new(TF_INVALID_COOKIE),
            mode_compartment: RefCell::new(None),
            active_compartment: RefCell::new(None),
            reload_cookie: Cell::new(TF_INVALID_COOKIE),
            reload_compartment: RefCell::new(None),
            composition: RefCell::new(None),
            composition_context: RefCell::new(None),
            engine: RefCell::new(Engine::default()),
            config: RefCell::new(None),
            ui: Cell::new(UiPrefs::new(&Config::default())),
            last_poll: Cell::new(None),
            last_save: Cell::new(None),
            candidates: RefCell::new(None),
            banner: RefCell::new(None),
            langbar: RefCell::new(None),
            preserved: Cell::new([None; 2]),
            eaten: RefCell::new(HashSet::new()),
            text_rect: Cell::new(None),
            password_context: RefCell::new(None),
            choices_loaded: Cell::new(false),
        }
    }

    fn style(&self) -> Style {
        self.ui.get().style
    }

    /// May we compose in this text field? Not where the application turned
    /// the keyboard off (password boxes, read-only views: TSF's
    /// keyboard-disabled and empty-context compartments), nor in a field
    /// whose input scope says password. Keys then go to the application
    /// untouched, as every Windows input method does.
    fn may_type_into(&self, ctx: &ITfContext) -> bool {
        let password = self
            .password_context
            .borrow()
            .as_ref()
            .is_some_and(|p| same_object(p, ctx));
        !password && !keyboard_disabled(ctx)
    }

    /// Would we handle this key? Must not change any state.
    fn would_eat(&self, key: &KeyInput) -> bool {
        let e = self.engine.borrow();
        if e.mode() == InputMode::English {
            // Normally English keys go straight to the program. But when
            // one of Windows' own Bangla layouts is underneath (switching
            // languages can do that), they would type Bangla letters:
            // English mode must always type English.
            return !key.mods.has_shortcut_modifier()
                && key.us_char().is_some()
                && bangla_layout_underneath();
        }
        let composing = e.is_composing();
        match key.code {
            KeyCode::Modifier => false,
            _ if key.mods.has_shortcut_modifier() => composing,
            KeyCode::Space
            | KeyCode::Enter
            | KeyCode::NumpadEnter
            | KeyCode::Tab
            | KeyCode::Escape
            | KeyCode::Up
            | KeyCode::Down
            | KeyCode::Left
            | KeyCode::Right
            | KeyCode::Home
            | KeyCode::End
            | KeyCode::PageUp
            | KeyCode::PageDown
            | KeyCode::Delete
            | KeyCode::Insert
            | KeyCode::Backspace
            | KeyCode::Other => composing,
            _ => true,
        }
    }
}

/// Is one of Windows' own Bangla keyboard layouts (INSCRIPT, Bangladesh)
/// active under the input method?
///
/// The keyboard id's high half is the layout underneath: normally the US
/// layout (`0409`, seen on CI as `04090845`), and only then do keys go
/// straight to the program (which games and shortcuts such as Gmail's
/// need). After some language switches it is a Bangla layout (`04450445`).
/// Layouts with an extra variant number (`Fxxx`) are looked up by name.
fn bangla_layout_underneath() -> bool {
    let hkl = unsafe { GetKeyboardLayout(0) }.0 as usize;
    let layout = ((hkl >> 16) & 0xffff) as u32;
    let id = if layout & 0xf000 == 0xf000 {
        let mut name = [0u16; 9];
        if unsafe { GetKeyboardLayoutNameW(&mut name) }.is_err() {
            return false;
        }
        let len = name.iter().position(|&c| c == 0).unwrap_or(name.len());
        u32::from_str_radix(&String::from_utf16_lossy(&name[..len]), 16).unwrap_or(0)
    } else {
        layout
    };
    matches!(id & 0xffff, 0x0445 | 0x0845)
}

impl Default for TextService {
    fn default() -> Self {
        Self::new()
    }
}

static LOG_INIT: Once = Once::new();

impl TextService_Impl {
    fn obj(&self) -> ComObject<TextService> {
        self.to_object()
    }

    /// Reload the config file if it changed (at most every two seconds).
    fn poll_config(&self, force: bool) {
        let due = force
            || self
                .last_poll
                .get()
                .is_none_or(|t| t.elapsed() > Duration::from_secs(2));
        if !due {
            return;
        }
        self.last_poll.set(Some(Instant::now()));
        let (changed, first) = {
            let mut w = self.config.borrow_mut();
            match w.as_mut() {
                Some(w) => (w.poll(), false),
                None => {
                    *w = Some(ConfigWatcher::new());
                    (true, true)
                }
            }
        };
        let ud = self
            .config
            .borrow_mut()
            .as_mut()
            .map(|w| w.poll_user_data())
            .unwrap_or_default();
        // For the date suggestions ("tarikh"); cheap, and this runs at most
        // every two seconds.
        self.engine
            .borrow_mut()
            .set_today(avro_shared::clock::local_today());
        // The typing settings, if they changed. Moving the floating bar
        // and other look settings change the file too: that must neither
        // interrupt the word being typed nor reload the word lists in
        // every program.
        let typing = if changed {
            let w = self.config.borrow();
            w.as_ref()
                .map(|w| &w.config().typing)
                .filter(|t| first || *t != self.engine.borrow().settings())
                .cloned()
        } else {
            None
        };
        if let Some(typing) = typing {
            if self.engine.borrow().is_composing() {
                self.finish_composition();
            }
            let mut e = self.engine.borrow_mut();
            let mode = e.mode();
            e.set_settings(typing);
            e.set_autocorrect(userdata::autocorrect());
            let _ = e.set_mode(mode);
        } else if ud.words {
            self.engine
                .borrow_mut()
                .set_autocorrect(userdata::autocorrect());
        }
        if ud.choices {
            userdata::refresh_choices(self.engine.borrow_mut().memory_mut());
        }
        if changed {
            let Some((prefs, shortcuts)) = self.config.borrow().as_ref().map(|w| {
                let ui = &w.config().ui;
                (
                    UiPrefs::new(w.config()),
                    [&ui.toggle_shortcut, &ui.output_shortcut].map(|s| keys::parse_shortcut(s)),
                )
            }) else {
                return;
            };
            let old = self.ui.replace(prefs);
            self.update_preserved_keys(shortcuts);
            if old.style.bangla_ui != prefs.style.bangla_ui {
                self.refresh_langbar();
            }
        }
    }

    fn save_choices(&self, force: bool) {
        let due = force
            || self
                .last_save
                .get()
                .is_none_or(|t| t.elapsed() > Duration::from_secs(60));
        if due {
            self.last_save.set(Some(Instant::now()));
            let _ = userdata::save_choices(self.engine.borrow_mut().memory_mut());
        }
    }

    /// Tell Windows which shortcuts are ours (`None` = none).
    fn update_preserved_keys(&self, wanted: [Option<(u32, u32)>; 2]) {
        let Some(tm) = self.thread_mgr.borrow().clone() else {
            return;
        };
        let Ok(ksm) = tm.cast::<ITfKeystrokeMgr>() else {
            return;
        };
        let mut have = self.preserved.get();
        if wanted == have {
            return;
        }
        let key = |(vk, m): (u32, u32)| TF_PRESERVEDKEY {
            uVKey: vk,
            uModifiers: m,
        };
        for (i, (id, name)) in PRESERVED_KEYS.iter().enumerate() {
            if wanted[i] == have[i] {
                continue;
            }
            unsafe {
                if let Some(old) = have[i].take() {
                    let _ = ksm.UnpreserveKey(id, &key(old));
                }
                if let Some(new) = wanted[i]
                    && ksm
                        .PreserveKey(self.client_id.get(), id, &key(new), &wide(name))
                        .is_ok()
                {
                    have[i] = Some(new);
                }
            }
        }
        self.preserved.set(have);
    }

    fn current_mode_value(&self) -> Option<i32> {
        let comp = self.mode_compartment.borrow().clone()?;
        let v = unsafe { comp.GetValue().ok()? };
        variant_as_i4(&v)
    }

    fn set_mode_value(&self, v: i32) {
        if let Some(comp) = self.mode_compartment.borrow().clone() {
            let var = variant_i4(v);
            unsafe {
                let _ = comp.SetValue(self.client_id.get(), &var);
            }
        }
    }

    fn refresh_langbar(&self) {
        let bangla = self.engine.borrow().mode() == InputMode::Bangla;
        let ui_bn = self.ui.get().style.bangla_ui;
        let lb = self.langbar.borrow().clone();
        if let Some(lb) = lb {
            lb.set_state(bangla, ui_bn);
        }
    }

    /// Where to show popups: the text being typed, else the caret, else
    /// the middle of the window.
    fn anchor(&self) -> RECT {
        self.text_rect
            .get()
            .filter(|r| r.bottom > r.top || r.right > r.left)
            .or_else(candidate::caret_rect)
            .unwrap_or_else(candidate::foreground_center)
    }

    fn update_candidates(&self) {
        let (show, roman, items, sel) = {
            let e = self.engine.borrow();
            (
                e.show_candidates() && e.candidates().len() > 1,
                e.roman().to_string(),
                e.candidates().to_vec(),
                e.selected(),
            )
        };
        let mut style = self.style();
        style.caps_lock = keys::caps_lock_on();
        let anchor = self.anchor();
        if show && self.candidates.borrow().is_none() {
            // Created on first use: most programs never need it.
            let me = self.obj();
            *self.candidates.borrow_mut() =
                CandidateWindow::new(Box::new(move |i| me.on_candidate_clicked(i)));
        }
        if let Some(w) = self.candidates.borrow().as_ref() {
            if show {
                w.show(&roman, &items, sel, anchor, &style);
            } else {
                w.hide();
            }
        }
    }

    fn hide_candidates(&self) {
        if let Some(w) = self.candidates.borrow().as_ref() {
            w.hide();
        }
    }

    /// Apply a key result: commit text and/or update the composition.
    fn apply(&self, context: &ITfContext, commit: Option<String>, sync: bool) {
        let preedit = self.engine.borrow().preedit();
        let has_composition = self.composition.borrow().is_some();
        if commit.is_none() && preedit.is_empty() && !has_composition {
            self.update_candidates();
            return;
        }
        let me = self.obj();
        let ctx = context.clone();
        let flags = if sync {
            TF_ES_SYNC | TF_ES_READWRITE
        } else {
            TF_ES_ASYNCDONTCARE | TF_ES_READWRITE
        };
        let r = edit::request(context, self.client_id.get(), flags, move |ec| {
            let sink: ITfCompositionSink = me.to_interface();
            me.edit(ec, &ctx, &sink, commit, &preedit)
        });
        match r {
            Ok(hr) if hr.is_err() => warn_limited(
                &EDIT_FAILURES,
                format_args!("edit session failed: {}", windows_core::Error::from(hr)),
            ),
            Err(e) => warn_limited(
                &EDIT_FAILURES,
                format_args!("RequestEditSession failed: {e}"),
            ),
            Ok(_) => {}
        }
        self.update_candidates();
    }

    /// End the current composition, keeping its text, from outside a key
    /// event (focus change, mode switch, deactivation).
    fn finish_composition(&self) {
        let text = self.engine.borrow_mut().flush();
        self.end_composition_with(text);
    }

    /// Replace the composition's text with `text` (if given) and end it.
    /// The composition is detached right away, so the (possibly delayed)
    /// edit session can never touch a newer word.
    fn end_composition_with(&self, text: Option<String>) {
        let comp = self.composition.borrow_mut().take();
        let ctx = self.composition_context.borrow_mut().take();
        self.text_rect.set(None);
        self.hide_candidates();
        let (Some(comp), Some(ctx)) = (comp, ctx) else {
            return;
        };
        let ctx2 = ctx.clone();
        let r = edit::request(
            &ctx,
            self.client_id.get(),
            TF_ES_ASYNCDONTCARE | TF_ES_READWRITE,
            move |ec| {
                if let Some(t) = text {
                    set_text(ec, &ctx2, &comp, &t)?;
                }
                unsafe { comp.EndComposition(ec) }
            },
        );
        if let Err(e) = r {
            log::warn!("could not end composition: {e}");
        }
    }

    /// Is the user typing in this thread's program? The mode is shared, so
    /// every program with the text service hears about a change.
    fn has_focus(&self) -> bool {
        let tm = self.thread_mgr.borrow().clone();
        if let Some(tm) = tm
            && unsafe { tm.IsThreadFocus() }.is_ok_and(|b| b.as_bool())
        {
            return true;
        }
        unsafe { GetWindowThreadProcessId(GetForegroundWindow(), None) == GetCurrentThreadId() }
    }

    /// Tell the floating bar that this thread uses the Avro keyboard, or no
    /// longer does (see [`COMPARTMENT_ACTIVE`]).
    fn announce_active(&self, active: bool) {
        let Some(c) = self.active_compartment.borrow().clone() else {
            return;
        };
        let me = unsafe { GetCurrentThreadId() } as i32;
        unsafe {
            let known = c.GetValue().ok().and_then(|v| variant_as_i4(&v));
            // Another program may have taken over already: leave that alone.
            let new = match (active, known == Some(me)) {
                (true, false) => me,
                (false, true) => 0,
                _ => return,
            };
            if let Err(e) = c.SetValue(self.client_id.get(), &variant_i4(new)) {
                log::debug!("could not announce the keyboard: {e}");
            }
        }
    }

    fn show_mode_banner(&self) {
        if self.ui.get().show_mode_banner {
            self.show_sign(match self.engine.borrow().mode() {
                InputMode::Bangla => Sign::Bangla,
                InputMode::English => Sign::English,
            });
        }
    }

    fn show_sign(&self, sign: Sign) {
        // Only the program being typed in shows it, not every program at
        // once.
        if !self.has_focus() {
            return;
        }
        let ui = self.ui.get();
        let anchor = self.anchor();
        if self.banner.borrow().is_none() {
            *self.banner.borrow_mut() = Banner::new();
        }
        if let Some(b) = self.banner.borrow().as_ref() {
            b.show(sign, anchor, ui.style.high_contrast);
        }
    }

    fn on_mode_changed(&self) {
        let Some(v) = self.current_mode_value() else {
            return;
        };
        let want = if v == MODE_ENGLISH {
            InputMode::English
        } else {
            InputMode::Bangla
        };
        if self.engine.borrow().mode() == want {
            return;
        }
        self.finish_composition();
        let _ = self.engine.borrow_mut().set_mode(want);
        self.refresh_langbar();
        self.show_mode_banner();
    }

    fn do_toggle(&self) {
        let next = match self.engine.borrow().mode() {
            InputMode::Bangla => MODE_ENGLISH,
            InputMode::English => MODE_BANGLA,
        };
        if self.mode_compartment.borrow().is_some() {
            // OnChange (ours and every other app's) applies it.
            self.set_mode_value(next);
            self.on_mode_changed();
        } else {
            self.finish_composition();
            let _ = self.engine.borrow_mut().toggle_mode();
            self.refresh_langbar();
            self.show_mode_banner();
        }
    }

    /// Shift+F12, as in the original Avro: Unicode or old Bijoy (ANSI)
    /// output, for every program. Always says what it did, because Bijoy
    /// text is unreadable without its fonts.
    fn toggle_output(&self) {
        self.finish_composition();
        let on = !self.engine.borrow().settings().output_bijoy;
        if let Err(e) = Config::update(|c| c.typing.output_bijoy = on) {
            log::warn!("could not save the output setting: {e}");
            return;
        }
        self.poll_config(true);
        let reload = self.reload_compartment.borrow().clone();
        if let Some(c) = reload {
            // Any value different from the last one wakes every program.
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(1, |d| d.as_millis() as i32);
            unsafe {
                let _ = c.SetValue(self.client_id.get(), &variant_i4(stamp));
            }
        }
        self.show_sign(if on { Sign::BijoyOn } else { Sign::BijoyOff });
    }

    fn on_candidate_clicked(&self, index: usize) {
        let text = self.engine.borrow_mut().commit_candidate(index);
        self.end_composition_with(text);
    }

    /// Find out (once per focus change, in a read-only edit session that
    /// runs when the application allows) whether the field in focus asks
    /// for a password.
    fn check_password_field(&self, ctx: Option<ITfContext>) {
        *self.password_context.borrow_mut() = None;
        let Some(ctx) = ctx else {
            return;
        };
        let me = self.obj();
        let field = ctx.clone();
        let r = edit::request(
            &ctx,
            self.client_id.get(),
            TF_ES_ASYNCDONTCARE | TF_ES_READ,
            move |ec| {
                if is_password_field(ec, &field) {
                    log::debug!("password field: leaving its keys alone");
                    *me.password_context.borrow_mut() = Some(field);
                }
                Ok(())
            },
        );
        if let Err(e) = r {
            log::debug!("cannot read the input scope: {e}");
        }
    }
}

/// The same COM object (identity is the `IUnknown` pointer).
fn same_object(a: &ITfContext, b: &ITfContext) -> bool {
    a.as_raw() == b.as_raw()
        || matches!(
            (a.cast::<IUnknown>(), b.cast::<IUnknown>()),
            (Ok(x), Ok(y)) if x == y
        )
}

/// The application turned the keyboard off for this context, or it is an
/// empty context (no real text field).
fn keyboard_disabled(ctx: &ITfContext) -> bool {
    let Ok(cm) = ctx.cast::<ITfCompartmentMgr>() else {
        return false;
    };
    [
        GUID_COMPARTMENT_KEYBOARD_DISABLED,
        GUID_COMPARTMENT_EMPTYCONTEXT,
    ]
    .iter()
    .any(|guid| unsafe {
        cm.GetCompartment(guid)
            .and_then(|c| c.GetValue())
            .ok()
            .and_then(|v| variant_as_i4(&v))
            .is_some_and(|v| v != 0)
    })
}

/// Does the input scope of the text at the cursor say "password"?
fn is_password_field(ec: u32, ctx: &ITfContext) -> bool {
    unsafe {
        let prop = match ctx.GetAppProperty(&GUID_PROP_INPUTSCOPE) {
            Ok(p) => p,
            Err(_) => match ctx
                .GetProperty(&GUID_PROP_INPUTSCOPE)
                .and_then(|p| p.cast::<ITfReadOnlyProperty>())
            {
                Ok(p) => p,
                Err(_) => return false,
            },
        };
        let mut sel = [TF_SELECTION::default()];
        let mut fetched = 0u32;
        if ctx
            .GetSelection(ec, TF_DEFAULT_SELECTION, &mut sel, &mut fetched)
            .is_err()
            || fetched == 0
        {
            return false;
        }
        let [s] = sel;
        let Some(range) = ManuallyDrop::into_inner(s.range) else {
            return false;
        };
        let Some(scope) = prop
            .GetValue(ec, &range)
            .ok()
            .and_then(take_unknown)
            .and_then(|u| u.cast::<ITfInputScope>().ok())
        else {
            return false;
        };
        let mut list = std::ptr::null_mut();
        let mut count = 0u32;
        if scope.GetInputScopes(&mut list, &mut count).is_err() || list.is_null() {
            return false;
        }
        let password = std::slice::from_raw_parts(list, count as usize)
            .iter()
            .any(|s| *s == IS_PASSWORD || *s == IS_NUMERIC_PASSWORD);
        crate::util::co_task_mem_free(list as *const _);
        password
    }
}

/// The object in a `VT_UNKNOWN` VARIANT, taking over its reference.
fn take_unknown(mut v: VARIANT) -> Option<IUnknown> {
    unsafe {
        let inner = &mut *v.Anonymous.Anonymous;
        if inner.vt != VT_UNKNOWN {
            return None;
        }
        ManuallyDrop::take(&mut inner.Anonymous.punkVal)
    }
}

impl TextService {
    /// Runs inside an edit session.
    fn edit(
        &self,
        ec: u32,
        ctx: &ITfContext,
        sink: &ITfCompositionSink,
        commit: Option<String>,
        preedit: &str,
    ) -> windows_core::Result<()> {
        if let Some(text) = commit {
            let comp = self.composition.borrow().clone();
            match comp {
                Some(c) => {
                    set_text(ec, ctx, &c, &text)?;
                    unsafe { c.EndComposition(ec)? };
                }
                None => {
                    if let Some(c) = self.start_composition(ec, ctx, sink) {
                        set_text(ec, ctx, &c, &text)?;
                        unsafe { c.EndComposition(ec)? };
                    } else {
                        insert_plain(ec, ctx, &text)?;
                    }
                }
            }
            *self.composition.borrow_mut() = None;
            *self.composition_context.borrow_mut() = None;
        }
        if !preedit.is_empty() {
            let existing = self.composition.borrow().clone();
            let comp = match existing {
                Some(c) => Some(c),
                None => self.start_composition(ec, ctx, sink),
            };
            if let Some(c) = comp {
                set_text(ec, ctx, &c, preedit)?;
                *self.composition.borrow_mut() = Some(c.clone());
                *self.composition_context.borrow_mut() = Some(ctx.clone());
                self.text_rect
                    .set(text_ext(ec, ctx, &c).or(self.text_rect.get()));
            }
        } else {
            // The word is finished: popups must not appear at its old place.
            self.text_rect.set(None);
            let existing = self.composition.borrow_mut().take();
            if let Some(c) = existing {
                set_text(ec, ctx, &c, "")?;
                unsafe { c.EndComposition(ec)? };
            }
            *self.composition_context.borrow_mut() = None;
        }
        Ok(())
    }

    fn start_composition(
        &self,
        ec: u32,
        ctx: &ITfContext,
        sink: &ITfCompositionSink,
    ) -> Option<ITfComposition> {
        unsafe {
            let ins: ITfInsertAtSelection = ctx.cast().ok()?;
            let range = ins.InsertTextAtSelection(ec, TF_IAS_QUERYONLY, &[]).ok()?;
            let cc: ITfContextComposition = ctx.cast().ok()?;
            match cc.StartComposition(ec, &range, sink) {
                Ok(c) => Some(c),
                Err(e) => {
                    log::warn!("StartComposition failed: {e}");
                    None
                }
            }
        }
    }
}

fn set_text(
    ec: u32,
    ctx: &ITfContext,
    comp: &ITfComposition,
    text: &str,
) -> windows_core::Result<()> {
    unsafe {
        let range = comp.GetRange()?;
        range.SetText(ec, 0, &wide(text))?;
        // Put the caret at the end of the composition.
        let end = range.Clone()?;
        end.Collapse(ec, TF_ANCHOR_END)?;
        let sel = [TF_SELECTION {
            range: ManuallyDrop::new(Some(end)),
            style: TF_SELECTIONSTYLE {
                ase: TF_AE_NONE,
                fInterimChar: BOOL(0),
            },
        }];
        let r = ctx.SetSelection(ec, &sel);
        for s in sel {
            drop(ManuallyDrop::into_inner(s.range));
        }
        r
    }
}

/// Insert text without a composition (applications that refuse one).
fn insert_plain(ec: u32, ctx: &ITfContext, text: &str) -> windows_core::Result<()> {
    unsafe {
        let ins: ITfInsertAtSelection = ctx.cast()?;
        let range =
            ins.InsertTextAtSelection(ec, INSERT_TEXT_AT_SELECTION_FLAGS(0), &wide(text))?;
        range.Collapse(ec, TF_ANCHOR_END)?;
        let sel = [TF_SELECTION {
            range: ManuallyDrop::new(Some(range)),
            style: TF_SELECTIONSTYLE {
                ase: TF_AE_NONE,
                fInterimChar: BOOL(0),
            },
        }];
        let r = ctx.SetSelection(ec, &sel);
        for s in sel {
            drop(ManuallyDrop::into_inner(s.range));
        }
        r
    }
}

/// Screen rectangle of the composition text.
fn text_ext(ec: u32, ctx: &ITfContext, comp: &ITfComposition) -> Option<RECT> {
    unsafe {
        let view = ctx.GetActiveView().ok()?;
        let range = comp.GetRange().ok()?;
        let mut rc = RECT::default();
        let mut clipped = BOOL(0);
        view.GetTextExt(ec, &range, &mut rc, &mut clipped).ok()?;
        (rc.bottom > rc.top || rc.right > rc.left).then_some(rc)
    }
}

/// What the language-bar button acts on: the text service, kept alive by
/// this reference until `Deactivate` detaches the button.
struct ServiceHost(ComObject<TextService>);

impl ButtonHost for ServiceHost {
    fn toggle_mode(&self) {
        self.0.do_toggle();
    }

    fn open_settings(&self) {
        crate::register::launch_settings_app();
    }
}

impl ITfTextInputProcessor_Impl for TextService_Impl {
    fn Activate(&self, ptim: Ref<ITfThreadMgr>, tid: u32) -> windows_core::Result<()> {
        self.ActivateEx(ptim, tid, 0)
    }

    fn Deactivate(&self) -> windows_core::Result<()> {
        guard("Deactivate", || {
            self.finish_composition();
            self.save_choices(true);
            self.announce_active(false);
            self.active_compartment.borrow_mut().take();
            keys::forget_held_key();
            let tm = self.thread_mgr.borrow_mut().take();
            if let Some(tm) = tm {
                unsafe {
                    if let Ok(src) = tm.cast::<ITfSource>() {
                        for cookie in [&self.thread_mgr_cookie, &self.thread_focus_cookie] {
                            if cookie.get() != TF_INVALID_COOKIE {
                                let _ = src.UnadviseSink(cookie.get());
                                cookie.set(TF_INVALID_COOKIE);
                            }
                        }
                    }
                    if let Ok(ksm) = tm.cast::<ITfKeystrokeMgr>() {
                        for (i, k) in self.preserved.take().into_iter().enumerate() {
                            if let Some((vk, m)) = k {
                                let pk = TF_PRESERVEDKEY {
                                    uVKey: vk,
                                    uModifiers: m,
                                };
                                let _ = ksm.UnpreserveKey(&PRESERVED_KEYS[i].0, &pk);
                            }
                        }
                        let _ = ksm.UnadviseKeyEventSink(self.client_id.get());
                    }
                    if let Some(lb) = self.langbar.borrow_mut().take() {
                        lb.detach();
                        if let Ok(mgr) = tm.cast::<ITfLangBarItemMgr>() {
                            let item: ITfLangBarItemButton = lb.to_interface();
                            let _ = mgr.RemoveItem(&item);
                        }
                    }
                }
            }
            if let Some(comp) = self.mode_compartment.borrow_mut().take()
                && self.mode_cookie.get() != TF_INVALID_COOKIE
            {
                if let Ok(src) = comp.cast::<ITfSource>() {
                    unsafe {
                        let _ = src.UnadviseSink(self.mode_cookie.get());
                    }
                }
                self.mode_cookie.set(TF_INVALID_COOKIE);
            }
            if let Some(comp) = self.reload_compartment.borrow_mut().take()
                && self.reload_cookie.get() != TF_INVALID_COOKIE
            {
                if let Ok(src) = comp.cast::<ITfSource>() {
                    unsafe {
                        let _ = src.UnadviseSink(self.reload_cookie.get());
                    }
                }
                self.reload_cookie.set(TF_INVALID_COOKIE);
            }
            *self.candidates.borrow_mut() = None;
            *self.banner.borrow_mut() = None;
            *self.composition.borrow_mut() = None;
            *self.composition_context.borrow_mut() = None;
            *self.password_context.borrow_mut() = None;
            self.client_id.set(0);
            Ok(())
        })
    }
}

impl ITfTextInputProcessorEx_Impl for TextService_Impl {
    fn ActivateEx(
        &self,
        ptim: Ref<ITfThreadMgr>,
        tid: u32,
        _flags: u32,
    ) -> windows_core::Result<()> {
        guard("ActivateEx", || {
            LOG_INIT.call_once(|| avro_shared::logging::init("windows-tsf"));
            let tm = ptim.ok()?.clone();
            *self.thread_mgr.borrow_mut() = Some(tm.clone());
            self.client_id.set(tid);

            self.poll_config(true);

            unsafe {
                let src: ITfSource = tm.cast()?;
                let sink: ITfThreadMgrEventSink = self.to_interface();
                self.thread_mgr_cookie
                    .set(src.AdviseSink(&ITfThreadMgrEventSink::IID, &sink)?);
                let fsink: ITfThreadFocusSink = self.to_interface();
                if let Ok(c) = src.AdviseSink(&ITfThreadFocusSink::IID, &fsink) {
                    self.thread_focus_cookie.set(c);
                }

                let ksm: ITfKeystrokeMgr = tm.cast()?;
                let ksink: ITfKeyEventSink = self.to_interface();
                ksm.AdviseKeyEventSink(tid, &ksink, true)?;

                // Bangla/English mode shared by all applications.
                if let Ok(gcm) = tm.GetGlobalCompartment()
                    && let Ok(comp) = gcm.GetCompartment(&COMPARTMENT_MODE)
                {
                    *self.mode_compartment.borrow_mut() = Some(comp.clone());
                    if self.current_mode_value().is_none() {
                        self.set_mode_value(MODE_BANGLA);
                    }
                    if let Ok(csrc) = comp.cast::<ITfSource>() {
                        let csink: ITfCompartmentEventSink = self.to_interface();
                        if let Ok(c) = csrc.AdviseSink(&ITfCompartmentEventSink::IID, &csink) {
                            self.mode_cookie.set(c);
                        }
                    }
                    *self.active_compartment.borrow_mut() =
                        gcm.GetCompartment(&COMPARTMENT_ACTIVE).ok();
                    if self.has_focus() {
                        self.announce_active(true);
                    }
                    if let Ok(rcomp) = gcm.GetCompartment(&COMPARTMENT_RELOAD)
                        && let Ok(rsrc) = rcomp.cast::<ITfSource>()
                    {
                        let csink: ITfCompartmentEventSink = self.to_interface();
                        if let Ok(c) = rsrc.AdviseSink(&ITfCompartmentEventSink::IID, &csink) {
                            self.reload_cookie.set(c);
                            *self.reload_compartment.borrow_mut() = Some(rcomp);
                        }
                    }
                }
                let mode = if self.current_mode_value() == Some(MODE_ENGLISH) {
                    InputMode::English
                } else {
                    InputMode::Bangla
                };
                let _ = self.engine.borrow_mut().set_mode(mode);

                // Activated while a text field already has the focus.
                let top = tm.GetFocus().ok().and_then(|dm| dm.GetTop().ok());
                self.check_password_field(top);
            }

            // Taskbar input-mode button.
            unsafe {
                let bangla = self.engine.borrow().mode() == InputMode::Bangla;
                let button = ComObject::new(LangBarButton::new(
                    Rc::new(ServiceHost(self.obj())),
                    bangla,
                    self.ui.get().style.bangla_ui,
                ));
                if let Ok(mgr) = tm.cast::<ITfLangBarItemMgr>() {
                    let item: ITfLangBarItemButton = button.to_interface();
                    if mgr.AddItem(&item).is_ok() {
                        *self.langbar.borrow_mut() = Some(button);
                    } else {
                        button.detach();
                    }
                }
            }

            log::debug!("activated (tid {tid})");
            Ok(())
        })
    }
}

impl ITfKeyEventSink_Impl for TextService_Impl {
    fn OnSetFocus(&self, foreground: BOOL) -> windows_core::Result<()> {
        guard("OnSetFocus", || {
            if foreground.as_bool() {
                self.poll_config(false);
            } else {
                self.hide_candidates();
            }
            Ok(())
        })
    }

    fn OnTestKeyDown(
        &self,
        pic: Ref<ITfContext>,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> windows_core::Result<BOOL> {
        guard("OnTestKeyDown", || {
            if is_replayed_key() {
                return Ok(BOOL(0));
            }
            // No text field: nothing to type into (OnKeyDown would give the
            // key back, and a claimed key is lost in some programs).
            let Some(ctx) = pic.as_ref() else {
                return Ok(BOOL(0));
            };
            self.poll_config(false);
            let fixed = !self.engine.borrow().is_phonetic();
            let key = keys::key_input(wparam, lparam, fixed);
            Ok((self.would_eat(&key) && self.may_type_into(ctx)).into())
        })
    }

    fn OnTestKeyUp(
        &self,
        _pic: Ref<ITfContext>,
        wparam: WPARAM,
        _lparam: LPARAM,
    ) -> windows_core::Result<BOOL> {
        Ok(self.eaten.borrow().contains(&wparam.0).into())
    }

    fn OnKeyDown(
        &self,
        pic: Ref<ITfContext>,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> windows_core::Result<BOOL> {
        guard("OnKeyDown", || {
            if is_replayed_key() {
                return Ok(BOOL(0));
            }
            let fixed = !self.engine.borrow().is_phonetic();
            let key = keys::key_input(wparam, lparam, fixed);
            if !self.would_eat(&key) {
                return Ok(BOOL(0));
            }
            let Some(ctx) = pic.as_ref().cloned() else {
                return Ok(BOOL(0));
            };
            if !self.may_type_into(&ctx) {
                return Ok(BOOL(0));
            }
            if self.engine.borrow().mode() == InputMode::English {
                // English mode over a Bangla layout: type the English letter.
                if let Some(c) = key.us_char() {
                    self.apply(&ctx, Some(c.to_string()), true);
                    self.eaten.borrow_mut().insert(wparam.0);
                    return Ok(BOOL(1));
                }
                return Ok(BOOL(0));
            }
            if !self.choices_loaded.replace(true) {
                self.engine
                    .borrow_mut()
                    .set_memory(userdata::load_choices());
            }
            let mut result = self.engine.borrow_mut().process_key(&key);
            if !result.handled && key.code == KeyCode::Space && !key.mods.has_shortcut_modifier() {
                // Space ending a word: type it with the word. Sent again as
                // a key, it would arrive after letters typed meanwhile
                // ("ami tumi" typed fast became "আমিতু মি").
                let mut text = result.commit.take().unwrap_or_default();
                text.push(' ');
                result.commit = Some(text);
                result.handled = true;
            }
            self.apply(&ctx, result.commit, true);
            self.save_choices(false);
            if result.handled {
                self.eaten.borrow_mut().insert(wparam.0);
            } else {
                replay_key(wparam, lparam);
            }
            Ok(BOOL(1))
        })
    }

    fn OnKeyUp(
        &self,
        _pic: Ref<ITfContext>,
        wparam: WPARAM,
        _lparam: LPARAM,
    ) -> windows_core::Result<BOOL> {
        Ok(self.eaten.borrow_mut().remove(&wparam.0).into())
    }

    fn OnPreservedKey(
        &self,
        _pic: Ref<ITfContext>,
        rguid: *const GUID,
    ) -> windows_core::Result<BOOL> {
        guard("OnPreservedKey", || {
            if rguid.is_null() {
                return Ok(BOOL(0));
            }
            let id = unsafe { *rguid };
            let [toggle, output] = self.preserved.get();
            let repeat = |key: Option<(u32, u32)>| key.is_some_and(|(vk, _)| keys::is_repeat(vk));
            if id == PRESERVED_TOGGLE {
                if !repeat(toggle) {
                    self.do_toggle();
                }
                return Ok(BOOL(1));
            }
            // Only while typing Bangla: in English mode Shift+F12 belongs to
            // the program (it saves in Word).
            if id == PRESERVED_OUTPUT && self.engine.borrow().mode() == InputMode::Bangla {
                if !repeat(output) {
                    self.toggle_output();
                }
                return Ok(BOOL(1));
            }
            Ok(BOOL(0))
        })
    }
}

impl ITfCompositionSink_Impl for TextService_Impl {
    fn OnCompositionTerminated(
        &self,
        _ecwrite: u32,
        _composition: Ref<ITfComposition>,
    ) -> windows_core::Result<()> {
        guard("OnCompositionTerminated", || {
            // The application ended our composition (e.g. a mouse click):
            // the text stays where it is; forget the word.
            *self.composition.borrow_mut() = None;
            *self.composition_context.borrow_mut() = None;
            self.text_rect.set(None);
            self.engine.borrow_mut().reset();
            self.hide_candidates();
            Ok(())
        })
    }
}

impl ITfThreadMgrEventSink_Impl for TextService_Impl {
    fn OnInitDocumentMgr(&self, _pdim: Ref<ITfDocumentMgr>) -> windows_core::Result<()> {
        Ok(())
    }

    fn OnUninitDocumentMgr(&self, _pdim: Ref<ITfDocumentMgr>) -> windows_core::Result<()> {
        Ok(())
    }

    fn OnSetFocus(
        &self,
        focus: Ref<ITfDocumentMgr>,
        _prev: Ref<ITfDocumentMgr>,
    ) -> windows_core::Result<()> {
        guard("ThreadMgr OnSetFocus", || {
            // Focus moved to another text field: finish the word there.
            if self.engine.borrow().is_composing() || self.composition.borrow().is_some() {
                self.finish_composition();
            }
            self.text_rect.set(None);
            self.hide_candidates();
            let top = focus.as_ref().and_then(|dm| unsafe { dm.GetTop() }.ok());
            self.check_password_field(top);
            Ok(())
        })
    }

    fn OnPushContext(&self, _pic: Ref<ITfContext>) -> windows_core::Result<()> {
        Ok(())
    }

    fn OnPopContext(&self, _pic: Ref<ITfContext>) -> windows_core::Result<()> {
        Ok(())
    }
}

impl ITfThreadFocusSink_Impl for TextService_Impl {
    fn OnSetThreadFocus(&self) -> windows_core::Result<()> {
        guard("OnSetThreadFocus", || {
            self.announce_active(true);
            if self.engine.borrow().is_composing() {
                self.update_candidates();
            }
            Ok(())
        })
    }

    fn OnKillThreadFocus(&self) -> windows_core::Result<()> {
        guard("OnKillThreadFocus", || {
            self.announce_active(false);
            self.hide_candidates();
            Ok(())
        })
    }
}

impl ITfCompartmentEventSink_Impl for TextService_Impl {
    fn OnChange(&self, rguid: *const GUID) -> windows_core::Result<()> {
        guard("Compartment OnChange", || {
            if rguid.is_null() {
                return Ok(());
            }
            let g = unsafe { *rguid };
            if g == COMPARTMENT_MODE {
                self.on_mode_changed();
            } else if g == COMPARTMENT_RELOAD {
                self.poll_config(true);
            }
            Ok(())
        })
    }
}

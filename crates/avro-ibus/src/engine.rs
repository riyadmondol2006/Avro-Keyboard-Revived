//! The IBus engine objects (`org.freedesktop.IBus.Factory`,
//! `org.freedesktop.IBus.Engine`).
//!
//! Lessons from other Bangla engines (OpenBangla, ibus-avro) built in here:
//! * The preedit is sent with `IBUS_ENGINE_PREEDIT_COMMIT`, so IBus itself
//!   commits the word when focus moves or the app resets the context —
//!   typed text is never lost on a mouse click or window switch.
//! * The word and the following space are committed together as one
//!   string (and the Space key is swallowed). Committing and then passing
//!   the key through can race on GNOME/Wayland and put the space *before*
//!   the word.
//! * Other word-ending keys (Enter, arrows) commit the word and are
//!   swallowed for the same reason.

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use avro_core::engine::InputMode;
use avro_core::{Engine, KeyCode, PHONETIC_LAYOUT_ID, fixed};
use avro_shared::config::ConfigWatcher;
use avro_shared::{Config, UiLanguage, userdata};
use zbus::object_server::SignalEmitter;
use zbus::zvariant::{OwnedObjectPath, Value};
use zbus::{ObjectServer, interface};

use crate::ibus::{self, Prop, keysym};

const PAGE_SIZE: u32 = 9;

/// State shared by all engine objects of this process. Only one input
/// context has focus at a time, so a single [`Engine`] is enough.
pub struct Shared {
    engine: Engine,
    watcher: ConfigWatcher,
    altgr_down: bool,
    last_save: Instant,
    /// When the engine was last told the date (see `refresh_today`).
    today_checked: Option<Instant>,
}

pub type SharedRef = Arc<Mutex<Shared>>;

impl Shared {
    pub fn new() -> SharedRef {
        let watcher = ConfigWatcher::new();
        let mut engine = Engine::new(watcher.config().typing.clone());
        engine.set_autocorrect(userdata::autocorrect());
        engine.set_memory(userdata::load_choices());
        Arc::new(Mutex::new(Shared {
            engine,
            watcher,
            altgr_down: false,
            last_save: Instant::now(),
            today_checked: None,
        }))
    }

    fn reload_if_changed(&mut self) {
        if self.watcher.poll() {
            log::info!("configuration changed, reloading");
            let cfg = self.watcher.config().clone();
            self.engine.set_settings(cfg.typing);
            self.engine.set_autocorrect(userdata::autocorrect());
        }
        let ud = self.watcher.poll_user_data();
        if ud.words {
            self.engine.set_autocorrect(userdata::autocorrect());
        }
        if ud.choices {
            userdata::refresh_choices(self.engine.memory_mut());
        }
    }

    fn save_choices(&mut self, force: bool) {
        if force || self.last_save.elapsed() > Duration::from_secs(30) {
            if let Err(e) = userdata::save_choices(self.engine.memory_mut()) {
                log::warn!("could not save remembered choices: {e}");
            }
            self.last_save = Instant::now();
        }
    }

    fn config(&self) -> &Config {
        self.watcher.config()
    }

    /// Keep the engine's date (for the `tarikh` suggestions) current.
    /// Looking at the clock once a minute is plenty.
    fn refresh_today(&mut self) {
        if self
            .today_checked
            .is_none_or(|t| t.elapsed() >= Duration::from_secs(60))
        {
            self.engine.set_today(avro_shared::clock::local_today());
            self.today_checked = Some(Instant::now());
        }
    }
}

fn lock(s: &SharedRef) -> MutexGuard<'_, Shared> {
    s.lock().unwrap_or_else(|e| e.into_inner())
}

/// What to tell IBus after a change.
#[derive(Debug, Default)]
struct View {
    commit: Option<String>,
    preedit: String,
    aux: Option<String>,
    table: Option<(Vec<String>, usize)>,
}

fn view_of(s: &Shared, commit: Option<String>) -> View {
    let e = &s.engine;
    let show_table = e.show_candidates() && e.candidates().len() > 1;
    View {
        commit,
        preedit: e.preedit(),
        aux: (show_table && s.config().ui.show_typed_letters && !e.roman().is_empty())
            .then(|| e.roman().to_string()),
        table: show_table.then(|| (e.candidates().to_vec(), e.selected())),
    }
}

async fn render(em: &SignalEmitter<'_>, v: View) {
    if let Some(c) = v.commit.filter(|c| !c.is_empty()) {
        let _ = EngineObject::commit_text(em, ibus::text(&c, false)).await;
    }
    let cursor = v.preedit.chars().count() as u32;
    let visible = !v.preedit.is_empty();
    let mode = if visible {
        ibus::PREEDIT_COMMIT
    } else {
        ibus::PREEDIT_CLEAR
    };
    let _ =
        EngineObject::update_preedit_text(em, ibus::text(&v.preedit, true), cursor, visible, mode)
            .await;
    match &v.aux {
        Some(a) => {
            let _ = EngineObject::update_auxiliary_text(em, ibus::text(a, false), true).await;
        }
        None => {
            let _ = EngineObject::hide_auxiliary_text(em).await;
        }
    }
    match &v.table {
        Some((items, sel)) => {
            let _ = EngineObject::update_lookup_table(
                em,
                ibus::lookup_table(items, *sel, PAGE_SIZE),
                true,
            )
            .await;
        }
        None => {
            let _ = EngineObject::hide_lookup_table(em).await;
        }
    }
}

fn properties(s: &Shared) -> Vec<Prop> {
    let bn = s.config().ui.language == UiLanguage::Bangla;
    let t = |b: &str, e: &str| if bn { b.to_string() } else { e.to_string() };
    let bangla_mode = s.engine.mode() == InputMode::Bangla;
    let mut mode = Prop::new(
        "mode",
        ibus::PROP_TYPE_NORMAL,
        &if bangla_mode {
            t(
                "বাংলা লেখা চালু (ইংরেজিতে যেতে চাপুন)",
                "Typing Bangla (click for English)",
            )
        } else {
            t(
                "ইংরেজি লেখা চালু (বাংলায় যেতে চাপুন)",
                "Typing English (click for Bangla)",
            )
        },
    );
    mode.symbol = if bangla_mode {
        "অ".into()
    } else {
        "A".into()
    };

    let current = s.engine.settings().layout.clone();
    let mut layouts = Prop::new(
        "layouts",
        ibus::PROP_TYPE_MENU,
        &t("কিবোর্ড লেআউট", "Keyboard layout"),
    );
    let mut phonetic = Prop::new(
        &format!("layout:{PHONETIC_LAYOUT_ID}"),
        ibus::PROP_TYPE_RADIO,
        &t(
            "অভ্র ফোনেটিক (ইংরেজি অক্ষরে)",
            "Avro Phonetic (type in English letters)",
        ),
    );
    phonetic.checked = current == PHONETIC_LAYOUT_ID;
    layouts.sub.push(phonetic);
    for l in fixed::builtin_layouts() {
        let mut p = Prop::new(&format!("layout:{}", l.id), ibus::PROP_TYPE_RADIO, &l.name);
        p.checked = current == l.id;
        layouts.sub.push(p);
    }

    let mut suggestions = Prop::new(
        "suggestions",
        ibus::PROP_TYPE_TOGGLE,
        &t("শব্দের পরামর্শ দেখাও", "Show word suggestions"),
    );
    suggestions.checked = s.engine.settings().suggestions;

    let settings = Prop::new(
        "settings",
        ibus::PROP_TYPE_NORMAL,
        &t("সেটিংস ও সাহায্য…", "Settings and help…"),
    );
    vec![mode, layouts, suggestions, settings]
}

fn launch_settings() {
    let candidates = [
        "avro-keyboard-revived",
        "/usr/bin/avro-keyboard-revived",
        "/usr/local/bin/avro-keyboard-revived",
    ];
    for c in candidates {
        if let Ok(mut child) = std::process::Command::new(c).spawn() {
            // Wait for it somewhere, or every closed settings window stays
            // behind as a zombie process until the engine exits.
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            return;
        }
    }
    log::warn!("could not start the settings app");
}

pub struct Factory {
    pub shared: SharedRef,
    pub next_id: u32,
}

#[interface(name = "org.freedesktop.IBus.Factory")]
impl Factory {
    async fn create_engine(
        &mut self,
        engine_name: &str,
        #[zbus(object_server)] server: &ObjectServer,
    ) -> zbus::fdo::Result<OwnedObjectPath> {
        self.next_id += 1;
        let path = format!("/org/freedesktop/IBus/Engine/{}", self.next_id);
        log::info!("CreateEngine({engine_name}) -> {path}");
        let obj = EngineObject {
            shared: self.shared.clone(),
            capabilities: 0,
            content_type: (0, 0),
        };
        server.at(path.as_str(), obj).await?;
        server
            .at(path.as_str(), Service { path: path.clone() })
            .await?;
        OwnedObjectPath::try_from(path).map_err(|e| zbus::fdo::Error::Failed(e.to_string()))
    }
}

/// `org.freedesktop.IBus.Service` on engine objects: IBus calls `Destroy`
/// when the engine is no longer needed.
pub struct Service {
    path: String,
}

#[interface(name = "org.freedesktop.IBus.Service")]
impl Service {
    async fn destroy(&self, #[zbus(object_server)] server: &ObjectServer) {
        log::info!("Destroy {}", self.path);
        let _ = server.remove::<EngineObject, _>(self.path.as_str()).await;
        let _ = server.remove::<Service, _>(self.path.as_str()).await;
    }
}

pub struct EngineObject {
    shared: SharedRef,
    capabilities: u32,
    content_type: (u32, u32),
}

impl EngineObject {
    /// Silently drop the word being typed. IBus already committed the
    /// preedit (PREEDIT_COMMIT mode) when it asked us to reset.
    async fn drop_composition(&self, em: &SignalEmitter<'_>) {
        let had = {
            let mut s = lock(&self.shared);
            // The release of Right Alt may go to another window.
            s.altgr_down = false;
            let had = s.engine.is_composing();
            if s.engine.is_phonetic() {
                // Like a commit (IBus inserted the preedit): remembers the
                // suggestion the user picked. The text itself is dropped.
                let _ = s.engine.flush();
            } else {
                s.engine.reset();
            }
            s.save_choices(false);
            had
        };
        if had {
            render(em, View::default()).await;
        }
    }

    /// Password and PIN fields: keys go to the application unchanged.
    fn is_secret_field(&self) -> bool {
        matches!(
            self.content_type.0,
            ibus::INPUT_PURPOSE_PASSWORD | ibus::INPUT_PURPOSE_PIN
        )
    }

    fn handle_key(&self, keyval: u32, state: u32) -> (bool, Option<View>) {
        let mut s = lock(&self.shared);
        let release = state & ibus::RELEASE_MASK != 0;
        if keyval == keysym::ALT_R || keyval == keysym::ISO_LEVEL3_SHIFT {
            s.altgr_down = !release;
        }
        if release {
            return (false, None);
        }
        if self.is_secret_field() {
            // Bangla in a password would be invisible and impossible to
            // type again elsewhere. (A word started before the field
            // became a password field is finished first.)
            let commit = s.engine.flush();
            return (false, commit.map(|c| view_of(&s, Some(c))));
        }
        let key = ibus::key_input(keyval, state, s.altgr_down);
        s.refresh_today();

        // Optional in-engine Bangla/English shortcut.
        let shortcut = s.config().ui.toggle_shortcut.clone();
        if !shortcut.is_empty() && matches_shortcut(&shortcut, keyval, state) {
            let commit = s.engine.toggle_mode();
            return (true, Some(view_of(&s, commit)));
        }

        let was_composing = s.engine.is_composing();
        let r = s.engine.process_key(&key);
        let mut handled = r.handled;
        let mut commit = r.commit;
        if !handled && commit.is_some() && !key.mods.has_shortcut_modifier() {
            if key.code == KeyCode::Space {
                // Commit "word " as one string and swallow Space.
                if let Some(c) = commit.as_mut() {
                    c.push(' ');
                }
                handled = true;
            } else if was_composing && key.code != KeyCode::Modifier {
                // Enter, arrows, Tab...: commit the word, swallow the key.
                // A key the layout does not map that types a character
                // (number pad with Bangla digits off, `+` on the number pad)
                // is swallowed too, so its character goes out with the word.
                if let (Some(c), Some(ch)) = (commit.as_mut(), ibus::keyval_to_char(keyval)) {
                    c.push(ch);
                }
                handled = true;
            }
        }
        if !was_composing && !s.engine.is_composing() && commit.is_none() {
            return (handled, None);
        }
        (handled, Some(view_of(&s, commit)))
    }
}

/// Very small shortcut matcher for strings like "Ctrl+Space" or "F12".
fn matches_shortcut(spec: &str, keyval: u32, state: u32) -> bool {
    let mut want_ctrl = false;
    let mut want_alt = false;
    let mut want_shift = false;
    let mut key = "";
    for part in spec.split('+').map(str::trim) {
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => want_ctrl = true,
            "alt" => want_alt = true,
            "shift" => want_shift = true,
            _ => key = part,
        }
    }
    let ctrl = state & ibus::CONTROL_MASK != 0;
    let alt = state & ibus::MOD1_MASK != 0;
    let shift = state & ibus::SHIFT_MASK != 0;
    if ctrl != want_ctrl || alt != want_alt || shift != want_shift {
        return false;
    }
    let k = key.to_ascii_lowercase();
    if k == "space" {
        return keyval == keysym::SPACE;
    }
    if let Some(n) = k.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()) {
        return (1..=12).contains(&n) && keyval == keysym::F1 + n - 1;
    }
    k.chars().count() == 1
        && char::from_u32(keyval).map(|c| c.to_ascii_lowercase().to_string()) == Some(k)
}

#[interface(name = "org.freedesktop.IBus.Engine")]
impl EngineObject {
    async fn process_key_event(
        &self,
        keyval: u32,
        keycode: u32,
        state: u32,
        #[zbus(signal_emitter)] em: SignalEmitter<'_>,
    ) -> bool {
        let _ = keycode;
        let (handled, view) = self.handle_key(keyval, state);
        if let Some(v) = view {
            render(&em, v).await;
        }
        handled
    }

    async fn set_cursor_location(&self, _x: i32, _y: i32, _w: i32, _h: i32) {}

    async fn process_hand_writing_event(&self, _coordinates: Vec<f64>) {}

    async fn cancel_hand_writing(&self, _n_strokes: u32) {}

    async fn set_capabilities(&mut self, caps: u32) {
        self.capabilities = caps;
    }

    async fn property_activate(
        &self,
        name: &str,
        state: u32,
        #[zbus(signal_emitter)] em: SignalEmitter<'_>,
    ) {
        log::info!("PropertyActivate {name} {state}");
        let mut view = None;
        {
            let mut s = lock(&self.shared);
            if name == "mode" {
                let commit = s.engine.toggle_mode();
                view = Some(view_of(&s, commit));
            } else if name == "settings" {
                launch_settings();
            } else if name == "suggestions" || name.starts_with("layout:") {
                if name.starts_with("layout:") && state != ibus::PROP_STATE_CHECKED {
                    return;
                }
                let commit = s.engine.flush();
                // Set what the user saw in the menu, on a fresh copy of the
                // file: saving our cached copy would undo settings saved
                // meanwhile by the settings app.
                let layout = name.strip_prefix("layout:").map(str::to_string);
                let suggestions = !s.engine.settings().suggestions;
                let change = move |c: &mut Config| match &layout {
                    Some(id) => c.typing.layout.clone_from(id),
                    None => c.typing.suggestions = suggestions,
                };
                let typing = match Config::update(&change) {
                    Ok(saved) => saved.typing,
                    Err(e) => {
                        // Damaged or unreadable file: leave it alone, but
                        // still apply the choice to this session.
                        log::warn!("could not save the settings: {e}");
                        let mut cfg = s.config().clone();
                        cfg.typing = s.engine.settings().clone();
                        change(&mut cfg);
                        cfg.typing
                    }
                };
                s.engine.set_settings(typing);
                s.reload_if_changed();
                view = Some(view_of(&s, commit));
            }
        }
        if let Some(v) = view {
            render(&em, v).await;
        }
        let props = { ibus::prop_list(&properties(&lock(&self.shared))) };
        let _ = Self::register_properties(&em, props).await;
    }

    async fn property_show(&self, _name: &str) {}

    async fn property_hide(&self, _name: &str) {}

    async fn candidate_clicked(
        &self,
        index: u32,
        _button: u32,
        _state: u32,
        #[zbus(signal_emitter)] em: SignalEmitter<'_>,
    ) {
        let view = {
            let mut s = lock(&self.shared);
            let page_start = (s.engine.selected() as u32 / PAGE_SIZE) * PAGE_SIZE;
            let commit = s.engine.commit_candidate((page_start + index) as usize);
            view_of(&s, commit)
        };
        render(&em, view).await;
    }

    async fn focus_in(&self, #[zbus(signal_emitter)] em: SignalEmitter<'_>) {
        let props = {
            let mut s = lock(&self.shared);
            s.altgr_down = false;
            s.reload_if_changed();
            ibus::prop_list(&properties(&s))
        };
        let _ = Self::register_properties(&em, props).await;
    }

    async fn focus_in_id(
        &self,
        _object_path: &str,
        _client: &str,
        #[zbus(signal_emitter)] em: SignalEmitter<'_>,
    ) {
        self.focus_in(em).await;
    }

    async fn focus_out(&self, #[zbus(signal_emitter)] em: SignalEmitter<'_>) {
        self.drop_composition(&em).await;
    }

    async fn focus_out_id(
        &self,
        _object_path: &str,
        #[zbus(signal_emitter)] em: SignalEmitter<'_>,
    ) {
        self.drop_composition(&em).await;
    }

    async fn reset(&self, #[zbus(signal_emitter)] em: SignalEmitter<'_>) {
        self.drop_composition(&em).await;
    }

    async fn enable(&self, #[zbus(signal_emitter)] em: SignalEmitter<'_>) {
        self.focus_in(em).await;
    }

    async fn disable(&self, #[zbus(signal_emitter)] em: SignalEmitter<'_>) {
        self.drop_composition(&em).await;
        lock(&self.shared).save_choices(true);
    }

    async fn page_up(&self, #[zbus(signal_emitter)] em: SignalEmitter<'_>) {
        self.move_cursor(-(PAGE_SIZE as isize), &em).await;
    }

    async fn page_down(&self, #[zbus(signal_emitter)] em: SignalEmitter<'_>) {
        self.move_cursor(PAGE_SIZE as isize, &em).await;
    }

    async fn cursor_up(&self, #[zbus(signal_emitter)] em: SignalEmitter<'_>) {
        self.move_cursor(-1, &em).await;
    }

    async fn cursor_down(&self, #[zbus(signal_emitter)] em: SignalEmitter<'_>) {
        self.move_cursor(1, &em).await;
    }

    async fn set_surrounding_text(&self, _text: Value<'_>, _cursor_pos: u32, _anchor_pos: u32) {}

    async fn panel_extension_received(&self, _event: Value<'_>) {}

    async fn panel_extension_register_keys(&self, _data: Value<'_>) {}

    #[zbus(property)]
    async fn content_type(&self) -> (u32, u32) {
        self.content_type
    }

    #[zbus(property)]
    async fn set_content_type(&mut self, value: (u32, u32)) {
        self.content_type = value;
    }

    #[zbus(property)]
    async fn focus_id(&self) -> bool {
        false
    }

    #[zbus(property)]
    async fn active_surrounding_text(&self) -> bool {
        false
    }

    #[zbus(signal)]
    async fn commit_text(em: &SignalEmitter<'_>, text: Value<'_>) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn update_preedit_text(
        em: &SignalEmitter<'_>,
        text: Value<'_>,
        cursor_pos: u32,
        visible: bool,
        mode: u32,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn update_auxiliary_text(
        em: &SignalEmitter<'_>,
        text: Value<'_>,
        visible: bool,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn hide_auxiliary_text(em: &SignalEmitter<'_>) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn update_lookup_table(
        em: &SignalEmitter<'_>,
        table: Value<'_>,
        visible: bool,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn hide_lookup_table(em: &SignalEmitter<'_>) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn register_properties(em: &SignalEmitter<'_>, props: Value<'_>) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn update_property(em: &SignalEmitter<'_>, prop: Value<'_>) -> zbus::Result<()>;
}

impl EngineObject {
    async fn move_cursor(&self, delta: isize, em: &SignalEmitter<'_>) {
        let view = {
            let mut s = lock(&self.shared);
            let n = s.engine.candidates().len() as isize;
            if n == 0 {
                return;
            }
            let i = (s.engine.selected() as isize + delta).clamp(0, n - 1);
            s.engine.select(i as usize);
            view_of(&s, None)
        };
        render(em, view).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcut_matching() {
        assert!(matches_shortcut(
            "Ctrl+Space",
            keysym::SPACE,
            ibus::CONTROL_MASK
        ));
        assert!(!matches_shortcut("Ctrl+Space", keysym::SPACE, 0));
        assert!(matches_shortcut("F12", keysym::F1 + 11, 0));
        assert!(!matches_shortcut("F12", keysym::F1 + 11, ibus::SHIFT_MASK));
    }
}

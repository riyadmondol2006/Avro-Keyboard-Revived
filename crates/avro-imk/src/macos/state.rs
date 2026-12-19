//! Process-wide typing state. InputMethodKit creates one input controller per
//! text-input session, but only one of them has focus at a time, so (like
//! the IBus engine) a single [`Engine`] serves them all.
//!
//! All InputMethodKit callbacks arrive on the main thread, so the state lives
//! in a main-thread `thread_local!`. It is only borrowed while computing what
//! to do; calls into the client application happen after the borrow ends, so
//! a re-entrant callback can never hit a `RefCell` that is still borrowed.

use std::cell::RefCell;
use std::time::{Duration, Instant};

use avro_core::Engine;
use avro_shared::config::ConfigWatcher;
use avro_shared::{Config, userdata};

/// How often remembered suggestion choices are written to disk at most
/// (they are always written when a text field loses focus).
const SAVE_INTERVAL: Duration = Duration::from_secs(30);

pub struct State {
    pub engine: Engine,
    watcher: ConfigWatcher,
    last_save: Instant,
    /// When the engine was last told the date (see `refresh_today`).
    today_checked: Option<Instant>,
    /// The focused client currently shows marked (underlined) text from us.
    pub marked_shown: bool,
}

impl State {
    fn new() -> State {
        let watcher = ConfigWatcher::new();
        let mut engine = Engine::new(watcher.config().typing.clone());
        engine.set_autocorrect(userdata::autocorrect());
        engine.set_memory(userdata::load_choices());
        log::info!("engine ready (layout {})", engine.settings().layout);
        State {
            engine,
            watcher,
            last_save: Instant::now(),
            today_checked: None,
            marked_shown: false,
        }
    }

    pub fn config(&self) -> &Config {
        self.watcher.config()
    }

    /// Reload the configuration if the settings app changed it. Any word
    /// being composed is flushed first and returned.
    pub fn reload_if_changed(&mut self) -> Option<String> {
        let ud = self.watcher.poll_user_data();
        if ud.words {
            self.engine.set_autocorrect(userdata::autocorrect());
        }
        if ud.choices {
            userdata::refresh_choices(self.engine.memory_mut());
        }
        if !self.watcher.poll() {
            return None;
        }
        log::info!("configuration changed, reloading");
        let commit = self.engine.flush();
        self.engine
            .set_settings(self.watcher.config().typing.clone());
        self.engine.set_autocorrect(userdata::autocorrect());
        commit
    }

    /// Change the configuration from the input menu: save it for the
    /// settings app and apply it right away.
    ///
    /// The change is applied to a fresh copy of the file (saving our cached
    /// copy would undo settings saved meanwhile by the settings app), so
    /// `change` should set values rather than toggle them.
    pub fn change_config(&mut self, change: impl Fn(&mut Config)) -> Option<String> {
        let commit = self.engine.flush();
        let typing = match Config::update(&change) {
            Ok(saved) => saved.typing,
            Err(e) => {
                // Damaged or unreadable file: leave it alone, but still
                // apply the choice to this session.
                log::warn!("could not save the configuration: {e}");
                let mut cfg = self.config().clone();
                cfg.typing = self.engine.settings().clone();
                change(&mut cfg);
                cfg.typing
            }
        };
        self.engine.set_settings(typing);
        // Pick up the saved file so the watcher does not report it later.
        let _ = self.reload_if_changed();
        commit
    }

    /// Keep the engine's date (for the `tarikh` suggestions) current.
    /// Looking at the clock once a minute is plenty.
    pub fn refresh_today(&mut self) {
        if self
            .today_checked
            .is_none_or(|t| t.elapsed() >= Duration::from_secs(60))
        {
            self.engine.set_today(avro_shared::clock::local_today());
            self.today_checked = Some(Instant::now());
        }
    }

    pub fn save_choices(&mut self, force: bool) {
        if force || self.last_save.elapsed() > SAVE_INTERVAL {
            if let Err(e) = userdata::save_choices(self.engine.memory_mut()) {
                log::warn!("could not save remembered choices: {e}");
            }
            self.last_save = Instant::now();
        }
    }
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

/// Run `f` with the state (created on first use). Returns `None` if the
/// state is already borrowed (a re-entrant call), in which case the caller
/// should do nothing / pass the key on.
pub fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    STATE.with(|cell| {
        let Ok(mut slot) = cell.try_borrow_mut() else {
            log::warn!("re-entrant call into the engine ignored");
            return None;
        };
        let state = slot.get_or_insert_with(State::new);
        Some(f(state))
    })
}

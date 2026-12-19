//! `AvroRevivedInputController`, the `IMKInputController` subclass named in
//! Info.plist (`InputMethodServerControllerClass`). InputMethodKit creates
//! one per text-input session and calls it on the main thread.
//!
//! Applying a key result follows `avro_core::engine`: insert `commit` first,
//! then return NO when the key was not handled so the application processes
//! the key itself (on macOS that ordering is reliable).

use std::cell::{Cell, RefCell};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, Message, define_class, msg_send};
use objc2_app_kit::{NSEvent, NSEventMask, NSEventType, NSMenu};
use objc2_foundation::{NSObject, NSUInteger};
use objc2_input_method_kit::IMKInputController;

use super::candidates::{self, PanelContent};
use super::state::{State, with_state};
use super::{client, guard, menu};
use crate::keymap;

/// Suggestions shown at once; longer lists are paged around the selection.
const PAGE_SIZE: usize = 9;

define_class!(
    // SAFETY: IMKInputController may be subclassed (that is how InputMethodKit
    // is used); we add no ivars and do not implement Drop.
    #[unsafe(super(IMKInputController, NSObject))]
    #[name = "AvroRevivedInputController"]
    pub struct Controller;

    impl Controller {
        /// `- (BOOL)handleEvent:(NSEvent *)event client:(id)sender`
        #[unsafe(method(handleEvent:client:))]
        fn handle_event(&self, event: Option<&NSEvent>, sender: Option<&AnyObject>) -> bool {
            guard("handleEvent:client:", false, || self.on_event(event, sender))
        }

        /// `- (NSUInteger)recognizedEvents:(id)sender`
        #[unsafe(method(recognizedEvents:))]
        fn recognized_events(&self, _sender: Option<&AnyObject>) -> NSUInteger {
            (NSEventMask::KeyDown | NSEventMask::FlagsChanged).0 as NSUInteger
        }

        /// `- (void)activateServer:(id)sender` — a text field got focus.
        #[unsafe(method(activateServer:))]
        fn activate_server(&self, sender: Option<&AnyObject>) {
            guard("activateServer:", (), || self.on_activate(sender));
            // SAFETY: same selector and argument as the superclass method.
            unsafe {
                let _: () = msg_send![super(self), activateServer: sender];
            }
        }

        /// `- (void)deactivateServer:(id)sender` — focus left the text field
        /// (or another input source was chosen). Finish the word so that
        /// typed text is never lost.
        #[unsafe(method(deactivateServer:))]
        fn deactivate_server(&self, sender: Option<&AnyObject>) {
            guard("deactivateServer:", (), || self.finish_word(sender, true));
            // SAFETY: same selector and argument as the superclass method.
            unsafe {
                let _: () = msg_send![super(self), deactivateServer: sender];
            }
        }

        /// `- (void)commitComposition:(id)sender` — the application wants the
        /// marked text committed (mouse click in the document, …).
        #[unsafe(method(commitComposition:))]
        fn commit_composition(&self, sender: Option<&AnyObject>) {
            guard("commitComposition:", (), || self.finish_word(sender, false));
        }

        /// `- (NSMenu *)menu` — the input menu in the menu bar.
        #[unsafe(method_id(menu))]
        fn input_menu(&self) -> Option<Retained<NSMenu>> {
            guard("menu", None, || {
                let mtm = MainThreadMarker::new()?;
                Some(menu::build(mtm))
            })
        }

        /// `- (void)showPreferences:(id)sender` (input menu "Preferences…").
        #[unsafe(method(showPreferences:))]
        fn show_preferences(&self, _sender: Option<&AnyObject>) {
            guard("showPreferences:", (), menu::open_settings);
        }

        // --- input menu actions (see menu.rs) ---

        #[unsafe(method(avroToggleMode:))]
        fn toggle_mode_action(&self, _sender: Option<&AnyObject>) {
            guard("avroToggleMode:", (), || {
                self.apply_change(|s| s.engine.toggle_mode());
            });
        }

        #[unsafe(method(avroSelectLayout:))]
        fn select_layout_action(&self, sender: Option<&AnyObject>) {
            guard("avroSelectLayout:", (), || {
                let Some(id) = menu::layout_id_from_sender(sender) else { return };
                log::info!("layout chosen from the input menu: {id}");
                self.apply_change(|s| s.change_config(move |c| c.typing.layout.clone_from(&id)));
            });
        }

        #[unsafe(method(avroToggleSuggestions:))]
        fn toggle_suggestions_action(&self, _sender: Option<&AnyObject>) {
            guard("avroToggleSuggestions:", (), || {
                self.apply_change(|s| {
                    // What the menu showed, not what the file says now.
                    let on = !s.engine.settings().suggestions;
                    s.change_config(move |c| c.typing.suggestions = on)
                });
            });
        }

        #[unsafe(method(avroOpenSettings:))]
        fn open_settings_action(&self, _sender: Option<&AnyObject>) {
            guard("avroOpenSettings:", (), menu::open_settings);
        }
    }
);

/// What to do in the client after the engine changed.
#[derive(Debug, Default)]
pub struct Update {
    /// Finished text to insert (replaces the marked text).
    commit: Option<String>,
    /// New marked text; `Some("")` removes it, `None` leaves it alone.
    marked: Option<String>,
    /// Suggestion window contents; `None` hides it.
    panel: Option<PanelContent>,
}

/// Describe the engine's current state as an [`Update`], after `commit`.
fn update(s: &mut State, commit: Option<String>) -> Update {
    let commit = commit.filter(|c| !c.is_empty());
    // insertText: replaces the marked text, so after a commit there is none.
    let had_marked = s.marked_shown && commit.is_none();
    let preedit = if s.engine.is_composing() {
        s.engine.preedit()
    } else {
        String::new()
    };
    s.marked_shown = !preedit.is_empty();
    let marked = if !preedit.is_empty() {
        Some(preedit)
    } else if had_marked {
        Some(String::new())
    } else {
        None
    };

    let e = &s.engine;
    let ui = &s.config().ui;
    let items = e.candidates();
    let panel = (e.show_candidates() && !items.is_empty()).then(|| {
        let selected = e.selected().min(items.len() - 1);
        let first = selected / PAGE_SIZE * PAGE_SIZE;
        let page = &items[first..(first + PAGE_SIZE).min(items.len())];
        PanelContent {
            hint: (ui.show_typed_letters && !e.roman().is_empty()).then(|| e.roman().to_string()),
            items: page.to_vec(),
            first_index: first,
            selected: selected - first,
            font_points: f64::from(ui.text_size.candidate_points()),
            high_contrast: ui.high_contrast,
        }
    });
    Update {
        commit,
        marked,
        panel,
    }
}

thread_local! {
    /// We are inside [`apply`], talking to the client.
    static APPLYING: Cell<bool> = const { Cell::new(false) };
}

/// Carry out an [`Update`] in `client`.
fn apply(controller: &Controller, client_obj: &AnyObject, u: Update, mtm: MainThreadMarker) {
    struct Reset(bool);
    impl Drop for Reset {
        fn drop(&mut self) {
            APPLYING.with(|a| a.set(self.0));
        }
    }
    let _reset = Reset(APPLYING.with(|a| a.replace(true)));
    if let Some(c) = &u.commit {
        client::insert_text(client_obj, c);
    }
    if let Some(m) = &u.marked {
        client::set_marked_text(controller, client_obj, m);
    }
    match u.panel {
        Some(p) => candidates::show(mtm, p, client::caret_rect(client_obj)),
        None => candidates::hide(),
    }
}

/// Some applications answer `insertText:` / `setMarkedText:` by asking the
/// input method to commit. The engine already moved on at that point, so
/// such a nested request must not flush the next word.
fn applying() -> bool {
    APPLYING.with(Cell::get)
}

/// The session that received the last key, for clicks in the suggestion
/// window (which arrive outside any InputMethodKit callback).
struct Focus {
    controller: Retained<Controller>,
    client: Retained<AnyObject>,
}

thread_local! {
    static FOCUS: RefCell<Option<Focus>> = const { RefCell::new(None) };
}

fn set_focus(controller: &Controller, client: &AnyObject) {
    FOCUS.with(|f| {
        if let Ok(mut f) = f.try_borrow_mut() {
            let same = f.as_ref().is_some_and(|x| {
                std::ptr::eq(&*x.controller, controller) && std::ptr::eq(&*x.client, client)
            });
            if !same {
                *f = Some(Focus {
                    controller: controller.retain(),
                    client: client.retain(),
                });
            }
        }
    });
}

fn clear_focus(controller: &Controller) {
    FOCUS.with(|f| {
        if let Ok(mut f) = f.try_borrow_mut()
            && f.as_ref()
                .is_some_and(|x| std::ptr::eq(&*x.controller, controller))
        {
            *f = None;
        }
    });
}

/// Suggestion `index` (engine index) was clicked in the suggestion window.
pub fn candidate_clicked(index: usize) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let focus = FOCUS.with(|f| {
        f.try_borrow()
            .ok()
            .and_then(|f| f.as_ref().map(|x| (x.controller.clone(), x.client.clone())))
    });
    let Some((controller, client_obj)) = focus else {
        candidates::hide();
        return;
    };
    let Some(u) = with_state(|s| {
        let commit = s.engine.commit_candidate(index);
        update(s, commit)
    }) else {
        return;
    };
    apply(&controller, &client_obj, u, mtm);
}

impl Controller {
    /// `[self client]` — the current client of this session.
    fn current_client(&self) -> Option<Retained<AnyObject>> {
        // SAFETY: `-[IMKInputController client]` returns `id<IMKTextInput>` (or nil).
        client::objc_call("client", || unsafe { msg_send![self, client] }).flatten()
    }

    /// `sender` when it is given, else `[self client]`.
    fn client_or(&self, sender: Option<&AnyObject>) -> Option<Retained<AnyObject>> {
        sender.map(|s| s.retain()).or_else(|| self.current_client())
    }

    fn on_event(&self, event: Option<&NSEvent>, sender: Option<&AnyObject>) -> bool {
        let Some(event) = event else { return false };
        if event.r#type() != NSEventType::KeyDown {
            // Modifier changes (FlagsChanged) belong to the application.
            return false;
        }
        let Some(mtm) = MainThreadMarker::new() else {
            return false;
        };
        let Some(client_obj) = self.client_or(sender) else {
            return false;
        };
        let vk = event.keyCode();
        let flags = event.modifierFlags().0;

        let result = with_state(|s| {
            // Right Option is AltGr only for fixed layouts; with Avro
            // Phonetic every Option key keeps its usual macOS meaning.
            let key = keymap::key_input(vk, flags, !s.engine.is_phonetic());
            let shortcut = s.config().ui.toggle_shortcut.clone();
            if keymap::matches_shortcut(&shortcut, vk, &key.mods) {
                let commit = s.engine.toggle_mode();
                return (true, update(s, commit));
            }
            s.refresh_today();
            let r = s.engine.process_key(&key);
            s.save_choices(false);
            (r.handled, update(s, r.commit))
        });
        let Some((handled, u)) = result else {
            return false;
        };
        set_focus(self, &client_obj);
        apply(self, &client_obj, u, mtm);
        handled
    }

    fn on_activate(&self, sender: Option<&AnyObject>) {
        let client_obj = self.client_or(sender);
        let commit = with_state(|s| {
            s.marked_shown = false;
            s.reload_if_changed()
        })
        .flatten();
        if let (Some(c), Some(cl)) = (commit, &client_obj) {
            client::insert_text(cl, &c);
        }
        if let Some(cl) = &client_obj {
            set_focus(self, cl);
        }
        candidates::hide();
    }

    /// Commit the word being composed into the client and hide the window.
    fn finish_word(&self, sender: Option<&AnyObject>, losing_focus: bool) {
        if applying() {
            log::debug!("nested commit request while updating the client ignored");
            return;
        }
        let u = with_state(|s| {
            let commit = s.engine.flush();
            let u = update(s, commit);
            s.marked_shown = false;
            if losing_focus {
                s.save_choices(true);
            }
            u
        });
        let client_obj = self.client_or(sender);
        match (u, client_obj, MainThreadMarker::new()) {
            (Some(u), Some(cl), Some(mtm)) => apply(self, &cl, Update { panel: None, ..u }, mtm),
            _ => candidates::hide(),
        }
        if losing_focus {
            clear_focus(self);
        }
    }

    /// Run a change on the state (mode switch, layout, settings) that may
    /// finish the current word, then refresh the client.
    fn apply_change(&self, change: impl FnOnce(&mut State) -> Option<String>) {
        let Some(u) = with_state(|s| {
            let commit = change(s);
            update(s, commit)
        }) else {
            return;
        };
        match (self.current_client(), MainThreadMarker::new()) {
            (Some(cl), Some(mtm)) => apply(self, &cl, Update { panel: None, ..u }, mtm),
            _ => candidates::hide(),
        }
    }
}

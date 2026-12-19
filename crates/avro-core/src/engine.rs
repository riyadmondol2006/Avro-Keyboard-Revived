//! The typing state machine shared by every platform frontend.
//!
//! ```text
//!   key press ──► Engine::process_key ──► KeyResult { handled, commit }
//!                       │
//!                       ├─ preedit()     word being composed (underlined)
//!                       ├─ candidates()  suggestion list
//!                       └─ selected()    highlighted suggestion
//! ```
//!
//! Frontends must:
//! 1. insert `commit` (if any) into the application, then
//! 2. if `handled` is false, let the application process the key normally,
//! 3. redraw the preedit and the suggestion window.

use std::sync::Arc;

use crate::autocorrect::AutoCorrect;
use crate::bijoy;
use crate::fixed::{self, FixedEngine};
use crate::keys::{KeyCode, KeyInput};
use crate::settings::{EngineSettings, PHONETIC_LAYOUT_ID};
use crate::suggest::{ChoiceMemory, Suggester};

/// What the frontend should do after a key press.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyResult {
    /// The engine consumed the key; do not pass it to the application.
    pub handled: bool,
    /// Text to insert into the application *before* the key (if the key
    /// is passed on).
    pub commit: Option<String>,
}

impl KeyResult {
    /// Key consumed, nothing to insert.
    pub fn consumed() -> Self {
        Self {
            handled: true,
            commit: None,
        }
    }
    /// Key not consumed, nothing to insert.
    pub fn pass() -> Self {
        Self {
            handled: false,
            commit: None,
        }
    }
    /// Insert `text` and let the key through.
    pub fn commit_and_pass(text: Option<String>) -> Self {
        Self {
            handled: false,
            commit: text,
        }
    }
    /// Insert `text` and swallow the key.
    pub fn commit_and_consume(text: Option<String>) -> Self {
        Self {
            handled: true,
            commit: text,
        }
    }
}

/// Bangla typing or plain English (keys pass straight through).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputMode {
    #[default]
    Bangla,
    English,
}

#[derive(Debug, Default)]
struct PhoneticState {
    roman: String,
    /// How many letters each key added to `roman` (the number-pad dot adds
    /// two: `.` + `` ` ``), so Backspace takes back one key at a time.
    key_lens: Vec<u8>,
    items: Vec<String>,
    selected: usize,
    /// The item picked automatically for the current letters. Only a
    /// different choice is remembered.
    default_selected: usize,
    /// Items before this index came from the suggester; the ones after it
    /// (today's date) are never remembered.
    suggested: usize,
    suggester: Suggester,
}

/// Phonetic words that offer today's date as suggestions (তারিখ, আজকের
/// তারিখ).
const DATE_WORDS: [&str; 2] = ["tarikh", "ajkertarikh"];

/// The engine. One instance per input context (text field / window).
#[derive(Debug)]
pub struct Engine {
    settings: EngineSettings,
    autocorrect: Arc<AutoCorrect>,
    memory: ChoiceMemory,
    mode: InputMode,
    phonetic: PhoneticState,
    fixed: Option<FixedEngine>,
    /// The local date `(year, month, day)`, set by the frontend.
    today: Option<(i32, u32, u32)>,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new(EngineSettings::default())
    }
}

impl Engine {
    pub fn new(settings: EngineSettings) -> Self {
        let mut e = Self {
            settings: EngineSettings::default(),
            autocorrect: Arc::new(AutoCorrect::builtin()),
            memory: ChoiceMemory::default(),
            mode: InputMode::Bangla,
            phonetic: PhoneticState::default(),
            fixed: None,
            today: None,
        };
        e.set_settings(settings);
        e
    }

    /// Apply new settings (e.g. after the settings app saved the config).
    /// Any word being composed is discarded, so call [`Engine::flush`] first
    /// if it should be kept.
    pub fn set_settings(&mut self, settings: EngineSettings) {
        self.reset();
        self.fixed = if settings.layout == PHONETIC_LAYOUT_ID {
            None
        } else {
            fixed::builtin_layout(&settings.layout).map(|l| {
                let mut f = FixedEngine::new(l, settings.fixed);
                f.set_numpad_bangla(settings.fixed.numpad_bangla);
                f
            })
        };
        self.settings = settings;
    }

    pub fn settings(&self) -> &EngineSettings {
        &self.settings
    }

    /// Replace the autocorrect dictionary (built-in + the user's entries).
    pub fn set_autocorrect(&mut self, ac: Arc<AutoCorrect>) {
        self.autocorrect = ac;
    }

    pub fn memory(&self) -> &ChoiceMemory {
        &self.memory
    }

    pub fn memory_mut(&mut self) -> &mut ChoiceMemory {
        &mut self.memory
    }

    pub fn set_memory(&mut self, memory: ChoiceMemory) {
        self.memory = memory;
    }

    pub fn mode(&self) -> InputMode {
        self.mode
    }

    /// Tell the engine today's local date `(year, month, day)`. Typing
    /// `tarikh` (or `ajkertarikh`) then also suggests the date in Bangla,
    /// e.g. "২০ ডিসেম্বর ২০২৬" and "৫ পৌষ ১৪৩৩ বঙ্গাব্দ". `None` turns that
    /// off. Cheap; frontends call it whenever the date may have changed.
    pub fn set_today(&mut self, today: Option<(i32, u32, u32)>) {
        self.today = today;
    }

    /// Switch between Bangla and English. Returns text to commit (the word
    /// being composed) if any.
    pub fn set_mode(&mut self, mode: InputMode) -> Option<String> {
        let out = self.flush();
        self.mode = mode;
        out
    }

    pub fn toggle_mode(&mut self) -> Option<String> {
        let next = match self.mode {
            InputMode::Bangla => InputMode::English,
            InputMode::English => InputMode::Bangla,
        };
        self.set_mode(next)
    }

    /// Is the active layout Avro Phonetic?
    pub fn is_phonetic(&self) -> bool {
        self.fixed.is_none()
    }

    /// True while a word is being composed.
    pub fn is_composing(&self) -> bool {
        match &self.fixed {
            Some(f) => f.is_composing(),
            None => !self.phonetic.roman.is_empty(),
        }
    }

    /// The Bangla word being composed (what the application should show
    /// underlined). Already converted to Bijoy when that output is enabled.
    pub fn preedit(&self) -> String {
        self.output(self.raw_preedit())
    }

    fn raw_preedit(&self) -> &str {
        match &self.fixed {
            Some(f) => f.text(),
            None => self
                .phonetic
                .items
                .get(self.phonetic.selected)
                .map(String::as_str)
                .unwrap_or(""),
        }
    }

    /// The English letters typed for the current word (phonetic only).
    pub fn roman(&self) -> &str {
        &self.phonetic.roman
    }

    /// Suggestions for the current word (empty for fixed layouts or when
    /// suggestions are turned off and there is only one choice).
    pub fn candidates(&self) -> &[String] {
        if self.fixed.is_some() {
            &[]
        } else {
            &self.phonetic.items
        }
    }

    /// Index of the highlighted suggestion.
    pub fn selected(&self) -> usize {
        self.phonetic.selected
    }

    /// Should a suggestion window be shown right now?
    pub fn show_candidates(&self) -> bool {
        self.fixed.is_none() && !self.phonetic.roman.is_empty() && self.settings.suggestions
    }

    /// Highlight suggestion `index` (e.g. arrow keys or mouse hover). The
    /// choice is remembered only if the word is then committed with it.
    pub fn select(&mut self, index: usize) {
        if index < self.phonetic.items.len() {
            self.phonetic.selected = index;
        }
    }

    /// The user clicked suggestion `index`: commit it.
    pub fn commit_candidate(&mut self, index: usize) -> Option<String> {
        self.select(index);
        self.flush()
    }

    /// Finish the current word and return it (focus lost, mode switched,
    /// mouse click in the document, ...).
    pub fn flush(&mut self) -> Option<String> {
        let text = match &mut self.fixed {
            Some(f) => f.flush(),
            None => {
                let t = self.raw_preedit().to_string();
                let had_word = !self.phonetic.roman.is_empty();
                if had_word {
                    self.remember_choice();
                }
                self.reset_phonetic();
                if had_word && !t.is_empty() {
                    Some(t)
                } else {
                    None
                }
            }
        };
        text.map(|t| self.output(&t))
    }

    /// Throw away the current word.
    pub fn reset(&mut self) {
        self.reset_phonetic();
        if let Some(f) = &mut self.fixed {
            f.reset();
        }
    }

    fn reset_phonetic(&mut self) {
        let p = &mut self.phonetic;
        p.roman.clear();
        p.key_lens.clear();
        p.items.clear();
        p.selected = 0;
        p.default_selected = 0;
        p.suggested = 0;
        p.suggester.reset();
    }

    fn output(&self, s: &str) -> String {
        if self.settings.output_bijoy {
            bijoy::unicode_to_bijoy(s)
        } else {
            s.to_string()
        }
    }

    /// Process one key press. See the module docs.
    pub fn process_key(&mut self, key: &KeyInput) -> KeyResult {
        if self.mode == InputMode::English {
            return KeyResult::pass();
        }
        let code = key.code;
        if code == KeyCode::Modifier {
            return KeyResult::pass();
        }
        if key.mods.has_shortcut_modifier() {
            // Ctrl+C, Alt+Tab, ... finish the word first.
            return KeyResult::commit_and_pass(self.flush());
        }
        if self.settings.english_digits
            && let Some(digit) = english_digit(key)
        {
            // Typed by the engine rather than passed on, so it is "1" even
            // when the system keyboard underneath is not a US one.
            let mut text = self.flush().unwrap_or_default();
            text.push(digit);
            return KeyResult::commit_and_consume(Some(text));
        }
        let composing = self.is_composing();
        match code {
            KeyCode::Space | KeyCode::Enter | KeyCode::NumpadEnter => {
                KeyResult::commit_and_pass(self.flush())
            }
            KeyCode::Escape => {
                if composing {
                    KeyResult::commit_and_consume(self.flush())
                } else {
                    // Drop any pending state (e.g. a kar waiting for its
                    // consonant in old-style typing).
                    self.reset();
                    KeyResult::pass()
                }
            }
            KeyCode::Tab => {
                if composing
                    && self.fixed.is_none()
                    && self.settings.tab_selects_next
                    && self.phonetic.items.len() > 1
                {
                    if key.mods.shift {
                        self.move_selection(-1)
                    } else {
                        self.move_selection(1)
                    }
                    KeyResult::consumed()
                } else {
                    KeyResult::commit_and_pass(self.flush())
                }
            }
            KeyCode::Up | KeyCode::Down => {
                if composing && self.fixed.is_none() && self.phonetic.items.len() > 1 {
                    self.move_selection(if code == KeyCode::Up { -1 } else { 1 });
                    KeyResult::consumed()
                } else {
                    KeyResult::commit_and_pass(self.flush())
                }
            }
            KeyCode::Backspace => {
                if let Some(f) = &mut self.fixed {
                    return f.process_key(key);
                }
                if !composing {
                    return KeyResult::pass();
                }
                // Take back the whole key: one Backspace after the number-pad
                // dot (typed as ".`") must not leave "." alone, which is a dari.
                let n = self.phonetic.key_lens.pop().unwrap_or(1);
                for _ in 0..n {
                    self.phonetic.roman.pop();
                }
                if self.phonetic.roman.is_empty() {
                    self.reset_phonetic();
                } else {
                    self.update_phonetic();
                }
                KeyResult::consumed()
            }
            KeyCode::Left
            | KeyCode::Right
            | KeyCode::Home
            | KeyCode::End
            | KeyCode::PageUp
            | KeyCode::PageDown
            | KeyCode::Delete
            | KeyCode::Insert
            | KeyCode::Other => KeyResult::commit_and_pass(self.flush()),
            _ => {
                if let Some(f) = &mut self.fixed {
                    let r = f.process_key(key);
                    return KeyResult {
                        handled: r.handled,
                        commit: r.commit.map(|t| self.output(&t)),
                    };
                }
                self.phonetic_char(key)
            }
        }
    }

    fn phonetic_char(&mut self, key: &KeyInput) -> KeyResult {
        let text: String = match key.code {
            KeyCode::NumpadDecimal => ".`".into(),
            KeyCode::Backslash if key.mods.shift && self.settings.pipe_types_dot => ".`".into(),
            _ => match key.us_char() {
                Some(c) => c.to_string(),
                None => return KeyResult::commit_and_pass(self.flush()),
            },
        };
        self.phonetic.roman.push_str(&text);
        let n = text.chars().count().min(u8::MAX.into()) as u8;
        self.phonetic.key_lens.push(n);
        self.update_phonetic();
        KeyResult::consumed()
    }

    /// Feed a whole English string (used by the practice box and tests).
    pub fn type_text(&mut self, english: &str) -> String {
        let mut out = String::new();
        for c in english.chars() {
            let input = match crate::keys::key_for_us_char(c) {
                Some((code, shift)) => KeyInput::new(
                    code,
                    crate::keys::Modifiers {
                        shift,
                        ..Default::default()
                    },
                ),
                None => {
                    if let Some(t) = self.flush() {
                        out.push_str(&t);
                    }
                    out.push(c);
                    continue;
                }
            };
            let r = self.process_key(&input);
            if let Some(t) = r.commit {
                out.push_str(&t);
            }
            if !r.handled
                && let Some(ch) = input.us_char()
            {
                out.push(ch);
            }
        }
        if let Some(t) = self.flush() {
            out.push_str(&t);
        }
        out
    }

    fn update_phonetic(&mut self) {
        let p = &mut self.phonetic;
        let s = p
            .suggester
            .suggest(&p.roman, &self.settings, &self.autocorrect, &self.memory);
        p.items = s.items;
        p.selected = s.selected;
        p.default_selected = s.selected;
        p.suggested = p.items.len();
        if let Some((y, m, d)) = self.today
            && self.settings.suggestions
            && DATE_WORDS.contains(&p.roman.as_str())
        {
            // After the words, so তারিখ stays the default.
            for date in [
                crate::date::gregorian_bangla(y, m, d),
                crate::date::bangabda(y, m, d),
            ] {
                if !date.is_empty() && !p.items.contains(&date) {
                    p.items.push(date);
                }
            }
        }
    }

    fn move_selection(&mut self, delta: isize) {
        let n = self.phonetic.items.len() as isize;
        if n == 0 {
            return;
        }
        let i = (self.phonetic.selected as isize + delta).rem_euclid(n);
        self.phonetic.selected = i as usize;
    }

    /// The word is being committed: remember the suggestion if the user
    /// picked another one than the automatic choice. Browsing the list and
    /// then typing on does not count (the next letter picks again).
    fn remember_choice(&mut self) {
        if !self.settings.remember_choices || self.fixed.is_some() {
            return;
        }
        let p = &self.phonetic;
        if p.selected >= p.suggested {
            // Today's date: tomorrow it would be wrong.
            return;
        }
        let (Some(item), Some(default)) =
            (p.items.get(p.selected), p.items.get(p.default_selected))
        else {
            return;
        };
        if item == default {
            return;
        }
        let (_, mid, _) = crate::suggest::cut_text(&p.roman);
        if !mid.trim().is_empty() {
            let item = item.clone();
            self.memory.set(&mid, &item);
        }
    }
}

/// The English digit a digit key types with the "English digits" option:
/// the top row without Shift or AltGr (those keep their symbols), and the
/// number pad.
fn english_digit(key: &KeyInput) -> Option<char> {
    use KeyCode::*;
    if key.mods.shift || key.mods.altgr {
        return None;
    }
    let n = match key.code {
        Digit0 | Numpad0 => 0,
        Digit1 | Numpad1 => 1,
        Digit2 | Numpad2 => 2,
        Digit3 | Numpad3 => 3,
        Digit4 | Numpad4 => 4,
        Digit5 | Numpad5 => 5,
        Digit6 | Numpad6 => 6,
        Digit7 | Numpad7 => 7,
        Digit8 | Numpad8 => 8,
        Digit9 | Numpad9 => 9,
        _ => return None,
    };
    Some(char::from(b'0' + n))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::Modifiers;

    #[test]
    fn types_sentence() {
        let mut e = Engine::default();
        assert_eq!(e.type_text("ami banglay gan gai"), "আমি বাংলা\u{9DF} গান গাই");
    }

    #[test]
    fn space_commits_word() {
        let mut e = Engine::default();
        for c in [KeyCode::A, KeyCode::M, KeyCode::I] {
            assert!(e.process_key(&KeyInput::plain(c)).handled);
        }
        assert_eq!(e.preedit(), "আমি");
        assert!(e.show_candidates());
        let r = e.process_key(&KeyInput::plain(KeyCode::Space));
        assert_eq!(
            r,
            KeyResult {
                handled: false,
                commit: Some("আমি".into())
            }
        );
        assert!(!e.is_composing());
    }

    #[test]
    fn backspace_edits_roman() {
        let mut e = Engine::default();
        for c in [KeyCode::K, KeyCode::A, KeyCode::L] {
            e.process_key(&KeyInput::plain(c));
        }
        e.process_key(&KeyInput::plain(KeyCode::Backspace));
        assert_eq!(e.roman(), "ka");
        e.process_key(&KeyInput::plain(KeyCode::Backspace));
        e.process_key(&KeyInput::plain(KeyCode::Backspace));
        assert!(!e.is_composing());
        // Not composing: Backspace goes to the application.
        assert!(!e.process_key(&KeyInput::plain(KeyCode::Backspace)).handled);
    }

    #[test]
    fn arrows_change_suggestion() {
        let mut e = Engine::default();
        e.type_text("");
        for c in [KeyCode::K, KeyCode::E, KeyCode::M, KeyCode::O, KeyCode::N] {
            e.process_key(&KeyInput::plain(c));
        }
        let first = e.preedit();
        assert!(e.candidates().len() > 1);
        assert!(e.process_key(&KeyInput::plain(KeyCode::Down)).handled);
        let chosen = e.preedit();
        assert_ne!(chosen, first);
        // Remembered when the word is committed with it.
        assert!(e.memory().get("kemon").is_none());
        let r = e.process_key(&KeyInput::plain(KeyCode::Space));
        assert_eq!(r.commit.as_deref(), Some(chosen.as_str()));
        assert_eq!(e.memory().get("kemon"), Some(chosen.as_str()));
    }

    #[test]
    fn browsing_suggestions_is_not_a_choice() {
        // kemo, Down, then n + Space: the user typed on, so neither the
        // browsed কেমও nor the automatic কেমন is remembered.
        let mut e = Engine::default();
        for c in [KeyCode::K, KeyCode::E, KeyCode::M, KeyCode::O] {
            e.process_key(&KeyInput::plain(c));
        }
        e.process_key(&KeyInput::plain(KeyCode::Down));
        e.process_key(&KeyInput::plain(KeyCode::N));
        let r = e.process_key(&KeyInput::plain(KeyCode::Space));
        assert_eq!(r.commit.as_deref(), Some("কেমন"));
        assert_eq!(e.memory().get("kemo"), None);
        assert_eq!(e.memory().get("kemon"), None);
        assert!(!e.memory().is_dirty());

        // Going back to the automatic choice before committing: nothing new.
        for c in [KeyCode::K, KeyCode::E, KeyCode::M, KeyCode::O, KeyCode::N] {
            e.process_key(&KeyInput::plain(c));
        }
        e.process_key(&KeyInput::plain(KeyCode::Down));
        e.process_key(&KeyInput::plain(KeyCode::Up));
        e.process_key(&KeyInput::plain(KeyCode::Space));
        assert!(!e.memory().is_dirty());

        // A click on a suggestion is a choice.
        for c in [KeyCode::K, KeyCode::E, KeyCode::M, KeyCode::O, KeyCode::N] {
            e.process_key(&KeyInput::plain(c));
        }
        let other = e.candidates()[e.selected() + 1].clone();
        assert_eq!(e.commit_candidate(e.selected() + 1), Some(other.clone()));
        assert_eq!(e.memory().get("kemon"), Some(other.as_str()));
    }

    #[test]
    fn backspace_after_numpad_dot() {
        // Number-pad 1 . gives "১."; one Backspace must give "১", not the
        // dari "১।".
        let mut e = Engine::default();
        e.process_key(&KeyInput::plain(KeyCode::Numpad1));
        e.process_key(&KeyInput::plain(KeyCode::NumpadDecimal));
        assert_eq!(e.preedit(), "১.");
        e.process_key(&KeyInput::plain(KeyCode::Backspace));
        assert_eq!(e.preedit(), "১");
        assert_eq!(e.roman(), "1");
        // Shift+\ types a dot the same way.
        e.process_key(&KeyInput::shifted(KeyCode::Backslash));
        assert_eq!(e.preedit(), "১.");
        e.process_key(&KeyInput::plain(KeyCode::Backspace));
        assert_eq!(e.preedit(), "১");
        // Plain letters still go one at a time.
        e.process_key(&KeyInput::plain(KeyCode::K));
        e.process_key(&KeyInput::plain(KeyCode::Backspace));
        assert_eq!(e.roman(), "1");
    }

    #[test]
    fn shortcuts_flush_and_pass() {
        let mut e = Engine::default();
        e.process_key(&KeyInput::plain(KeyCode::A));
        let r = e.process_key(&KeyInput::new(
            KeyCode::C,
            Modifiers {
                ctrl: true,
                ..Default::default()
            },
        ));
        assert!(!r.handled);
        assert_eq!(r.commit.as_deref(), Some("আ"));
    }

    #[test]
    fn english_digits_option() {
        let on = EngineSettings {
            english_digits: true,
            ..Default::default()
        };
        // Phonetic: a phone number, and a digit right after a word.
        let mut e = Engine::new(on.clone());
        assert_eq!(e.type_text("ami 01712-345678"), "আমি 01712-345678");
        assert_eq!(e.type_text("ami2"), "আমি2");
        for c in [KeyCode::A, KeyCode::M, KeyCode::I] {
            e.process_key(&KeyInput::plain(c));
        }
        assert_eq!(
            e.process_key(&KeyInput::plain(KeyCode::Numpad5)),
            KeyResult::commit_and_consume(Some("আমি5".into()))
        );
        assert!(!e.is_composing());
        // Shift+digit keeps its symbol.
        assert_eq!(e.type_text("1!"), "1!");

        // Fixed layout: top row and number pad (Bangla number pad on).
        let mut e = Engine::new(EngineSettings {
            layout: "probhat".into(),
            ..on.clone()
        });
        e.process_key(&KeyInput::plain(KeyCode::K));
        assert_eq!(
            e.process_key(&KeyInput::plain(KeyCode::Digit1)),
            KeyResult::commit_and_consume(Some("ক1".into()))
        );
        assert_eq!(
            e.process_key(&KeyInput::plain(KeyCode::Numpad2)),
            KeyResult::commit_and_consume(Some("2".into()))
        );
        assert_eq!(e.type_text("1"), "1");
        // AltGr+1 still types the layout's character.
        let altgr = KeyInput::new(
            KeyCode::Digit1,
            Modifiers {
                altgr: true,
                ..Default::default()
            },
        );
        assert!(e.process_key(&altgr).handled);
        assert_eq!(e.flush().as_deref(), Some("৴"));

        // Off (the default): Bangla digits as before.
        let mut e = Engine::default();
        assert_eq!(e.type_text("01712"), "০১৭১২");
        let mut e = Engine::new(EngineSettings {
            layout: "probhat".into(),
            ..Default::default()
        });
        assert_eq!(e.type_text("1"), "১");
    }

    #[test]
    fn todays_date_suggestions() {
        let mut e = Engine::default();
        e.set_today(Some((2026, 12, 20)));
        let type_word = |e: &mut Engine, w: &str| {
            for c in w.chars() {
                let (code, _) = crate::keys::key_for_us_char(c).unwrap();
                e.process_key(&KeyInput::plain(code));
            }
        };
        type_word(&mut e, "tarikh");
        assert_eq!(e.preedit(), "তারিখ");
        let n = e.candidates().len();
        assert_eq!(
            &e.candidates()[n - 2..],
            ["২০ ডিসেম্বর ২০২৬", "৫ পৌষ ১৪৩৩ বঙ্গাব্দ"]
        );
        // Picking the date commits it but does not remember it.
        assert_eq!(
            e.commit_candidate(n - 1).as_deref(),
            Some("৫ পৌষ ১৪৩৩ বঙ্গাব্দ")
        );
        assert_eq!(e.memory().get("tarikh"), None);

        type_word(&mut e, "ajkertarikh");
        assert!(e.candidates().iter().any(|c| c == "২০ ডিসেম্বর ২০২৬"));
        e.reset();
        // Other words, no date, or suggestions off: nothing extra.
        type_word(&mut e, "tari");
        assert!(!e.candidates().iter().any(|c| c.contains("২০২৬")));
        e.reset();
        e.set_today(None);
        type_word(&mut e, "tarikh");
        assert!(!e.candidates().iter().any(|c| c.contains("২০২৬")));
        e.reset();
        e.set_settings(EngineSettings {
            suggestions: false,
            ..Default::default()
        });
        e.set_today(Some((2026, 12, 20)));
        type_word(&mut e, "tarikh");
        assert_eq!(e.candidates(), ["তারিখ"]);
    }

    #[test]
    fn english_mode_passes_everything() {
        let mut e = Engine::default();
        e.set_mode(InputMode::English);
        assert!(!e.process_key(&KeyInput::plain(KeyCode::A)).handled);
    }
}

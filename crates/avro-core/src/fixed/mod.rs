//! Fixed keyboard layouts (Probhat, National/Jatiya, Bornona, Munir Optima,
//! Avro Easy) and the typing rules of the original Avro Keyboard
//! (`clsGenericLayoutModern.pas`, `clsGenericLayoutOld.pas`).
//!
//! The original typed every character straight into the application and
//! remembered the current word (`PrevBanglaT`) plus the last 100 characters
//! (`LastChars`) so a rule could take characters back ("internal
//! backspace") and retype them in another order. Here the word is the
//! preedit ([`FixedEngine::text`]) and the same bookkeeping is kept, so the
//! rules are ported one to one:
//!
//! * modern typing (`clsGenericLayoutModern`): automatic vowel forming,
//!   old style reph, chandra position fix -- see `modern.rs`;
//! * full old style typing (`clsGenericLayoutOld`): e/i/oi-kar typed before
//!   the consonant -- see `old.rs`.

mod layout;
mod modern;
mod old;
mod xml;

#[cfg(test)]
mod tests;

use std::sync::Arc;

pub use layout::{FixedLayout, KeyLevel, builtin_layout, builtin_layouts};

use crate::chars;
use crate::engine::KeyResult;
use crate::keys::{KeyCode, KeyInput};
use crate::settings::FixedOptions;

/// Number of characters the original keeps track of (`TrackL`).
const TRACK_L: usize = 100;

const HASANTA: char = '\u{9CD}';
const CHANDRA: char = '\u{981}';
const RA: char = '\u{9B0}';
const B_A: char = '\u{985}';
const EKAR: char = '\u{9C7}';
const IKAR: char = '\u{9BF}';
const OIKAR: char = '\u{9C8}';

/// `b_R + b_Hasanta`: a key that types reph.
const REPH: &str = "\u{9B0}\u{9CD}";
/// `b_Hasanta + b_Z`: a key that types ya-phala.
const YA_PHALA: &str = "\u{9CD}\u{9AF}";

/// Result of one key in the ported `MyProcessVKeyDown`.
enum Step {
    /// Text to append to the word (`m_Str`). Empty text means the key was
    /// not blocked and goes to the application.
    Emit(String),
    /// Key swallowed without typing anything (`Block := True`).
    Block,
    /// No mapping for the key: the word ends and the key goes to the
    /// application.
    Pass,
}

/// Typing state for one fixed layout.
#[derive(Debug)]
pub struct FixedEngine {
    layout: Arc<FixedLayout>,
    options: FixedOptions,
    /// Original option "NumPadBangla": the numeric keypad types Bangla digits.
    numpad_bangla: bool,
    /// `PrevBanglaT`: the word typed so far (the preedit).
    text: String,
    /// `NewBanglaText`: the word while a key is being processed.
    new_text: String,
    /// `LastChars[1..=TrackL]`; index 0 is `LastChars[1]`, the most recent
    /// character. Unused slots hold a space, like the original.
    last_chars: [char; TRACK_L],
    /// `DeadKey` (modern typing): a kar typed now forms the full vowel.
    dead_key: bool,
    /// `EKarActive`, `IKarActive`, `OIKarActive` (full old style typing): the
    /// kar was typed and waits for its consonant.
    e_kar_active: bool,
    i_kar_active: bool,
    oi_kar_active: bool,
}

impl FixedEngine {
    pub fn new(layout: Arc<FixedLayout>, options: FixedOptions) -> Self {
        Self {
            layout,
            options,
            numpad_bangla: true,
            text: String::new(),
            new_text: String::new(),
            last_chars: [' '; TRACK_L],
            dead_key: false,
            e_kar_active: false,
            i_kar_active: false,
            oi_kar_active: false,
        }
    }

    pub fn layout(&self) -> &Arc<FixedLayout> {
        &self.layout
    }

    pub fn options(&self) -> FixedOptions {
        self.options
    }

    pub fn set_options(&mut self, options: FixedOptions) {
        self.options = options;
    }

    /// Whether the numeric keypad types Bangla digits (original option
    /// "NumPadBangla", on by default). When off, keypad keys go to the
    /// application unchanged.
    pub fn numpad_bangla(&self) -> bool {
        self.numpad_bangla
    }

    pub fn set_numpad_bangla(&mut self, on: bool) {
        self.numpad_bangla = on;
    }

    /// Process a printable key or Backspace (the [`crate::Engine`] handles
    /// Space, Enter, arrows, shortcuts etc. itself).
    pub fn process_key(&mut self, key: &KeyInput) -> KeyResult {
        match key.code {
            KeyCode::Backspace => return self.backspace(),
            // Handled by the Engine; the original ends the word the same way.
            KeyCode::Space | KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Tab => {
                return KeyResult::commit_and_pass(self.flush());
            }
            _ => {}
        }
        let c = self
            .layout
            .char_for_key(key, self.numpad_bangla)
            .unwrap_or("")
            .to_string();
        self.new_text.clone_from(&self.text);
        let step = if self.options.full_old_style_typing {
            self.old_key(&c)
        } else {
            self.modern_key(&c)
        };
        match step {
            Step::Emit(s) if !s.is_empty() => {
                self.set_last_char(&s);
                self.new_text.push_str(&s);
                self.text.clone_from(&self.new_text);
                KeyResult::consumed()
            }
            Step::Block => {
                self.text.clone_from(&self.new_text);
                KeyResult::consumed()
            }
            Step::Emit(_) | Step::Pass => {
                // `ResetLastChar`: the word stays in the application as typed.
                let word = std::mem::take(&mut self.text);
                self.reset_last_char();
                KeyResult::commit_and_pass((!word.is_empty()).then_some(word))
            }
        }
    }

    /// `VK_BACK` in `MyProcessVKeyDown` / `DoBackspace`.
    fn backspace(&mut self) -> KeyResult {
        // Modern typing first runs its dead key checks; Backspace types no
        // text, so all they do is clear the dead key.
        if !self.options.full_old_style_typing {
            self.dead_key = false;
        }
        let len = self.text.chars().count();
        if len <= 1 {
            // The original lets this Backspace reach the application (which
            // deletes the only character) and forgets the word.
            self.reset();
            return if len == 1 {
                KeyResult::consumed()
            } else {
                KeyResult::pass()
            };
        }
        self.new_text.clone_from(&self.text);
        self.internal_backspace(1);
        self.text.clone_from(&self.new_text);
        KeyResult::consumed()
    }

    /// The word currently being composed (shown as preedit).
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn is_composing(&self) -> bool {
        !self.text.is_empty()
    }

    /// Finish the current word: returns it (if any) and resets the state.
    ///
    /// This is what the original did for Space, Enter and Tab: the next kar
    /// typed starts a new word and therefore forms the full vowel (when
    /// automatic vowel forming is on). A kar waiting for its consonant in
    /// full old style typing is dropped.
    pub fn flush(&mut self) -> Option<String> {
        let t = std::mem::take(&mut self.text);
        self.reset_last_char();
        self.dead_key = true;
        if t.is_empty() { None } else { Some(t) }
    }

    /// Throw away the word and all typing state (`ResetDeadKey`: focus
    /// change, mode switch, layout change).
    pub fn reset(&mut self) {
        self.dead_key = false;
        self.reset_last_char();
    }

    // ---- bookkeeping shared by both typing styles ------------------------

    /// `LastChars[i]` (1-based); a space beyond the tracked characters.
    fn lc(&self, i: usize) -> char {
        if (1..=TRACK_L).contains(&i) {
            self.last_chars[i - 1]
        } else {
            ' '
        }
    }

    /// `LastChar`.
    fn last_char(&self) -> char {
        self.last_chars[0]
    }

    /// `SetLastChar`: remember the characters just typed.
    fn set_last_char(&mut self, s: &str) {
        for c in s.chars() {
            self.last_chars.rotate_right(1);
            self.last_chars[0] = c;
        }
    }

    /// `DeleteLastCharSteps_Ex`: forget the `n` most recent characters.
    fn delete_last_char_steps(&mut self, n: usize) {
        let n = n.min(TRACK_L);
        self.last_chars.rotate_left(n);
        self.last_chars[TRACK_L - n..].fill(' ');
    }

    /// `InternalBackspace`: take back the last `n` characters of the word.
    /// Like the original this always starts from the word as it was before
    /// the current key (`PrevBanglaT`).
    fn internal_backspace(&mut self, n: usize) {
        let n = n.clamp(1, TRACK_L);
        let keep = self.text.chars().count().saturating_sub(n);
        self.new_text = self.text.chars().take(keep).collect();
        self.delete_last_char_steps(n);
    }

    /// `ResetLastChar` (the old style version also forgets pending kars).
    fn reset_last_char(&mut self) {
        self.last_chars = [' '; TRACK_L];
        self.text.clear();
        self.new_text.clear();
        self.reset_all_kars_to_inactive();
    }

    fn reset_all_kars_to_inactive(&mut self) {
        self.e_kar_active = false;
        self.i_kar_active = false;
        self.oi_kar_active = false;
    }

    /// `InsertReph`: put reph in front of the consonant (cluster) just
    /// typed, together with its kar and chandra. `movable` is false when
    /// old style reph is turned off (modern typing only).
    fn insert_reph(&mut self, movable: bool) -> String {
        let lc1 = self.lc(1);
        let movable = movable
            && (chars::is_pure_consonant(lc1)
                || (chars::is_kar(lc1) && chars::is_pure_consonant(self.lc(2)))
                || (lc1 == CHANDRA
                    && (chars::is_pure_consonant(self.lc(2))
                        || (chars::is_kar(self.lc(2)) && chars::is_pure_consonant(self.lc(3))))));
        if !movable {
            return REPH.to_string();
        }
        let mut i = 1;
        if chars::is_kar(lc1) && chars::is_pure_consonant(self.lc(2)) {
            i = 2;
        } else if lc1 == CHANDRA {
            if chars::is_pure_consonant(self.lc(2)) {
                i = 2;
            } else if chars::is_kar(self.lc(2)) && chars::is_pure_consonant(self.lc(3)) {
                i = 3;
            }
        }
        loop {
            if self.lc(i + 1) == HASANTA && chars::is_pure_consonant(self.lc(i + 2)) {
                // Part of a conjunct: move reph further back.
                i += 2;
            } else {
                let moved: String = (1..=i).rev().map(|j| self.lc(j)).collect();
                self.internal_backspace(i);
                return format!("{REPH}{moved}");
            }
            if i >= TRACK_L {
                // The original gives up and types nothing.
                return String::new();
            }
        }
    }
}

/// Full vowel for a kar (`b_AAkar` -> `b_AA`, ...). `length_mark` adds
/// `b_LengthMark` -> `b_OU` (old style only).
fn full_vowel(kar: &str, length_mark: bool) -> Option<&'static str> {
    Some(match kar {
        "\u{9BE}" => "\u{986}",                // া -> আ
        "\u{9BF}" => "\u{987}",                // ি -> ই
        "\u{9C0}" => "\u{988}",                // ী -> ঈ
        "\u{9C1}" => "\u{989}",                // ু -> উ
        "\u{9C2}" => "\u{98A}",                // ূ -> ঊ
        "\u{9C3}" => "\u{98B}",                // ৃ -> ঋ
        "\u{9C7}" => "\u{98F}",                // ে -> এ
        "\u{9C8}" => "\u{990}",                // ৈ -> ঐ
        "\u{9CB}" => "\u{993}",                // ো -> ও
        "\u{9CC}" => "\u{994}",                // ৌ -> ঔ
        "\u{9D7}" if length_mark => "\u{994}", // ৗ -> ঔ
        _ => return None,
    })
}

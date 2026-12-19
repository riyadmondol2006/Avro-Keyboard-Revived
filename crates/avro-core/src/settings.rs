//! Engine-relevant settings. They are plain data so every frontend (and the
//! settings app) can share them through the configuration file.

use serde::{Deserialize, Serialize};

/// Identifier of the built-in Avro Phonetic layout.
pub const PHONETIC_LAYOUT_ID: &str = "avro-phonetic";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EngineSettings {
    /// [`PHONETIC_LAYOUT_ID`] or the id of a fixed layout (see [`crate::fixed`]).
    pub layout: String,
    /// Show dictionary suggestions while typing phonetically.
    pub suggestions: bool,
    /// Apply the autocorrect dictionary (e.g. `amr` -> `amar`).
    pub autocorrect: bool,
    /// Pick the dictionary word (instead of the letter-by-letter conversion)
    /// as the default suggestion. Original Avro: "PhoneticMode = DICT".
    pub prefer_dictionary_word: bool,
    /// Remember which suggestion the user picked for a word.
    pub remember_choices: bool,
    /// Tab moves to the next suggestion while composing.
    pub tab_selects_next: bool,
    /// Shift+`\` (`|`) types a plain full stop `.` instead of `|`.
    pub pipe_types_dot: bool,
    /// Capital `J` types "জ়" (jo with nukta).
    pub jo_nukta: bool,
    /// `:` types ঃ (bisharga). When false `:` types a real colon and
    /// ``:` `` (colon + backtick) types ঃ.
    pub colon_is_bisharga: bool,
    /// Offer the English word you typed as the last suggestion.
    pub offer_english_word: bool,
    /// Type in the old Bijoy (ANSI) encoding for SutonnyMJ-style fonts
    /// instead of Unicode. Only for people who must use those fonts.
    pub output_bijoy: bool,
    /// Digit keys (top row and number pad) type English digits 0-9 instead
    /// of ০-৯, in every layout. For phone numbers, codes and forms that
    /// do not accept Bangla digits. A digit finishes the word being typed.
    pub english_digits: bool,
    /// Options for fixed keyboard layouts.
    pub fixed: FixedOptions,
}

impl Default for EngineSettings {
    fn default() -> Self {
        Self {
            layout: PHONETIC_LAYOUT_ID.to_string(),
            suggestions: true,
            autocorrect: true,
            prefer_dictionary_word: false,
            remember_choices: true,
            tab_selects_next: true,
            pipe_types_dot: true,
            jo_nukta: false,
            colon_is_bisharga: true,
            offer_english_word: true,
            output_bijoy: false,
            english_digits: false,
            fixed: FixedOptions::default(),
        }
    }
}

/// Behaviour switches for fixed keyboard layouts (Probhat, National, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FixedOptions {
    /// Typing a kar at the start of a word forms the full vowel
    /// automatically (a kar typed right after hasanta always forms the
    /// full vowel, as in the original). Original Avro: "VowelFormating".
    pub automatic_vowel_forming: bool,
    /// Typing reph after a consonant moves it in front of the consonant
    /// (old typewriter style). Original Avro: "OldStyleReph".
    pub old_style_reph: bool,
    /// Typing a kar after chandrabindu puts the kar before the chandrabindu.
    pub fix_chandra_position: bool,
    /// Type kars *before* the consonant, like old Bijoy-style typing.
    /// Original Avro: "FullOldStyleTyping".
    pub full_old_style_typing: bool,
    /// Number-pad keys type Bangla digits (০১২…) instead of English digits.
    pub numpad_bangla: bool,
}

impl Default for FixedOptions {
    fn default() -> Self {
        Self {
            automatic_vowel_forming: true,
            old_style_reph: true,
            fix_chandra_position: true,
            full_old_style_typing: false,
            numpad_bangla: true,
        }
    }
}

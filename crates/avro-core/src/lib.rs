//! # avro-core
//!
//! The platform independent heart of **Avro Keyboard Revived**: the Avro
//! Phonetic transliterator, dictionary suggestions, autocorrect, fixed
//! keyboard layouts (Probhat, National, ...) and a small state machine
//! ([`Engine`]) that every operating-system frontend drives.
//!
//! Frontends feed [`KeyInput`]s into [`Engine::process_key`] and then render
//! [`Engine::preedit`] (the word being composed, shown underlined) and
//! [`Engine::candidates`] (the suggestion list). Text returned in
//! [`KeyResult::commit`] must be inserted into the application.

pub mod abbreviation;
pub mod autocorrect;
pub mod bijoy;
pub mod chars;
pub mod date;
pub mod dictionary;
pub mod engine;
pub mod fixed;
pub mod keys;
pub mod levenshtein;
pub mod phonetic;
pub mod regex_builder;
pub mod settings;
pub mod suggest;

pub use engine::{Engine, KeyResult};
pub use keys::{KeyCode, KeyInput, Modifiers};
pub use settings::{EngineSettings, FixedOptions, PHONETIC_LAYOUT_ID};

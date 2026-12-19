//! Fixed keyboard layouts (Probhat, National/Jatiya, Bornona, Munir Optima,
//! Avro Easy) and the typing rules of the original Avro Keyboard
//! (`clsGenericLayoutModern.pas`, `clsGenericLayoutOld.pas`).
//!
//! STUB: being ported. The public API below is the contract used by
//! [`crate::engine::Engine`]; keep the signatures.

use std::sync::Arc;

use crate::engine::KeyResult;
use crate::keys::{KeyCode, KeyInput};
use crate::settings::FixedOptions;

/// A fixed keyboard layout: which Bangla text each key types.
#[derive(Debug, Clone, Default)]
pub struct FixedLayout {
    /// Stable identifier, e.g. `probhat`, `national-jatiya`.
    pub id: String,
    /// Display name, e.g. `Probhat`.
    pub name: String,
    pub developer: String,
    pub comment: String,
}

impl FixedLayout {
    /// Parse an `.avrolayout` XML file (Avro Keyboard 5 format).
    pub fn parse_avrolayout(_id: &str, _xml: &str) -> Result<FixedLayout, String> {
        Err("not implemented yet".into())
    }

    /// Text typed by `code` at the given shift/AltGr level.
    pub fn text_for(&self, _code: KeyCode, _shift: bool, _altgr: bool) -> Option<&str> {
        None
    }
}

/// All layouts shipped with the program.
pub fn builtin_layouts() -> Vec<Arc<FixedLayout>> {
    Vec::new()
}

/// Find a built-in layout by id.
pub fn builtin_layout(id: &str) -> Option<Arc<FixedLayout>> {
    builtin_layouts().into_iter().find(|l| l.id == id)
}

/// Typing state for one fixed layout.
#[derive(Debug)]
pub struct FixedEngine {
    layout: Arc<FixedLayout>,
    options: FixedOptions,
    text: String,
}

impl FixedEngine {
    pub fn new(layout: Arc<FixedLayout>, options: FixedOptions) -> Self {
        Self { layout, options, text: String::new() }
    }

    pub fn layout(&self) -> &Arc<FixedLayout> {
        &self.layout
    }

    pub fn set_options(&mut self, options: FixedOptions) {
        self.options = options;
    }

    /// Process a printable key or Backspace (the [`crate::Engine`] handles
    /// Space, Enter, arrows, shortcuts etc. itself).
    pub fn process_key(&mut self, _key: &KeyInput) -> KeyResult {
        KeyResult::pass()
    }

    /// The word currently being composed (shown as preedit).
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn is_composing(&self) -> bool {
        !self.text.is_empty()
    }

    /// Finish the current word: returns it (if any) and resets the state.
    pub fn flush(&mut self) -> Option<String> {
        let t = std::mem::take(&mut self.text);
        self.reset();
        if t.is_empty() { None } else { Some(t) }
    }

    pub fn reset(&mut self) {
        self.text.clear();
    }
}

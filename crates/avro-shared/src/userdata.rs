//! The user's own autocorrect words and remembered suggestion choices.
//! They live in their own files so upgrades never overwrite them.

use std::fs;
use std::io;
use std::sync::Arc;

use avro_core::autocorrect::{self, AutoCorrect};
use avro_core::suggest::ChoiceMemory;

use crate::config::write_atomic;
use crate::paths;

/// The user's autocorrect entries (`typed replacement` pairs).
pub fn load_user_autocorrect() -> Vec<(String, String)> {
    paths::user_autocorrect_file()
        .and_then(|p| fs::read_to_string(p).ok())
        .map(|t| autocorrect::parse(&t))
        .unwrap_or_default()
}

pub fn save_user_autocorrect(entries: &[(String, String)]) -> io::Result<()> {
    let p = paths::user_autocorrect_file().ok_or_else(|| io::Error::other("no data directory"))?;
    write_atomic(&p, autocorrect::serialize(entries).as_bytes())
}

/// Built-in autocorrect merged with the user's entries.
pub fn autocorrect() -> Arc<AutoCorrect> {
    Arc::new(AutoCorrect::builtin().with_user_entries(&load_user_autocorrect()))
}

pub fn load_choices() -> ChoiceMemory {
    paths::choices_file()
        .and_then(|p| fs::read_to_string(p).ok())
        .map(|t| ChoiceMemory::parse(&t))
        .unwrap_or_default()
}

pub fn save_choices(memory: &mut ChoiceMemory) -> io::Result<()> {
    if !memory.is_dirty() {
        return Ok(());
    }
    let p = paths::choices_file().ok_or_else(|| io::Error::other("no data directory"))?;
    // Merge with what other processes saved meanwhile (several apps may
    // each run their own engine).
    let mut merged = load_choices();
    for (k, v) in memory.dirty_entries() {
        merged.set(k, v);
    }
    write_atomic(&p, merged.serialize().as_bytes())?;
    memory.mark_saved();
    Ok(())
}

/// Forget every remembered choice (the "Forget my choices" button).
pub fn clear_choices() -> io::Result<()> {
    let p = paths::choices_file().ok_or_else(|| io::Error::other("no data directory"))?;
    write_atomic(&p, ChoiceMemory::default().serialize().as_bytes())
}

/// Save this process's new choices, then reload the shared list (picks up
/// choices made in other apps, or a list cleared by the settings app).
pub fn refresh_choices(memory: &mut ChoiceMemory) {
    let _ = save_choices(memory);
    *memory = load_choices();
}

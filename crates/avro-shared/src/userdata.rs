//! The user's own autocorrect words and remembered suggestion choices.
//! They live in their own files so upgrades never overwrite them.
//!
//! Both files are rewritten as a whole when saved, so every save first makes
//! sure the current file was read correctly: a file that exists but cannot
//! be read (locked by a backup program, no permission, disk error) is never
//! replaced, otherwise years of the user's words could be wiped.

use std::fs;
use std::io;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use avro_core::autocorrect::{self, AutoCorrect};
use avro_core::suggest::ChoiceMemory;

use crate::config::write_atomic;
use crate::paths;

/// Decode a text file: UTF-8 (with or without BOM) or UTF-16 with a BOM
/// (Windows Notepad's "Unicode"). Invalid bytes become U+FFFD so one bad
/// line never hides the rest of the file.
pub(crate) fn decode_text(bytes: &[u8]) -> String {
    let utf16 = |be: bool| {
        let units: Vec<u16> = bytes[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&c| {
                if be {
                    u16::from_be_bytes(c)
                } else {
                    u16::from_le_bytes(c)
                }
            })
            .collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        [0xFF, 0xFE, ..] => utf16(false),
        [0xFE, 0xFF, ..] => utf16(true),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// Read a whole text file; a missing file is `Ok(None)`, any other problem
/// an error.
pub(crate) fn read_optional(path: &Path) -> io::Result<Option<String>> {
    match fs::read(path) {
        Ok(b) => Ok(Some(decode_text(&b))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn no_data_dir() -> io::Error {
    io::Error::other("no data directory")
}

// ---- my autocorrect words ------------------------------------------------

/// The last [`load_user_autocorrect`] in this process failed, so the list a
/// caller holds may be empty by mistake: refuse to save it.
static USER_WORDS_UNREADABLE: AtomicBool = AtomicBool::new(false);

pub(crate) fn read_user_autocorrect(p: &Path) -> io::Result<Vec<(String, String)>> {
    Ok(read_optional(p)?
        .map(|t| autocorrect::parse(&t))
        .unwrap_or_default())
}

/// The user's autocorrect entries (`typed replacement` pairs). A missing
/// file is an empty list; an unreadable one is an error.
pub fn try_load_user_autocorrect() -> io::Result<Vec<(String, String)>> {
    let Some(p) = paths::user_autocorrect_file() else {
        return Ok(Vec::new());
    };
    let result = read_user_autocorrect(&p);
    USER_WORDS_UNREADABLE.store(result.is_err(), Ordering::Relaxed);
    result
}

/// The user's autocorrect entries, or none if the file cannot be read.
pub fn load_user_autocorrect() -> Vec<(String, String)> {
    try_load_user_autocorrect().unwrap_or_else(|e| {
        log::warn!("could not read my autocorrect words: {e}");
        Vec::new()
    })
}

/// Replace the user's autocorrect list with `entries`.
///
/// Refused when the current file cannot be read, or when the list this
/// process loaded earlier came from a failed read: `entries` would then be
/// missing words the user has, and saving would delete them.
pub fn save_user_autocorrect(entries: &[(String, String)]) -> io::Result<()> {
    let p = paths::user_autocorrect_file().ok_or_else(no_data_dir)?;
    if USER_WORDS_UNREADABLE.load(Ordering::Relaxed) {
        return Err(io::Error::other(
            "my autocorrect words could not be read earlier; not overwriting them",
        ));
    }
    write_user_autocorrect(&p, entries)
}

pub(crate) fn write_user_autocorrect(p: &Path, entries: &[(String, String)]) -> io::Result<()> {
    read_optional(p)?;
    write_atomic(p, autocorrect::serialize(entries).as_bytes())
}

/// Built-in autocorrect merged with the user's entries.
pub fn autocorrect() -> Arc<AutoCorrect> {
    Arc::new(AutoCorrect::builtin().with_user_entries(&load_user_autocorrect()))
}

// ---- remembered choices --------------------------------------------------

pub(crate) fn read_choices(p: &Path) -> io::Result<ChoiceMemory> {
    Ok(read_optional(p)?
        .map(|t| ChoiceMemory::parse(&t))
        .unwrap_or_default())
}

/// The remembered choices. A missing file is an empty list; an unreadable
/// one is an error.
pub fn try_load_choices() -> io::Result<ChoiceMemory> {
    match paths::choices_file() {
        Some(p) => read_choices(&p),
        None => Ok(ChoiceMemory::default()),
    }
}

/// The remembered choices, or none if the file cannot be read.
pub fn load_choices() -> ChoiceMemory {
    try_load_choices().unwrap_or_else(|e| {
        log::warn!("could not read remembered choices: {e}");
        ChoiceMemory::default()
    })
}

/// Write this process's new choices into the shared file.
pub fn save_choices(memory: &mut ChoiceMemory) -> io::Result<()> {
    if !memory.is_dirty() {
        return Ok(());
    }
    let p = paths::choices_file().ok_or_else(no_data_dir)?;
    save_choices_to(&p, memory)
}

pub(crate) fn save_choices_to(p: &Path, memory: &mut ChoiceMemory) -> io::Result<()> {
    if !memory.is_dirty() {
        return Ok(());
    }
    // Merge with what other processes saved meanwhile (several apps may
    // each run their own engine). If the file cannot be read, keep the new
    // choices in memory and try again later rather than replacing the file
    // with only them.
    let mut merged = read_choices(p)?;
    for (k, v) in memory.dirty_entries() {
        merged.set(k, v);
    }
    write_atomic(p, merged.serialize().as_bytes())?;
    memory.mark_saved();
    Ok(())
}

/// Forget every remembered choice (the "Forget my choices" button).
pub fn clear_choices() -> io::Result<()> {
    let p = paths::choices_file().ok_or_else(no_data_dir)?;
    write_atomic(&p, ChoiceMemory::default().serialize().as_bytes())
}

/// Save this process's new choices, then reload the shared list (picks up
/// choices made in other apps, or a list cleared by the settings app).
/// If either step fails the choices in memory are kept as they are.
pub fn refresh_choices(memory: &mut ChoiceMemory) {
    if let Err(e) = save_choices(memory) {
        log::warn!("could not save remembered choices: {e}");
        return;
    }
    match try_load_choices() {
        Ok(m) => *memory = m,
        Err(e) => log::warn!("could not read remembered choices: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::tests::temp_dir;

    #[test]
    fn unreadable_choices_file_is_not_replaced() {
        let dir = temp_dir("choices");
        let p = dir.join("remembered-choices.txt");
        let mut old = ChoiceMemory::default();
        old.set("kemon", "কেমন");
        old.set("ami", "আমি");
        fs::write(&p, old.serialize()).unwrap();

        let mut mine = ChoiceMemory::default();
        mine.set("tumi", "তুমি");
        save_choices_to(&p, &mut mine).unwrap();
        let disk = read_choices(&p).unwrap();
        assert_eq!(disk.len(), 3, "merged with the file");
        assert!(!mine.is_dirty());

        // A read error (here: a directory in the way) must not lead to a
        // file holding only the new choice.
        let q = dir.join("blocked");
        fs::create_dir(&q).unwrap();
        mine.set("se", "সে");
        assert!(save_choices_to(&q, &mut mine).is_err());
        assert!(mine.is_dirty(), "kept for the next try");
        assert!(q.is_dir());
        assert!(write_user_autocorrect(&q, &[]).is_err());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn decodes_bom_and_utf16() {
        assert_eq!(decode_text(b"\xEF\xBB\xBFami"), "ami");
        let le: Vec<u8> = [0xFF, 0xFE]
            .into_iter()
            .chain("আমি x".encode_utf16().flat_map(u16::to_le_bytes))
            .collect();
        assert_eq!(decode_text(&le), "আমি x");
        let be: Vec<u8> = [0xFE, 0xFF]
            .into_iter()
            .chain("ab".encode_utf16().flat_map(u16::to_be_bytes))
            .collect();
        assert_eq!(decode_text(&be), "ab");
        assert_eq!(decode_text(b"a\xFFb"), "a\u{FFFD}b");
    }
}

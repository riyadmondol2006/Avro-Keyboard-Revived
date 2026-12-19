//! The user's own autocorrect words and remembered suggestion choices.
//! They live in their own files so upgrades never overwrite them.
//!
//! Both files are rewritten as a whole when saved, so every save first makes
//! sure the current file was read correctly: a file that exists but cannot
//! be read (locked by a backup program, no permission, disk error) is never
//! replaced, otherwise years of the user's words could be wiped.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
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

// ---- import from the original Avro Keyboard ------------------------------

/// The original's auto-correct list (built-in entries plus the user's).
const ORIGINAL_WORDS: &str = "autodict.dct";
/// The original's remembered suggestion choices.
const ORIGINAL_CHOICES: &str = "CandidateOptions.dat";

/// What [`import_original_avro`] added.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ImportReport {
    /// Autocorrect words added to "my words".
    pub words_added: usize,
    /// Remembered suggestion choices added.
    pub choices_added: usize,
}

/// Find the folder with the original Avro Keyboard's user files
/// (`autodict.dct`, `CandidateOptions.dat`), so they can be imported.
///
/// The installed Avro Keyboard 5 keeps them in `%ProgramData%\Avro
/// Keyboard\`; older versions and the portable edition kept them next to
/// the program (with Windows redirecting writes to
/// `%LOCALAPPDATA%\VirtualStore\...`). When several folders exist, the one
/// changed most recently wins. Always `None` on other systems.
pub fn find_original_avro() -> Option<PathBuf> {
    newest_avro_dir(original_avro_candidates())
}

#[cfg(windows)]
fn original_avro_candidates() -> Vec<PathBuf> {
    use std::env::var_os;
    const DIR: &str = "Avro Keyboard";
    let var = |name: &str| var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let mut out = Vec::new();
    if let Some(p) = var("ProgramData") {
        out.push(p.join(DIR));
    }
    if let Some(p) = var("APPDATA") {
        out.push(p.join(DIR));
    }
    let program_files: Vec<PathBuf> = ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"]
        .into_iter()
        .filter_map(var)
        .collect();
    if let Some(local) = var("LOCALAPPDATA") {
        let store = local.join("VirtualStore");
        for name in ["Program Files", "Program Files (x86)"] {
            out.push(store.join(name).join(DIR));
        }
        for pf in &program_files {
            if let Some(name) = pf.file_name() {
                out.push(store.join(name).join(DIR));
            }
        }
    }
    // Install folders (portable edition, Avro Keyboard 4).
    for pf in &program_files {
        out.push(pf.join(DIR));
    }
    out.dedup();
    out
}

#[cfg(not(windows))]
fn original_avro_candidates() -> Vec<PathBuf> {
    Vec::new()
}

/// The candidate whose Avro files were changed last.
fn newest_avro_dir(candidates: Vec<PathBuf>) -> Option<PathBuf> {
    candidates
        .into_iter()
        .filter_map(|dir| {
            let newest = [ORIGINAL_WORDS, ORIGINAL_CHOICES]
                .iter()
                .filter_map(|f| fs::metadata(dir.join(f)).ok())
                .filter(|m| m.is_file())
                .map(|m| m.modified().unwrap_or(std::time::UNIX_EPOCH))
                .max()?;
            Some((newest, dir))
        })
        // On a tie the earlier (more likely) candidate wins.
        .reduce(|best, x| if x.0 > best.0 { x } else { best })
        .map(|(_, dir)| dir)
}

/// Import the user's own autocorrect words and remembered choices from the
/// original Avro Keyboard folder `dir` (see [`find_original_avro`]).
///
/// Only autocorrect entries that differ from the built-in list are added
/// to "my words", and the user's existing words and choices always win, so
/// running it twice adds nothing the second time. Nothing is written if a
/// file cannot be read. Running input methods pick the changes up
/// themselves; a settings window must reload its lists afterwards
/// ([`try_load_user_autocorrect`], [`try_load_choices`]).
pub fn import_original_avro(dir: &Path) -> Result<ImportReport, String> {
    let words = paths::user_autocorrect_file().ok_or("no data directory")?;
    let choices = paths::choices_file().ok_or("no data directory")?;
    let report = import_into(dir, &words, &choices)?;
    if report.words_added > 0 {
        // The words file now holds what was read just now.
        USER_WORDS_UNREADABLE.store(false, Ordering::Relaxed);
    }
    Ok(report)
}

fn import_into(dir: &Path, words_path: &Path, choices_path: &Path) -> Result<ImportReport, String> {
    let read = |name: &str| {
        let p = dir.join(name);
        read_optional(&p).map_err(|e| format!("{}: {e}", p.display()))
    };
    let old_words = read(ORIGINAL_WORDS)?;
    let old_choices = read(ORIGINAL_CHOICES)?;
    if old_words.is_none() && old_choices.is_none() {
        return Err(format!("no Avro Keyboard files in {}", dir.display()));
    }
    // Read everything first: an unreadable file stops the import before
    // anything is written.
    let mut words =
        read_user_autocorrect(words_path).map_err(|e| format!("{}: {e}", words_path.display()))?;
    let mut choices =
        read_choices(choices_path).map_err(|e| format!("{}: {e}", choices_path.display()))?;

    let mut report = ImportReport::default();
    if let Some(text) = old_words {
        let builtin = AutoCorrect::builtin();
        let mut known: std::collections::HashSet<String> =
            words.iter().map(|(k, _)| k.clone()).collect();
        for (from, to) in autocorrect::parse(&text) {
            if builtin.get(&from) == Some(to.as_str()) || !known.insert(from.clone()) {
                continue;
            }
            words.push((from, to));
            report.words_added += 1;
        }
    }
    if let Some(text) = old_choices {
        let old = ChoiceMemory::parse(&text);
        let mut new: Vec<(&str, &str)> = old
            .entries()
            .filter(|(k, _)| choices.get(k).is_none())
            .collect();
        new.sort();
        for (k, v) in new {
            choices.set(k, v);
            report.choices_added += 1;
        }
    }
    if report.words_added > 0 {
        write_atomic(words_path, autocorrect::serialize(&words).as_bytes())
            .map_err(|e| format!("{}: {e}", words_path.display()))?;
    }
    if report.choices_added > 0 {
        write_atomic(choices_path, choices.serialize().as_bytes())
            .map_err(|e| format!("{}: {e}", choices_path.display()))?;
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::tests::temp_dir;

    #[test]
    fn imports_original_avro_files() {
        let dir = temp_dir("import");
        let old = dir.join("Avro Keyboard");
        fs::create_dir(&old).unwrap();
        // The original's list: built-in entries plus the user's own (one of
        // them changes a built-in entry, one clashes with "my words").
        let mut dct = String::from("/ Avro Phonetic Autocorrect dictionary\r\n");
        dct.push_str("abhishek obhiShek\r\nabong ebong\r\n");
        dct.push_str("riyad riyaD\r\nkothay kothay\r\nmine mIne\r\n");
        fs::write(old.join(ORIGINAL_WORDS), dct).unwrap();
        // UTF-8 with BOM, like the original wrote it.
        let dat = "\u{FEFF}// Avro Phonetic Candidate Selection Options (Do not remove this line)\r\n\
                   kemon কেমোন\r\nami আমি\r\n";
        fs::write(old.join(ORIGINAL_CHOICES), dat).unwrap();

        let words = dir.join("my-autocorrect.txt");
        let choices = dir.join("remembered-choices.txt");
        write_user_autocorrect(&words, &[("mine".into(), "mAin".into())]).unwrap();
        let mut mem = ChoiceMemory::default();
        mem.set("ami", "আমী");
        save_choices_to(&choices, &mut mem).unwrap();

        let r = import_into(&old, &words, &choices).unwrap();
        assert_eq!(
            r,
            ImportReport {
                // riyad and kothay; not abhishek or abong (same as the
                // built-in list), not mine (already one of my words).
                words_added: 2,
                choices_added: 1,
            }
        );
        let mine = read_user_autocorrect(&words).unwrap();
        assert!(mine.contains(&("riyad".into(), "riyaD".into())));
        assert!(mine.contains(&("mine".into(), "mAin".into())));
        assert_eq!(mine.len(), 3);
        let remembered = read_choices(&choices).unwrap();
        assert_eq!(remembered.get("kemon"), Some("কেমোন"));
        assert_eq!(remembered.get("ami"), Some("আমী"), "my choice wins");

        // Safe to run twice.
        assert_eq!(
            import_into(&old, &words, &choices).unwrap(),
            ImportReport::default()
        );
        assert_eq!(read_user_autocorrect(&words).unwrap().len(), 3);

        // Finding the folder: the most recently changed one wins.
        let other = dir.join("VirtualStore");
        fs::create_dir(&other).unwrap();
        fs::write(other.join(ORIGINAL_WORDS), "abong ebong\n").unwrap();
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(60);
        fs::File::options()
            .write(true)
            .open(other.join(ORIGINAL_WORDS))
            .unwrap()
            .set_modified(later)
            .unwrap();
        let empty = dir.join("nothing");
        let found = newest_avro_dir(vec![empty.clone(), old.clone(), other.clone()]);
        assert_eq!(found, Some(other));
        assert_eq!(newest_avro_dir(vec![empty.clone()]), None);
        assert!(import_into(&empty, &words, &choices).is_err());
        #[cfg(not(windows))]
        assert_eq!(find_original_avro(), None);

        // A "my words" file that cannot be read stops the import.
        let blocked = dir.join("blocked");
        fs::create_dir(&blocked).unwrap();
        assert!(import_into(&old, &blocked, &choices).is_err());
        let _ = fs::remove_dir_all(dir);
    }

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

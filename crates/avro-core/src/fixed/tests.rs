//! Typing tests. Expected strings were worked out by stepping through
//! `clsGenericLayoutModern.pas` / `clsGenericLayoutOld.pas` with the key
//! data of the shipped layout files.
//!
//! Probhat: K=ক A=া I=ি [=ে Shift+[=ৈ ]=ো AltGr+]=ৗ /=্ Shift+.=ঁ Shift+S=ষ
//! Shift+A=অ 1=১. Avro Easy: K=ক G=া S=ে H=্ R=র Shift+2=ঁ Shift+V=ষ
//! Shift+G=অ Shift+Z=র্ (reph) X=্র Shift+X=্য.

use super::*;
use crate::engine::Engine;
use crate::keys::KeyCode::*;
use crate::keys::Modifiers;
use crate::settings::EngineSettings;

const ZWJ: &str = "\u{200D}";
const ZWNJ: &str = "\u{200C}";

fn k(code: KeyCode) -> KeyInput {
    KeyInput::plain(code)
}

fn s(code: KeyCode) -> KeyInput {
    KeyInput::shifted(code)
}

fn ag(code: KeyCode) -> KeyInput {
    KeyInput::new(
        code,
        Modifiers {
            altgr: true,
            ..Default::default()
        },
    )
}

fn caps(code: KeyCode) -> KeyInput {
    KeyInput::new(
        code,
        Modifiers {
            caps_lock: true,
            ..Default::default()
        },
    )
}

fn engine(id: &str, f: impl FnOnce(&mut FixedOptions)) -> FixedEngine {
    let mut opts = FixedOptions::default();
    f(&mut opts);
    FixedEngine::new(builtin_layout(id).unwrap(), opts)
}

fn modern(id: &str) -> FixedEngine {
    engine(id, |_| {})
}

fn old(id: &str) -> FixedEngine {
    engine(id, |o| o.full_old_style_typing = true)
}

/// Press `keys` (all must be consumed) and return the word.
fn typed(e: &mut FixedEngine, keys: &[KeyInput]) -> String {
    for key in keys {
        let r = e.process_key(key);
        assert_eq!(r, KeyResult::consumed(), "key {key:?} after {:?}", e.text());
    }
    e.text().to_string()
}

// ---- modern typing -----------------------------------------------------------

#[test]
fn consonant_plus_kar() {
    let mut e = modern("probhat");
    assert_eq!(typed(&mut e, &[k(K), k(A)]), "কা");
    assert!(e.is_composing());
    assert_eq!(e.flush().as_deref(), Some("কা"));
    assert!(!e.is_composing());
    assert_eq!(e.flush(), None);
}

#[test]
fn kar_after_kar_forms_full_vowel() {
    // The first kar sets the dead key, the second one is the full vowel.
    let mut e = modern("probhat");
    assert_eq!(typed(&mut e, &[k(K), k(A), k(I)]), "কাই");
    // Digits are dead key characters too.
    let mut e = modern("probhat");
    assert_eq!(typed(&mut e, &[k(Digit1), k(I)]), "১ই");
}

#[test]
fn kar_after_hasanta_forms_full_vowel() {
    let mut e = modern("probhat");
    assert_eq!(typed(&mut e, &[k(K), k(Slash), k(I)]), "কই");
    let mut e = modern("probhat");
    assert_eq!(typed(&mut e, &[k(K), k(Slash), k(BracketLeft)]), "কএ");
    // Hasanta twice: explicit hasanta (ZWNJ).
    let mut e = modern("probhat");
    assert_eq!(
        typed(&mut e, &[k(K), k(Slash), k(Slash)]),
        format!("ক্{ZWNJ}")
    );
    // The hasanta rule is not switched off with automatic vowel forming.
    let mut e = engine("probhat", |o| o.automatic_vowel_forming = false);
    assert_eq!(typed(&mut e, &[k(K), k(Slash), k(I)]), "কই");
}

#[test]
fn vowel_forming_at_word_start() {
    let mut e = modern("probhat");
    // Freshly started (or reset) there is no dead key yet.
    assert_eq!(typed(&mut e, &[k(I)]), "ি");
    // A word ended by Space/Enter/Tab (flush): the next kar is the vowel.
    e.flush();
    assert_eq!(typed(&mut e, &[k(I)]), "ই");
    e.flush();
    assert_eq!(typed(&mut e, &[k(K), k(I)]), "কি");
    e.reset();
    assert_eq!(typed(&mut e, &[k(I)]), "ি");

    let mut e = engine("probhat", |o| o.automatic_vowel_forming = false);
    e.flush();
    assert_eq!(typed(&mut e, &[k(I)]), "ি");
    assert_eq!(typed(&mut e, &[k(I)]), "িি");
}

#[test]
fn old_style_reph_moves_in_front() {
    let mut e = modern("avro-easy");
    assert_eq!(typed(&mut e, &[k(K), s(Z)]), "র্ক");
    let mut e = modern("avro-easy");
    assert_eq!(typed(&mut e, &[k(K), k(G), s(Z)]), "র্কা");
    // Whole conjunct.
    let mut e = modern("avro-easy");
    assert_eq!(typed(&mut e, &[k(K), k(H), s(V), s(Z)]), "র্ক্ষ");
    // With chandra (and kar + chandra).
    let mut e = modern("avro-easy");
    assert_eq!(typed(&mut e, &[k(K), s(Digit2), s(Z)]), "র্কঁ");
    let mut e = modern("avro-easy");
    assert_eq!(typed(&mut e, &[k(K), k(G), s(Digit2), s(Z)]), "র্কাঁ");
    // Nothing to move after a vowel.
    let mut e = modern("avro-easy");
    assert_eq!(typed(&mut e, &[s(G), s(Z)]), "অর্");
}

#[test]
fn reph_stays_without_old_style_reph() {
    let mut e = engine("avro-easy", |o| o.old_style_reph = false);
    assert_eq!(typed(&mut e, &[k(K), s(Z)]), "কর্");
    assert_eq!(typed(&mut e, &[k(M)]), "কর্ম");
}

#[test]
fn chandra_position_fix() {
    let mut e = modern("avro-easy");
    assert_eq!(typed(&mut e, &[k(K), s(Digit2), k(G)]), "কাঁ");
    let mut e = modern("probhat");
    assert_eq!(typed(&mut e, &[k(K), s(Period), k(I)]), "কিঁ");
    let mut e = engine("avro-easy", |o| o.fix_chandra_position = false);
    assert_eq!(typed(&mut e, &[k(K), s(Digit2), k(G)]), "কঁা");
}

#[test]
fn ra_plus_ya_phala_gets_zwj() {
    let mut e = modern("avro-easy");
    assert_eq!(typed(&mut e, &[k(R), s(X)]), format!("র{ZWJ}্য"));
    let mut e = modern("avro-easy");
    assert_eq!(typed(&mut e, &[k(K), s(X)]), "ক্য");
    // After ra-phala (hasanta before র) no ZWJ.
    let mut e = modern("avro-easy");
    assert_eq!(typed(&mut e, &[k(K), k(X), s(X)]), "ক্র্য");
}

#[test]
fn backspace_edits_the_word() {
    let mut e = modern("probhat");
    typed(&mut e, &[k(K), k(Slash)]);
    assert_eq!(e.process_key(&k(Backspace)), KeyResult::consumed());
    assert_eq!(e.text(), "ক");
    // The hasanta is gone from the tracked characters too: ি stays a kar.
    assert_eq!(typed(&mut e, &[k(I)]), "কি");
    assert_eq!(e.process_key(&k(Backspace)), KeyResult::consumed());
    assert_eq!(e.process_key(&k(Backspace)), KeyResult::consumed());
    assert_eq!(e.text(), "");
    assert!(!e.is_composing());
    // Nothing left: Backspace goes to the application.
    assert_eq!(e.process_key(&k(Backspace)), KeyResult::pass());
}

#[test]
fn backspace_clears_dead_key() {
    let mut e = modern("probhat");
    assert_eq!(typed(&mut e, &[k(K), k(A), k(I)]), "কাই");
    e.process_key(&k(Backspace));
    assert_eq!(e.text(), "কা");
    // Like the original, the kar is not turned into a vowel any more.
    assert_eq!(typed(&mut e, &[k(I)]), "কাি");
}

#[test]
fn reph_internal_backspace_keeps_tracking() {
    // After reph moved, the tracked characters end with the consonant:
    // a following hasanta + kar still forms the vowel.
    let mut e = modern("avro-easy");
    assert_eq!(typed(&mut e, &[k(K), s(Z), k(H), k(S)]), "র্কএ");
}

#[test]
fn unmapped_key_ends_word_and_passes() {
    let mut e = modern("probhat");
    typed(&mut e, &[k(K), k(A)]);
    // Probhat has nothing on AltGr+5.
    let r = e.process_key(&ag(Digit5));
    assert_eq!(r, KeyResult::commit_and_pass(Some("কা".into())));
    assert!(!e.is_composing());
    // Unlike Space, an unmapped key clears the dead key.
    assert_eq!(typed(&mut e, &[k(I)]), "ি");
    // Not composing: nothing to commit.
    e.reset();
    assert_eq!(e.process_key(&ag(Digit5)), KeyResult::pass());
}

#[test]
fn space_flushes() {
    let mut e = modern("probhat");
    typed(&mut e, &[k(K)]);
    assert_eq!(
        e.process_key(&k(Space)),
        KeyResult::commit_and_pass(Some("ক".into()))
    );
}

#[test]
fn shift_caps_lock_and_numpad() {
    let mut e = modern("probhat");
    // Caps Lock acts as Shift on letters, not on OEM keys.
    assert_eq!(typed(&mut e, &[caps(K), caps(Slash)]), "খ্");
    let mut e = modern("probhat");
    assert_eq!(typed(&mut e, &[k(Numpad1), k(Numpad2), ag(Digit1)]), "১২৴");
    // Keypad with Caps Lock has no mapping.
    assert_eq!(
        e.process_key(&caps(Numpad3)),
        KeyResult::commit_and_pass(Some("১২৴".into()))
    );
    let mut e = modern("probhat");
    e.set_numpad_bangla(false);
    assert_eq!(e.process_key(&k(Numpad1)), KeyResult::pass());
}

// ---- full old style typing ---------------------------------------------------

#[test]
fn old_style_kar_before_consonant() {
    let mut e = old("probhat");
    // The e-kar key only arms the kar.
    assert_eq!(e.process_key(&k(BracketLeft)), KeyResult::consumed());
    assert_eq!(e.text(), "");
    assert_eq!(typed(&mut e, &[k(K)]), "কে");

    let mut e = old("probhat");
    assert_eq!(typed(&mut e, &[k(I), k(K)]), "কি");
    let mut e = old("probhat");
    assert_eq!(typed(&mut e, &[s(BracketLeft), k(K)]), "কৈ");
    // Same kar key twice types it right away.
    let mut e = old("probhat");
    assert_eq!(typed(&mut e, &[k(BracketLeft), k(BracketLeft)]), "ে");
}

#[test]
fn old_style_o_and_ou_kar() {
    let mut e = old("probhat");
    assert_eq!(typed(&mut e, &[k(BracketLeft), k(K), k(A)]), "কো");
    let mut e = old("probhat");
    assert_eq!(
        typed(&mut e, &[k(BracketLeft), k(K), ag(BracketRight)]),
        "কৌ"
    );
}

#[test]
fn old_style_conjunct_keeps_kar_waiting() {
    let mut e = old("probhat");
    // ে + ক + ্ + ষ = ক্ষে
    assert_eq!(typed(&mut e, &[k(BracketLeft), k(K)]), "কে");
    assert_eq!(typed(&mut e, &[k(Slash)]), "ক্");
    assert_eq!(typed(&mut e, &[s(S)]), "ক্ষে");
}

#[test]
fn old_style_vowels() {
    // অ + া = আ
    let mut e = old("probhat");
    assert_eq!(typed(&mut e, &[s(A), k(A)]), "আ");
    // Hasanta + kar = full vowel.
    let mut e = old("probhat");
    assert_eq!(typed(&mut e, &[k(K), k(Slash), k(I)]), "কই");
}

#[test]
fn old_style_reph_always_moves() {
    let mut e = engine("avro-easy", |o| {
        o.full_old_style_typing = true;
        o.old_style_reph = false;
    });
    assert_eq!(typed(&mut e, &[k(K), s(Z)]), "র্ক");
    // ক, then the e-kar key, then reph: reph goes in front, e-kar behind.
    let mut e = old("avro-easy");
    assert_eq!(typed(&mut e, &[k(K), k(S), s(Z)]), "র্কে");
}

#[test]
fn old_style_phala_goes_before_kar() {
    let mut e = old("avro-easy");
    assert_eq!(typed(&mut e, &[k(K), k(G), s(X)]), "ক্যা");
    let mut e = old("avro-easy");
    assert_eq!(typed(&mut e, &[k(R), k(G), s(X)]), format!("র{ZWJ}্যা"));
    let mut e = old("avro-easy");
    assert_eq!(typed(&mut e, &[k(K), k(G), k(X)]), "ক্রা");
}

#[test]
fn old_style_pending_kar_is_dropped_at_word_end() {
    let mut e = old("probhat");
    e.process_key(&k(BracketLeft));
    // Unmapped key: nothing to commit, kar forgotten.
    assert_eq!(e.process_key(&ag(Digit5)), KeyResult::pass());
    assert_eq!(typed(&mut e, &[k(K)]), "ক");

    let mut e = old("probhat");
    e.process_key(&k(BracketLeft));
    assert_eq!(e.flush(), None);
    assert_eq!(typed(&mut e, &[k(K)]), "ক");

    // Backspace in an empty word forgets it as well.
    let mut e = old("probhat");
    e.process_key(&k(BracketLeft));
    assert_eq!(e.process_key(&k(Backspace)), KeyResult::pass());
    assert_eq!(typed(&mut e, &[k(K)]), "ক");
}

// ---- through the Engine ------------------------------------------------------

#[test]
fn engine_types_with_fixed_layout() {
    let mut e = Engine::new(EngineSettings {
        layout: "probhat".into(),
        ..Default::default()
    });
    assert!(!e.is_phonetic());
    assert_eq!(e.type_text("ka ki i"), "কা কি ই");
    assert!(e.candidates().is_empty());

    let mut e = Engine::new(EngineSettings {
        layout: "probhat".into(),
        output_bijoy: true,
        ..Default::default()
    });
    // ক া ম ি -> "Kvwg" in Bijoy.
    assert_eq!(e.type_text("kami"), "Kvwg");
}

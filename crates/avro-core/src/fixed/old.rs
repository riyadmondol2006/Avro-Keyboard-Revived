//! Full old style typing: port of `TGenericLayoutOld.MyProcessVKeyDown`
//! (`clsGenericLayoutOld.pas`). E-kar, i-kar and oi-kar are typed *before*
//! the consonant (like on a typewriter or in Bijoy); o-kar is e-kar +
//! consonant + aa-kar, ou-kar is e-kar + consonant + length mark. Reph is
//! always moved in front of the consonant.

use super::{
    B_A, CHANDRA, EKAR, FixedEngine, HASANTA, IKAR, OIKAR, RA, REPH, Step, YA_PHALA, full_vowel,
};
use crate::chars::{
    self, B_AA, B_AAKAR, B_EKAR, B_HASANTA, B_IKAR, B_LENGTH_MARK, B_OIKAR, B_OKAR, B_OUKAR, ZWJ,
    ZWNJ,
};

/// A kar waiting for its consonant.
#[derive(Clone, Copy)]
enum PendingKar {
    E,
    I,
    Oi,
}

impl FixedEngine {
    /// `MyProcessVKeyDown` for a key whose layout text is `c` (empty when the
    /// key has no mapping).
    pub(super) fn old_key(&mut self, c: &str) -> Step {
        if self.last_char() == HASANTA {
            let pending = if self.e_kar_active {
                B_EKAR
            } else if self.i_kar_active {
                B_IKAR
            } else if self.oi_kar_active {
                B_OIKAR
            } else {
                ""
            };
            if let Some(v) = full_vowel(c, true) {
                self.internal_backspace(1);
                let s = format!("{}{v}", self.old_insert_kar(pending));
                self.reset_all_kars_to_inactive();
                return Step::Emit(s);
            }
            if c == B_HASANTA {
                self.reset_all_kars_to_inactive();
                return Step::Emit(ZWNJ.to_string());
            }
        }

        // The kar keys only arm the kar; it is typed after the consonant.
        // Pressing the same kar twice types it where it is.
        if c == B_EKAR {
            return self.toggle_kar(PendingKar::E, B_EKAR);
        }
        if c == B_IKAR {
            return self.toggle_kar(PendingKar::I, B_IKAR);
        }
        if c == B_OIKAR {
            return self.toggle_kar(PendingKar::Oi, B_OIKAR);
        }

        // e-kar + aa-kar = o-kar, e-kar + length mark = ou-kar.
        if (c == B_AAKAR || c == B_LENGTH_MARK) && self.last_char() == EKAR {
            self.reset_all_kars_to_inactive();
            self.internal_backspace(1);
            let kar = if c == B_AAKAR { B_OKAR } else { B_OUKAR };
            return Step::Emit(self.old_insert_kar(kar));
        }

        // Hasanta after a placed kar: take the kar back and keep it waiting
        // for the next consonant of the conjunct.
        if c == B_HASANTA {
            match self.last_char() {
                EKAR => {
                    self.internal_backspace(1);
                    self.e_kar_active = true;
                }
                IKAR => {
                    self.internal_backspace(1);
                    self.i_kar_active = true;
                }
                OIKAR => {
                    self.internal_backspace(1);
                    self.oi_kar_active = true;
                }
                _ => {}
            }
            return Step::Emit(B_HASANTA.to_string());
        }

        let pending = if self.e_kar_active {
            Some((PendingKar::E, B_EKAR))
        } else if self.i_kar_active {
            Some((PendingKar::I, B_IKAR))
        } else if self.oi_kar_active {
            Some((PendingKar::Oi, B_OIKAR))
        } else {
            None
        };
        if let Some((which, kar)) = pending {
            if c == REPH {
                self.set_kar_active(which, false);
                let reph = self.insert_reph(true);
                return Step::Emit(reph + &self.old_insert_kar(kar));
            }
            if matches!(which, PendingKar::E) && (c == B_AAKAR || c == B_LENGTH_MARK) {
                self.e_kar_active = false;
                let kar = if c == B_AAKAR { B_OKAR } else { B_OUKAR };
                return Step::Emit(self.old_insert_kar(kar));
            }
            if c.is_empty() {
                return Step::Pass;
            }
            self.set_kar_active(which, false);
            return Step::Emit(format!("{c}{}", self.old_insert_kar(kar)));
        }

        if c == REPH {
            return Step::Emit(self.insert_reph(true));
        }
        if c == B_AAKAR {
            // অ + া = আ
            if self.last_char() == B_A {
                self.internal_backspace(1);
                return Step::Emit(B_AA.to_string());
            }
            return Step::Emit(B_AAKAR.to_string());
        }
        if c == YA_PHALA {
            let last = self.last_char();
            if last == RA && self.lc(2) != HASANTA {
                return Step::Emit(format!("{ZWJ}{YA_PHALA}"));
            }
            if chars::is_kar(last) {
                // A kar typed before ya-phala moves behind it.
                let ra_before = self.lc(2) == RA && self.lc(3) != HASANTA;
                self.internal_backspace(1);
                let zwj = if ra_before { ZWJ } else { "" };
                return Step::Emit(format!("{zwj}{c}{last}"));
            }
            return Step::Emit(YA_PHALA.to_string());
        }
        if c.is_empty() {
            return Step::Pass;
        }
        // Any other phala (hasanta + consonant) also goes before the kar.
        let last = self.last_char();
        if c.chars().count() > 1 && c.starts_with(HASANTA) && chars::is_kar(last) {
            self.internal_backspace(1);
            return Step::Emit(format!("{c}{last}"));
        }
        if chars::starts_with_kar(c) {
            return Step::Emit(self.old_insert_kar(c));
        }
        Step::Emit(c.to_string())
    }

    fn toggle_kar(&mut self, which: PendingKar, kar: &str) -> Step {
        let active = match which {
            PendingKar::E => self.e_kar_active,
            PendingKar::I => self.i_kar_active,
            PendingKar::Oi => self.oi_kar_active,
        };
        if active {
            self.set_kar_active(which, false);
            Step::Emit(kar.to_string())
        } else {
            self.reset_all_kars_to_inactive();
            self.set_kar_active(which, true);
            Step::Block
        }
    }

    fn set_kar_active(&mut self, which: PendingKar, on: bool) {
        match which {
            PendingKar::E => self.e_kar_active = on,
            PendingKar::I => self.i_kar_active = on,
            PendingKar::Oi => self.oi_kar_active = on,
        }
    }

    /// `InsertKar` of the old style: e-kar + chandra + aa-kar/length mark
    /// becomes o-kar/ou-kar + chandra.
    fn old_insert_kar(&mut self, kar: &str) -> String {
        if self.last_char() == CHANDRA && self.lc(2) == EKAR {
            if kar == B_AAKAR {
                self.internal_backspace(2);
                return format!("{B_OKAR}{CHANDRA}");
            }
            if kar == B_LENGTH_MARK {
                self.internal_backspace(2);
                return format!("{B_OUKAR}{CHANDRA}");
            }
        }
        kar.to_string()
    }
}

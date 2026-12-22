//! Identifiers of the Avro Keyboard Revived text service. Never change
//! these: Windows stores them in the user's input method settings.

use windows_core::GUID;

/// COM class of the text service.
pub const CLSID_TEXT_SERVICE: GUID = GUID::from_u128(0x68624540_4290_49b7_88b0_4053f4276758);
/// Input profile under "Bangla (Bangladesh)".
pub const PROFILE_BN_BD: GUID = GUID::from_u128(0xf39884bc_bb67_4689_b269_e794de2b8973);
/// Input profile under "Bangla (India)".
pub const PROFILE_BN_IN: GUID = GUID::from_u128(0x568af11e_0554_4575_9ee0_3386ff5d7ec3);
/// Language bar / taskbar input-mode button.
pub const LANGBAR_ITEM: GUID = GUID::from_u128(0x24191dc2_5633_467b_8841_6e3d0ff8b077);
/// Global compartment holding the Bangla/English mode, shared by all apps.
pub const COMPARTMENT_MODE: GUID = GUID::from_u128(0xc3aabfc5_c92f_433c_91a5_715b550be928);
/// Global compartment the floating bar bumps after it changed the settings
/// file, so every application applies the change at once.
pub const COMPARTMENT_RELOAD: GUID = GUID::from_u128(0xe82c8d8d_a1af_4070_ba6b_d33403f4babd);
/// Global compartment with the id of the thread that has the keyboard focus
/// and uses the Avro keyboard (0 = none). Windows' own keyboard ids cannot
/// tell: with Avro on they may still name the English keyboard, or name a
/// Bangla one that is not Avro.
pub const COMPARTMENT_ACTIVE: GUID = GUID::from_u128(0x5d1c0f7e_93b4_4f8a_a6c5_1c9f2b7d4e60);
/// Preserved key: the Bangla/English shortcut.
pub const PRESERVED_TOGGLE: GUID = GUID::from_u128(0x65ecbfe7_55cc_4118_bc91_7af08b3dde3d);
/// Preserved key: the Unicode / Bijoy (ANSI) output shortcut.
pub const PRESERVED_OUTPUT: GUID = GUID::from_u128(0x8a0e6a3c_3b52_4c0f_9d5a_f2f0c6a1b7e4);

/// LANGID of Bengali (Bangladesh).
pub const LANGID_BN_BD: u16 = 0x0845;
/// LANGID of Bengali (India).
pub const LANGID_BN_IN: u16 = 0x0445;

/// `"0845:{CLSID}{PROFILE}"` string used by `InstallLayoutOrTip`.
pub fn layout_or_tip_string(langid: u16, profile: &GUID) -> String {
    format!("{langid:04X}:{{{:?}}}{{{:?}}}", CLSID_TEXT_SERVICE, profile)
}

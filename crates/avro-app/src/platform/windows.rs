//! Windows: the input method is the TSF text service (registered by the
//! installer); enabling it adds "Bangla — Avro Keyboard Revived" to the
//! user's language list.

use super::ImStatus;

pub fn input_method_status() -> ImStatus {
    if !avro_tsf::register::is_installed() {
        ImStatus::NotInstalled
    } else if avro_tsf::register::is_enabled_for_current_user() {
        ImStatus::Ready
    } else {
        ImStatus::NeedsEnabling
    }
}

pub fn enable_input_method() -> Result<(String, String), String> {
    if !avro_tsf::register::is_installed() {
        return Err("The Bangla keyboard is not installed. Please run the Avro Keyboard Revived setup again.".into());
    }
    avro_tsf::register::enable_for_current_user()
        .map_err(|e| format!("Windows did not accept the keyboard ({e})"))?;
    if avro_tsf::register::is_windows7_or_older() {
        return Ok((
            "বাংলা কিবোর্ড চালু হয়েছে। বাঁ দিকের Alt + Shift চেপে \"বাংলা\" বেছে নিন।".into(),
            "The Bangla keyboard is on. Press the left Alt + Shift and choose \"Bangla\".".into(),
        ));
    }
    Ok((
        "বাংলা কিবোর্ড চালু হয়েছে। Windows + Space চেপে \"বাংলা\" বেছে নিন।".into(),
        "The Bangla keyboard is on. Press Windows + Space and choose \"Bangla\".".into(),
    ))
}

pub fn open_system_keyboard_settings() -> Result<(), String> {
    let mut cmd = if avro_tsf::register::is_windows7_or_older() {
        // "Text Services and Input Languages" in the Control Panel.
        let mut c = std::process::Command::new("rundll32.exe");
        c.args(["shell32.dll,Control_RunDLL", "input.dll"]);
        c
    } else {
        let mut c = std::process::Command::new("explorer.exe");
        c.arg("ms-settings:regionlanguage");
        c
    };
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

pub fn how_to_switch() -> (&'static str, &'static str) {
    if avro_tsf::register::is_windows7_or_older() {
        return (
            "প্রথমে বাঁ দিকের Alt + Shift একসাথে চেপে (অথবা নিচের ভাষা-বারে ক্লিক করে) \"বাংলা\" বেছে নিন। তারপর বাংলা আর ইংরেজির মধ্যে যেতে F12 চাপুন।",
            "First press the left Alt + Shift together (or click the language bar at the bottom) and choose \"Bangla\". Then press F12 to switch between Bangla and English.",
        );
    }
    (
        "প্রথমে Windows + Space চেপে \"বাংলা\" বেছে নিন। তারপর বাংলা আর ইংরেজির মধ্যে যেতে F12 চাপুন, অথবা টাস্কবারের অ / A বোতামে ক্লিক করুন।",
        "First press Windows + Space and choose \"Bangla\". Then press F12 (or click the অ / A button on the taskbar) to switch between Bangla and English.",
    )
}

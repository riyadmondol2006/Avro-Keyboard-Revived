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
            "পর্দার ওপরের ছোট বারে ক্লিক করুন, অথবা F12 চাপুন। বাঁ দিকের Alt + Shift একসাথে চেপেও \"বাংলা\" কিবোর্ড বেছে নেওয়া যায়।",
            "Click the small bar at the top of the screen, or press F12. The left Alt + Shift together also choose the \"Bangla\" keyboard.",
        );
    }
    (
        "পর্দার ওপরের ছোট বারে ক্লিক করুন, অথবা F12 চাপুন। Windows + Space চেপেও \"বাংলা\" কিবোর্ড বেছে নেওয়া যায়।",
        "Click the small bar at the top of the screen, or press F12. Windows + Space also chooses the \"Bangla\" keyboard.",
    )
}

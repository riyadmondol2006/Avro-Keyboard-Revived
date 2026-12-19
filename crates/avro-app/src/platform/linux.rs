//! Linux: the input method is an IBus engine.
//!
//! * installed  = the IBus component file exists
//! * ready      = the engine is in the user's input sources
//!   (GNOME: `org.gnome.desktop.input-sources sources`,
//!   other desktops: IBus `preload-engines`)
//!
//! Everything that interprets command output lives in small pure functions
//! so it can be unit-tested without touching the real desktop settings.

use std::path::Path;
use std::process::{Command, Stdio};

use super::ImStatus;

/// Name of the IBus engine (see `avro-ibus`).
const ENGINE: &str = "avro-keyboard-revived";

/// Where the IBus component file is installed (packages use the first one).
const COMPONENT_FILES: [&str; 2] = [
    "/usr/share/ibus/component/avro-keyboard-revived.xml",
    "/usr/local/share/ibus/component/avro-keyboard-revived.xml",
];

const GNOME_SCHEMA: &str = "org.gnome.desktop.input-sources";
const IBUS_SCHEMA: &str = "org.freedesktop.ibus.general";

pub fn input_method_status() -> ImStatus {
    if !COMPONENT_FILES.iter().any(|p| Path::new(p).exists()) {
        return ImStatus::NotInstalled;
    }
    match engine_in_input_sources(is_gnome()) {
        Ok(true) => ImStatus::Ready,
        Ok(false) => ImStatus::NeedsEnabling,
        Err(e) => ImStatus::Unknown(e),
    }
}

pub fn enable_input_method() -> Result<(String, String), String> {
    if !COMPONENT_FILES.iter().any(|p| Path::new(p).exists()) {
        return Err(format!(
            "the IBus component file {} is missing",
            COMPONENT_FILES[0]
        ));
    }
    // Make sure IBus itself knows the engine (only needed right after
    // installing; restarting IBus is visible to the user, so skip it when
    // the engine is already listed).
    let listed = run("ibus", &["list-engine"]).map(|out| list_engine_contains(&out, ENGINE));
    if !matches!(listed, Ok(true)) {
        log::info!("engine not in `ibus list-engine` ({listed:?}); refreshing the IBus cache");
        if let Err(e) = run("ibus", &["write-cache"]) {
            log::warn!("ibus write-cache failed: {e}");
        }
        if let Err(e) = run("ibus", &["restart"]) {
            log::warn!("ibus restart failed: {e}");
        }
    }

    let gnome = is_gnome();
    if gnome {
        let current = run("gsettings", &["get", GNOME_SCHEMA, "sources"])?;
        let mut sources = parse_gnome_sources(&current)
            .ok_or_else(|| format!("could not understand the GNOME input sources: {current}"))?;
        if !sources
            .iter()
            .any(|(kind, id)| kind == "ibus" && id == ENGINE)
        {
            sources.push(("ibus".into(), ENGINE.into()));
            run(
                "gsettings",
                &[
                    "set",
                    GNOME_SCHEMA,
                    "sources",
                    &format_gnome_sources(&sources),
                ],
            )?;
        }
    } else {
        let current = run("gsettings", &["get", IBUS_SCHEMA, "preload-engines"])?;
        let mut engines = parse_string_list(&current)
            .ok_or_else(|| format!("could not understand the IBus engine list: {current}"))?;
        if !engines.iter().any(|e| e == ENGINE) {
            engines.push(ENGINE.into());
            run(
                "gsettings",
                &[
                    "set",
                    IBUS_SCHEMA,
                    "preload-engines",
                    &format_string_list(&engines),
                ],
            )?;
        }
    }

    let (bn, en) = how_to_switch_for(gnome);
    Ok((
        format!("বাংলা লেখা চালু হয়েছে। {bn}"),
        format!("Bangla typing is turned on. {en}"),
    ))
}

pub fn open_system_keyboard_settings() -> Result<(), String> {
    let mut candidates: Vec<(&str, Vec<&str>)> = Vec::new();
    if is_gnome() {
        candidates.push(("gnome-control-center", vec!["keyboard"]));
    }
    if is_kde() {
        candidates.push(("systemsettings", vec!["kcm_keyboard"]));
    }
    candidates.push(("ibus-setup", vec![]));
    candidates.push(("gnome-control-center", vec!["keyboard"]));

    let mut last_error = String::from("no keyboard settings program found");
    for (program, args) in candidates {
        match Command::new(program)
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(mut child) => {
                // Reap the child when it exits so it does not linger as a zombie.
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                return Ok(());
            }
            Err(e) => last_error = format!("{program}: {e}"),
        }
    }
    Err(last_error)
}

pub fn how_to_switch() -> (&'static str, &'static str) {
    how_to_switch_for(is_gnome())
}

fn how_to_switch_for(gnome: bool) -> (&'static str, &'static str) {
    if gnome {
        (
            "বাংলা আর ইংরেজির মধ্যে বদলাতে কিবোর্ডের Super চাবি (উইন্ডোজ চিহ্নওয়ালা চাবি) চেপে ধরে Space চাপুন।",
            "To switch between Bangla and English, hold the Super key (the key with the Windows logo) and press Space.",
        )
    } else {
        (
            "বাংলা আর ইংরেজির মধ্যে বদলাতে কিবোর্ডের Ctrl চাবি চেপে ধরে Space চাপুন।",
            "To switch between Bangla and English, hold the Ctrl key and press Space.",
        )
    }
}

fn desktop() -> String {
    std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default()
}

fn is_gnome() -> bool {
    is_gnome_desktop(&desktop())
}

fn is_kde() -> bool {
    desktop().split(':').any(|d| d.eq_ignore_ascii_case("KDE"))
}

/// `XDG_CURRENT_DESKTOP` is a colon separated list, e.g. `ubuntu:GNOME`,
/// `GNOME-Classic:GNOME`, `KDE`, `X-Cinnamon`.
fn is_gnome_desktop(xdg_current_desktop: &str) -> bool {
    xdg_current_desktop
        .split(':')
        .any(|d| d.trim().eq_ignore_ascii_case("GNOME"))
}

/// Is our engine in the user's list of input sources?
fn engine_in_input_sources(gnome: bool) -> Result<bool, String> {
    if gnome {
        let out = run("gsettings", &["get", GNOME_SCHEMA, "sources"])?;
        let sources = parse_gnome_sources(&out)
            .ok_or_else(|| format!("unexpected gsettings output: {out}"))?;
        Ok(sources
            .iter()
            .any(|(kind, id)| kind == "ibus" && id == ENGINE))
    } else {
        let out = run("gsettings", &["get", IBUS_SCHEMA, "preload-engines"])?;
        let engines =
            parse_string_list(&out).ok_or_else(|| format!("unexpected gsettings output: {out}"))?;
        Ok(engines.iter().any(|e| e == ENGINE))
    }
}

/// Run a command and return its standard output.
fn run(program: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("could not run {program}: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(format!(
            "{program} {} failed ({}): {}",
            args.join(" "),
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// Does `ibus list-engine` output list `engine`? Lines look like
/// `  avro-keyboard-revived - Avro Keyboard Revived`.
fn list_engine_contains(output: &str, engine: &str) -> bool {
    output.lines().any(|line| {
        let line = line.trim();
        line == engine
            || line
                .strip_prefix(engine)
                .is_some_and(|rest| rest.starts_with(" - "))
    })
}

/// Parse the GVariant text of an `a(ss)` value, e.g.
/// `[('xkb', 'us'), ('ibus', 'avro-keyboard-revived')]` or `@a(ss) []`.
fn parse_gnome_sources(text: &str) -> Option<Vec<(String, String)>> {
    let strings = parse_gvariant_strings(strip_type_annotation(text.trim(), "@a(ss)")?)?;
    if strings.len() % 2 != 0 {
        return None;
    }
    Some(
        strings
            .chunks(2)
            .map(|p| (p[0].clone(), p[1].clone()))
            .collect(),
    )
}

/// Parse the GVariant text of an `as` value, e.g. `['xkb:us::eng']` or `@as []`.
fn parse_string_list(text: &str) -> Option<Vec<String>> {
    parse_gvariant_strings(strip_type_annotation(text.trim(), "@as")?)
}

fn strip_type_annotation<'a>(text: &'a str, annotation: &str) -> Option<&'a str> {
    let text = text.strip_prefix(annotation).unwrap_or(text).trim();
    (text.starts_with('[') && text.ends_with(']')).then_some(text)
}

/// Collect every quoted string of a GVariant text value in order. Accepts
/// single or double quotes and backslash escapes; everything outside quotes
/// must be structure (`[`, `]`, `(`, `)`, `,`, spaces).
fn parse_gvariant_strings(text: &str) -> Option<Vec<String>> {
    let mut out = Vec::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '\'' | '"' => {
                let quote = c;
                let mut s = String::new();
                loop {
                    match chars.next()? {
                        '\\' => s.push(chars.next()?),
                        ch if ch == quote => break,
                        ch => s.push(ch),
                    }
                }
                out.push(s);
            }
            '[' | ']' | '(' | ')' | ',' | ' ' | '\n' | '\t' => {}
            _ => return None,
        }
    }
    Some(out)
}

fn quote(s: &str) -> String {
    let mut q = String::with_capacity(s.len() + 2);
    q.push('\'');
    for c in s.chars() {
        if c == '\'' || c == '\\' {
            q.push('\\');
        }
        q.push(c);
    }
    q.push('\'');
    q
}

fn format_gnome_sources(sources: &[(String, String)]) -> String {
    let items: Vec<String> = sources
        .iter()
        .map(|(k, v)| format!("({}, {})", quote(k), quote(v)))
        .collect();
    format!("[{}]", items.join(", "))
}

fn format_string_list(items: &[String]) -> String {
    let items: Vec<String> = items.iter().map(|s| quote(s)).collect();
    format!("[{}]", items.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_gnome() {
        assert!(is_gnome_desktop("GNOME"));
        assert!(is_gnome_desktop("ubuntu:GNOME"));
        assert!(is_gnome_desktop("GNOME-Classic:GNOME"));
        assert!(!is_gnome_desktop("KDE"));
        assert!(!is_gnome_desktop("X-Cinnamon"));
        assert!(!is_gnome_desktop(""));
    }

    #[test]
    fn parses_gnome_sources() {
        assert_eq!(parse_gnome_sources("@a(ss) []\n"), Some(vec![]));
        assert_eq!(
            parse_gnome_sources("[('xkb', 'us')]\n"),
            Some(vec![("xkb".into(), "us".into())])
        );
        assert_eq!(
            parse_gnome_sources("[('xkb', 'us'), ('ibus', 'avro-keyboard-revived')]"),
            Some(vec![
                ("xkb".into(), "us".into()),
                ("ibus".into(), "avro-keyboard-revived".into())
            ])
        );
        assert_eq!(
            parse_gnome_sources("[('xkb', 'us+alt-intl')]"),
            Some(vec![("xkb".into(), "us+alt-intl".into())])
        );
        assert_eq!(parse_gnome_sources("No such schema"), None);
        assert_eq!(parse_gnome_sources("[('xkb')]"), None);
    }

    #[test]
    fn parses_string_lists() {
        assert_eq!(parse_string_list("@as []"), Some(vec![]));
        assert_eq!(
            parse_string_list("['xkb:us::eng', 'avro-keyboard-revived']\n"),
            Some(vec!["xkb:us::eng".into(), "avro-keyboard-revived".into()])
        );
        assert_eq!(parse_string_list("['it\\'s']"), Some(vec!["it's".into()]));
        assert_eq!(parse_string_list("garbage"), None);
        assert_eq!(parse_string_list("['unterminated"), None);
    }

    #[test]
    fn formats_round_trip() {
        let sources = vec![
            ("xkb".to_string(), "us".to_string()),
            ("ibus".to_string(), ENGINE.to_string()),
        ];
        let text = format_gnome_sources(&sources);
        assert_eq!(text, "[('xkb', 'us'), ('ibus', 'avro-keyboard-revived')]");
        assert_eq!(parse_gnome_sources(&text), Some(sources));

        let engines = vec!["xkb:us::eng".to_string(), "it's".to_string()];
        let text = format_string_list(&engines);
        assert_eq!(text, "['xkb:us::eng', 'it\\'s']");
        assert_eq!(parse_string_list(&text), Some(engines));
        assert_eq!(format_string_list(&[]), "[]");
    }

    #[test]
    fn finds_engine_in_list_engine_output() {
        let out = "language: Bengali\n  avro-keyboard-revived - Avro Keyboard Revived\n  m17n:bn:inscript - inscript (m17n)\n";
        assert!(list_engine_contains(out, ENGINE));
        let other = "language: Bengali\n  avro-keyboard-revived-old - Something\n  m17n:bn:inscript - inscript (m17n)\n";
        assert!(!list_engine_contains(other, ENGINE));
        assert!(!list_engine_contains("", ENGINE));
    }

    #[test]
    fn switch_hint_depends_on_desktop() {
        assert!(how_to_switch_for(true).1.contains("Super"));
        assert!(how_to_switch_for(false).1.contains("Ctrl"));
        assert!(how_to_switch_for(false).0.contains("Ctrl"));
    }
}

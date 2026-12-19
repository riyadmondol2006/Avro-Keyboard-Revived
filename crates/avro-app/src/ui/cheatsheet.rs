//! The Avro Phonetic cheat sheet: what to type for each Bangla letter.
//! The Bangla side is produced by the real converter, so it can never
//! disagree with what the keyboard actually types.

use avro_core::phonetic::{self, ParserOptions};
use avro_shared::UiLanguage;

use super::strings::{self as s, T};

/// One cheat sheet line: what to type (one or more alternatives) and what
/// it becomes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Alternatives that give the same result, e.g. `["ph", "f"]`.
    pub typed: Vec<&'static str>,
    pub bangla: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub title: T,
    pub note: Option<T>,
    pub entries: Vec<Entry>,
}

const VOWELS: &[&[&str]] = &[
    &["o"],
    &["a"],
    &["i"],
    &["I"],
    &["u"],
    &["U"],
    &["e"],
    &["OI"],
    &["O"],
    &["OU"],
    &["rri"],
];
const KARS: &[&[&str]] = &[
    &["ka"],
    &["ki"],
    &["kI"],
    &["ku"],
    &["kU"],
    &["ke"],
    &["kOI"],
    &["kO"],
    &["kOU"],
    &["krri"],
];
const CONSONANTS: &[&[&str]] = &[
    &["k"],
    &["kh"],
    &["g"],
    &["gh"],
    &["Ng"],
    &["c"],
    &["ch"],
    &["j"],
    &["jh"],
    &["NG"],
    &["T"],
    &["Th"],
    &["D"],
    &["Dh"],
    &["N"],
    &["t"],
    &["th"],
    &["d"],
    &["dh"],
    &["n"],
    &["p"],
    &["ph", "f"],
    &["b"],
    &["bh", "v"],
    &["m"],
    &["z"],
    &["r"],
    &["R"],
    &["Rh"],
    &["l"],
    &["sh", "S"],
    &["Sh"],
    &["s"],
    &["h"],
    &["Y"],
];
const SPECIAL: &[&[&str]] = &[
    &["t``"],
    &["ng"],
    &[":"],
    &["^"],
    &["$"],
    &["."],
    &["0"],
    &["1"],
    &["2"],
    &["3"],
    &["4"],
    &["5"],
    &["6"],
    &["7"],
    &["8"],
    &["9"],
];
const CONJUNCTS: &[&[&str]] = &[
    &["kSh"],
    &["Ngk"],
    &["Ngg"],
    &["jNG"],
    &["kk"],
    &["ndr"],
    &["str"],
    &["ShT"],
    &["kr"],
    &["rrk"],
    &["ky"],
    &["sondhZa"],
];
const BACKTICK: &[&[&str]] = &[&["kSh"], &["k`Sh"], &["kk"], &["k`k"], &["kh"], &["k`h"]];

fn group(title: T, note: Option<T>, items: &[&[&'static str]], opts: ParserOptions) -> Group {
    let entries = items
        .iter()
        .map(|alts| Entry {
            typed: alts.to_vec(),
            bangla: phonetic::convert(alts[0], None, opts),
        })
        .collect();
    Group {
        title,
        note,
        entries,
    }
}

/// The whole cheat sheet for the given typing options.
pub fn groups(opts: ParserOptions) -> Vec<Group> {
    vec![
        group(s::CHEAT_VOWELS, None, VOWELS, opts),
        group(s::CHEAT_KARS, Some(s::CHEAT_KARS_NOTE), KARS, opts),
        group(s::CHEAT_CONSONANTS, None, CONSONANTS, opts),
        group(s::CHEAT_SPECIAL, None, SPECIAL, opts),
        group(
            s::CHEAT_CONJUNCTS,
            Some(s::CHEAT_CONJUNCTS_NOTE),
            CONJUNCTS,
            opts,
        ),
        group(
            s::CHEAT_BACKTICK,
            Some(s::CHEAT_BACKTICK_NOTE),
            BACKTICK,
            opts,
        ),
    ]
}

/// `ph / f`
pub fn typed_label(e: &Entry) -> String {
    e.typed.join("  /  ")
}

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// A printable HTML page of the cheat sheet, plus how to switch languages.
pub fn html(lang: UiLanguage, groups: &[Group], how_to_switch: &str) -> String {
    let tr = |t: T| escape(t.get(lang));
    let mut body = String::new();
    body.push_str(&format!("<h1>{}</h1>\n", tr(s::CHEAT_PRINT_TITLE)));
    if !how_to_switch.is_empty() {
        body.push_str(&format!(
            "<section class=\"switch\"><h2>{}</h2><p>{}</p></section>\n",
            tr(s::HOW_TO_SWITCH),
            escape(how_to_switch)
        ));
    }
    for g in groups {
        body.push_str("<section>\n");
        body.push_str(&format!("<h2>{}</h2>\n", tr(g.title)));
        if let Some(note) = g.note {
            body.push_str(&format!("<p>{}</p>\n", tr(note)));
        }
        body.push_str(&format!(
            "<table><thead><tr><th>{}</th><th>{}</th><th>{}</th><th>{}</th></tr></thead><tbody>\n",
            tr(s::CHEAT_PRINT_YOU_TYPE),
            tr(s::CHEAT_PRINT_YOU_GET),
            tr(s::CHEAT_PRINT_YOU_TYPE),
            tr(s::CHEAT_PRINT_YOU_GET),
        ));
        for pair in g.entries.chunks(2) {
            body.push_str("<tr>");
            for e in pair {
                body.push_str(&format!(
                    "<td class=\"en\">{}</td><td class=\"bn\">{}</td>",
                    escape(&typed_label(e)),
                    escape(&e.bangla)
                ));
            }
            if pair.len() == 1 {
                body.push_str("<td></td><td></td>");
            }
            body.push_str("</tr>\n");
        }
        body.push_str("</tbody></table>\n</section>\n");
    }
    let html_lang = match lang {
        UiLanguage::Bangla => "bn",
        UiLanguage::English => "en",
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="{html_lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<style>
  body {{ font-family: "Noto Sans Bengali", "Noto Sans", "Nirmala UI", "Vrinda", "Kohinoor Bangla", "Bangla Sangam MN", sans-serif;
         font-size: 20px; line-height: 1.5; color: #000; background: #fff; max-width: 900px; margin: 24px auto; padding: 0 16px; }}
  h1 {{ font-size: 32px; margin: 0 0 16px; }}
  h2 {{ font-size: 24px; margin: 24px 0 8px; border-bottom: 3px solid #0B6B4F; padding-bottom: 4px; }}
  p {{ margin: 4px 0 10px; }}
  table {{ border-collapse: collapse; width: 100%; }}
  th, td {{ border: 1px solid #555; padding: 6px 12px; text-align: left; }}
  th {{ background: #E3F1EA; font-size: 18px; }}
  td.en {{ font-family: "Noto Sans Mono", "DejaVu Sans Mono", Consolas, Menlo, monospace; font-size: 22px; font-weight: bold; width: 22%; }}
  td.bn {{ font-size: 30px; width: 28%; }}
  .switch {{ border: 3px solid #000; padding: 4px 16px 8px; border-radius: 8px; }}
  section {{ break-inside: avoid; page-break-inside: avoid; }}
  @media print {{ body {{ margin: 0; }} h2 {{ border-color: #000; }} th {{ background: #eee; }} }}
</style>
</head>
<body>
{body}</body>
</html>
"#,
        title = tr(s::CHEAT_PRINT_TITLE),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bangla_side_comes_from_the_converter() {
        let g = groups(ParserOptions::default());
        let find = |typed: &str| {
            g.iter()
                .flat_map(|g| &g.entries)
                .find(|e| e.typed[0] == typed)
                .map(|e| e.bangla.clone())
                .unwrap()
        };
        assert_eq!(find("a"), "আ");
        assert_eq!(find("ki"), "কি");
        assert_eq!(find("kSh"), "ক্ষ");
        assert_eq!(find("k`Sh"), "কষ");
        assert_eq!(find("Ngk"), "ঙ্ক");
        assert_eq!(find("t``"), "ৎ");
        assert_eq!(find("ng"), "ং");
        assert_eq!(find("^"), "ঁ");
        assert_eq!(find("$"), "৳");
        assert_eq!(find("."), "।");
        assert_eq!(find("7"), "৭");
        assert_eq!(find("ph"), "ফ");
        assert_eq!(find("rri"), "ঋ");
        // Every entry converts to something different from what was typed.
        for e in g.iter().flat_map(|g| &g.entries) {
            assert!(!e.bangla.is_empty() && e.bangla != e.typed[0], "{e:?}");
            // Alternatives really give the same letter.
            for alt in &e.typed {
                assert_eq!(
                    phonetic::convert(alt, None, ParserOptions::default()),
                    e.bangla,
                    "{alt}"
                );
            }
        }
    }

    #[test]
    fn html_is_escaped_and_complete() {
        let g = groups(ParserOptions::default());
        let page = html(UiLanguage::English, &g, "Hold <Ctrl> & press Space");
        assert!(page.starts_with("<!DOCTYPE html>"));
        assert!(page.contains("Hold &lt;Ctrl&gt; &amp; press Space"));
        assert!(page.contains("<td class=\"bn\">ক্ষ</td>"));
        assert!(page.contains("<td class=\"en\">ph  /  f</td>"));
        assert!(page.trim_end().ends_with("</html>"));
        let bn = html(UiLanguage::Bangla, &g, "");
        assert!(bn.contains("lang=\"bn\""));
        assert!(bn.contains(s::CHEAT_PRINT_TITLE.bn));
    }
}

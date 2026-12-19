//! Round-trip every dictionary word through Unicode -> Bijoy -> Unicode and
//! report how many come back unchanged:
//! `cargo run --release -p avro-core --example bijoy_roundtrip [-- -v]`

use avro_core::bijoy::{bijoy_to_unicode, unicode_to_bijoy};

const DICTIONARY: &str = include_str!("../data/dictionary.txt");

/// Canonically equivalent spellings (Unicode NFC for these characters), and
/// র + ZWNJ + ্য, which the engine shows as র + ZWJ + ্য (র‍্য) anyway.
fn canonical(s: &str) -> String {
    s.replace(
        "\u{9B0}\u{200C}\u{9CD}\u{9AF}",
        "\u{9B0}\u{200D}\u{9CD}\u{9AF}",
    )
    .replace("\u{9C7}\u{9BE}", "\u{9CB}")
    .replace("\u{9C7}\u{9D7}", "\u{9CC}")
    .replace("\u{9AF}\u{9BC}", "\u{9DF}")
    .replace("\u{9A1}\u{9BC}", "\u{9DC}")
    .replace("\u{9A2}\u{9BC}", "\u{9DD}")
}

fn main() {
    let verbose = std::env::args().any(|a| a == "-v");
    let words: Vec<&str> = DICTIONARY
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('@') && !l.starts_with('#'))
        .collect();
    let (mut exact, mut equivalent) = (0usize, 0usize);
    let mut failures = Vec::new();
    for w in &words {
        let back = bijoy_to_unicode(&unicode_to_bijoy(w));
        if back == *w {
            exact += 1;
        } else if canonical(&back) == canonical(w) {
            equivalent += 1;
        } else {
            failures.push((*w, unicode_to_bijoy(w), back));
        }
    }
    let n = words.len();
    let pct = |k: usize| k as f64 * 100.0 / n as f64;
    println!("{n} words");
    println!("exact:                 {exact} ({:.2}%)", pct(exact));
    println!(
        "exact or equivalent:   {} ({:.2}%)",
        exact + equivalent,
        pct(exact + equivalent)
    );
    println!(
        "different:             {} ({:.2}%)",
        failures.len(),
        pct(failures.len())
    );
    let shown = if verbose { failures.len() } else { 40 };
    for (w, b, back) in failures.iter().take(shown) {
        println!("  {w}  ->  {b}  ->  {back}");
    }
}

//! Per-keystroke timing of the phonetic engine:
//! `cargo run --release -p avro-core --example bench`

use std::time::Instant;

use avro_core::keys::{KeyInput, Modifiers, key_for_us_char};

fn main() {
    let words = [
        "ami",
        "bangladesh",
        "shikkhaprotishthan",
        "kemon",
        "bhalobasa",
        "porikkha",
        "bishshobidzaloy",
        "songbadpotro",
        "oporajeyo",
        "kortobbo",
        "ngkSh",
        "otzadhunik",
        "protishthanguloke",
    ];
    let mut e = avro_core::Engine::default();
    let t0 = Instant::now();
    e.type_text("a"); // warm up (dictionary + regex tables)
    println!("first keystroke (cold start): {:?}", t0.elapsed());
    let mut worst = (0u128, String::new());
    let mut total = 0u128;
    let mut keys = 0u128;
    for w in words {
        for (i, c) in w.chars().enumerate() {
            let (code, shift) = key_for_us_char(c).unwrap();
            let t = Instant::now();
            e.process_key(&KeyInput::new(
                code,
                Modifiers {
                    shift,
                    ..Default::default()
                },
            ));
            let us = t.elapsed().as_micros();
            total += us;
            keys += 1;
            if us > worst.0 {
                worst = (us, w.chars().take(i + 1).collect());
            }
        }
        // Count before flush(), which ends the word and clears the list.
        let candidates = e.candidates().len();
        e.flush();
        let p = avro_core::regex_builder::build(w).unwrap_or_default();
        println!(
            "{w:>20}: pattern {:>7} bytes, {candidates} candidates",
            p.len()
        );
    }
    println!(
        "average {} us/keystroke, worst {} us at {:?}",
        total / keys,
        worst.0,
        worst.1
    );
}

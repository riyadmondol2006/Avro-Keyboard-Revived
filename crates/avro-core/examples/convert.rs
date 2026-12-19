//! Convert English text to Bangla from the command line:
//! `cargo run -p avro-core --example convert -- "ami bangla"`

fn main() {
    let mut e = avro_core::Engine::default();
    for s in std::env::args().skip(1) {
        println!("{s} -> {}", e.type_text(&s));
    }
}

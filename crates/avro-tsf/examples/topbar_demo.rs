//! Runs the floating bar on its own (for looking at it).
fn main() {
    #[cfg(windows)]
    std::process::exit(avro_tsf::topbar::run(false));
}

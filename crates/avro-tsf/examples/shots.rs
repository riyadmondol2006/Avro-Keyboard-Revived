//! Saves a picture of our small windows (floating bar, suggestion list,
//! signs, first-run hint) in every state, to look at them.
//!
//!   shots.exe <folder> [dpi]
fn main() {
    #[cfg(windows)]
    {
        let mut args = std::env::args().skip(1);
        let dir = args.next().unwrap_or_else(|| ".".into());
        let dpi = args.next().and_then(|d| d.parse().ok()).unwrap_or(96);
        if let Err(e) = avro_tsf::shots::save_all(dir.as_ref(), dpi) {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}

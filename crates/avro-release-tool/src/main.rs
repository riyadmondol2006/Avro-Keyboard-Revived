//! avro-release-tool keygen               print a new key pair (base64)
//! avro-release-tool sign <file>          sign <file> with $UPDATE_SIGNING_KEY,
//!                                        writes <file>.sig (base64 signature)
//! avro-release-tool verify <file> <pub>  verify <file>.sig with a public key

use base64::Engine as _;
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};

fn b64() -> base64::engine::GeneralPurpose {
    base64::engine::general_purpose::STANDARD
}

fn die(msg: &str) -> ! {
    eprintln!("error: {msg}");
    std::process::exit(1)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("keygen") => {
            let mut seed = [0u8; 32];
            getrandom::getrandom(&mut seed).unwrap_or_else(|e| die(&e.to_string()));
            let sk = SigningKey::from_bytes(&seed);
            println!(
                "private (keep secret, GitHub secret UPDATE_SIGNING_KEY): {}",
                b64().encode(seed)
            );
            println!(
                "public (put in crates/avro-app/src/updater.rs): {}",
                b64().encode(sk.verifying_key().to_bytes())
            );
        }
        Some("sign") => {
            let file = args.get(1).unwrap_or_else(|| die("usage: sign <file>"));
            let key = std::env::var("UPDATE_SIGNING_KEY")
                .unwrap_or_else(|_| die("UPDATE_SIGNING_KEY is not set"));
            let seed: [u8; 32] = b64()
                .decode(key.trim())
                .ok()
                .and_then(|v| v.try_into().ok())
                .unwrap_or_else(|| die("UPDATE_SIGNING_KEY is not a base64 32-byte key"));
            let data = std::fs::read(file).unwrap_or_else(|e| die(&e.to_string()));
            let sig = SigningKey::from_bytes(&seed).sign(&data);
            std::fs::write(format!("{file}.sig"), b64().encode(sig.to_bytes()) + "\n")
                .unwrap_or_else(|e| die(&e.to_string()));
            println!("signed {file}");
        }
        Some("verify") => {
            let (Some(file), Some(public)) = (args.get(1), args.get(2)) else {
                die("usage: verify <file> <public-key>")
            };
            let pk: [u8; 32] = b64()
                .decode(public.trim())
                .ok()
                .and_then(|v| v.try_into().ok())
                .unwrap_or_else(|| die("bad public key"));
            let sig_txt = std::fs::read_to_string(format!("{file}.sig"))
                .unwrap_or_else(|e| die(&e.to_string()));
            let sig: [u8; 64] = b64()
                .decode(sig_txt.trim())
                .ok()
                .and_then(|v| v.try_into().ok())
                .unwrap_or_else(|| die("bad signature"));
            let data = std::fs::read(file).unwrap_or_else(|e| die(&e.to_string()));
            let key = VerifyingKey::from_bytes(&pk).unwrap_or_else(|_| die("bad public key"));
            key.verify_strict(&data, &Signature::from_bytes(&sig))
                .unwrap_or_else(|_| die("signature does NOT verify"));
            println!("signature OK");
        }
        _ => die("commands: keygen | sign <file> | verify <file> <public-key>"),
    }
}

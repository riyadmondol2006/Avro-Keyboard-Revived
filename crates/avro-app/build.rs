//! Windows: embed the icon, version information and the application
//! manifest (Windows 7-11 compatibility, sharp text on high-DPI screens).

fn main() {
    println!("cargo:rerun-if-changed=resources/app.rc");
    println!("cargo:rerun-if-changed=resources/app.manifest");
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_os != "windows" || target_env != "msvc" {
        return;
    }
    let version = std::env::var("CARGO_PKG_VERSION").unwrap();
    let mut parts = version
        .split(['.', '-'])
        .map(|p| p.parse::<u32>().unwrap_or(0));
    let (v1, v2, v3) = (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    );
    let dir =
        std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("resources");
    let rc = std::fs::read_to_string(dir.join("app.rc"))
        .unwrap()
        .replace("@V1@", &v1.to_string())
        .replace("@V2@", &v2.to_string())
        .replace("@V3@", &v3.to_string())
        .replace("@VERSION@", &version);
    let generated = dir.join("app.generated.rc");
    std::fs::write(&generated, rc).unwrap();
    embed_resource::compile(&generated, embed_resource::NONE)
        .manifest_optional()
        .unwrap();
}

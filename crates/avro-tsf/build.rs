//! Embed icons and version information into the DLL (MSVC builds only;
//! cross-checking from other systems skips resources).

fn main() {
    println!("cargo:rerun-if-changed=resources/avro_tsf.rc");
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
    let manifest_dir = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let rc = std::fs::read_to_string(manifest_dir.join("resources/avro_tsf.rc"))
        .unwrap()
        .replace("@V1@", &v1.to_string())
        .replace("@V2@", &v2.to_string())
        .replace("@V3@", &v3.to_string())
        .replace("@VERSION@", &version);
    // Write next to the original so relative icon paths still resolve.
    let generated = manifest_dir.join("resources/avro_tsf.generated.rc");
    std::fs::write(&generated, rc).unwrap();
    // Only into the DLL: the settings app links this crate too and has its
    // own icon and version resources.
    embed_resource::compile_for_cdylib(&generated, embed_resource::NONE)
        .manifest_optional()
        .unwrap();
}

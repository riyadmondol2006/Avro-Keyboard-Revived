//! `ibus-engine-avro-revived` — the Linux input method of Avro Keyboard Revived.
//!
//! Started by `ibus-daemon` (with `--ibus`) using the component file
//! installed in `/usr/share/ibus/component/avro-keyboard-revived.xml`.
//! Run it with `--register` to try it without installing the component
//! file, or `--xml` to print the component description.

#[cfg(target_os = "linux")]
mod engine;
#[cfg(target_os = "linux")]
mod ibus;

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("The IBus engine only runs on Linux.");
}

#[cfg(target_os = "linux")]
fn main() {
    linux::main();
}

#[cfg(target_os = "linux")]
mod linux {
    use std::path::PathBuf;
    use std::process::Command;

    use avro_shared::{APP_NAME, HOMEPAGE, VERSION};
    use zbus::blocking::MessageIterator;
    use zbus::blocking::connection::Builder;
    use zbus::zvariant::Value;

    use crate::engine::{Factory, Shared};

    pub const COMPONENT_NAME: &str = "org.freedesktop.IBus.AvroKeyboardRevived";
    pub const ENGINE_NAME: &str = "avro-keyboard-revived";

    fn exec_path() -> String {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.to_str().map(str::to_string))
            .unwrap_or_else(|| "/usr/libexec/ibus-engine-avro-revived".into())
    }

    /// The IBus component description (installed as an XML file).
    pub fn component_xml(exec: &str, icon: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<!-- Avro Keyboard Revived: IBus component -->
<component>
  <name>{COMPONENT_NAME}</name>
  <description>{APP_NAME}</description>
  <exec>{exec} --ibus</exec>
  <version>{VERSION}</version>
  <author>Avro Keyboard Revived contributors</author>
  <license>MPL-2.0</license>
  <homepage>{HOMEPAGE}</homepage>
  <textdomain>avro-keyboard-revived</textdomain>
  <engines>
    <engine>
      <name>{ENGINE_NAME}</name>
      <language>bn</language>
      <license>MPL-2.0</license>
      <author>Avro Keyboard Revived contributors</author>
      <icon>{icon}</icon>
      <layout>us</layout>
      <longname>Bangla (Avro Keyboard Revived)</longname>
      <description>Type Bangla with Avro Phonetic or a fixed keyboard layout</description>
      <rank>99</rank>
      <symbol>অ</symbol>
      <setup>/usr/bin/avro-keyboard-revived</setup>
      <textdomain>avro-keyboard-revived</textdomain>
    </engine>
  </engines>
</component>
"#
        )
    }

    /// Find the address of the running ibus-daemon.
    fn ibus_address() -> Option<String> {
        if let Some(a) = std::env::var_os("IBUS_ADDRESS").and_then(|a| a.into_string().ok())
            && !a.is_empty()
        {
            return Some(a);
        }
        if let Ok(out) = Command::new("ibus").arg("address").output() {
            let a = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if out.status.success() && a.starts_with("unix:") {
                return Some(a);
            }
        }
        // Fall back to the newest address file.
        let dir = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?
            .join("ibus/bus");
        let mut files: Vec<_> = std::fs::read_dir(dir).ok()?.flatten().collect();
        files.sort_by_key(|f| f.metadata().and_then(|m| m.modified()).ok());
        let text = std::fs::read_to_string(files.last()?.path()).ok()?;
        text.lines()
            .find_map(|l| l.strip_prefix("IBUS_ADDRESS="))
            .map(str::to_string)
    }

    pub fn main() {
        let args: Vec<String> = std::env::args().skip(1).collect();
        if args.iter().any(|a| a == "--version" || a == "-V") {
            println!("{APP_NAME} IBus engine {VERSION}");
            return;
        }
        if args.iter().any(|a| a == "--xml") {
            let exec = args
                .iter()
                .position(|a| a == "--exec")
                .and_then(|i| args.get(i + 1).cloned())
                .unwrap_or_else(exec_path);
            print!(
                "{}",
                component_xml(
                    &exec,
                    "/usr/share/icons/hicolor/scalable/apps/avro-keyboard-revived.svg"
                )
            );
            return;
        }
        avro_shared::logging::init("ibus-engine");
        let launched_by_ibus = args.iter().any(|a| a == "--ibus" || a == "-i");
        log::info!(
            "starting {APP_NAME} IBus engine {VERSION} (launched by ibus: {launched_by_ibus})"
        );
        std::panic::set_hook(Box::new(|info| {
            log::error!("panic: {info}");
            eprintln!("panic: {info}");
            // A hung engine is worse than a restarted one: exit so IBus
            // starts a fresh process on the next key press.
            std::process::exit(101);
        }));

        let Some(address) = ibus_address() else {
            log::error!("cannot find the IBus daemon address (is ibus-daemon running?)");
            eprintln!("Cannot find the IBus daemon. Is IBus running?");
            std::process::exit(1);
        };
        log::info!("connecting to {address}");

        let shared = Shared::new();
        let factory = Factory { shared, next_id: 0 };
        let conn = Builder::address(address.as_str())
            .and_then(|b| b.name(COMPONENT_NAME))
            .and_then(|b| b.serve_at("/org/freedesktop/IBus/Factory", factory))
            .and_then(|b| b.build());
        let conn = match conn {
            Ok(c) => c,
            Err(e) => {
                log::error!("cannot connect to IBus: {e}");
                eprintln!("Cannot connect to IBus: {e}");
                std::process::exit(1);
            }
        };

        if !launched_by_ibus {
            // Development mode: register the component ourselves.
            let xml = component_xml(&exec_path(), "");
            if let Err(e) = register_component(&conn, &xml) {
                log::error!("RegisterComponent failed: {e}");
                eprintln!("RegisterComponent failed: {e}");
            } else {
                eprintln!(
                    "Registered '{ENGINE_NAME}' with IBus. Select it with: ibus engine {ENGINE_NAME}"
                );
            }
        }

        // Run until the IBus daemon goes away.
        for msg in MessageIterator::from(&conn) {
            if msg.is_err() {
                break;
            }
        }
        log::info!("IBus connection closed, exiting");
    }

    /// Register via `org.freedesktop.IBus.RegisterComponent` (needs an
    /// IBusComponent serialised object).
    fn register_component(conn: &zbus::blocking::Connection, _xml: &str) -> zbus::Result<()> {
        use std::collections::HashMap;
        use zbus::zvariant::OwnedValue;
        let dict = || HashMap::<String, OwnedValue>::new();
        let observed: Vec<Value> = Vec::new();
        // IBusEngineDesc: (sa{sv}ssssssssusssssss)  — name, longname,
        // description, language, license, author, icon, layout, rank,
        // hotkeys, symbol, setup, layout_variant, layout_option, version,
        // textdomain, icon_prop_key
        let mut b = zbus::zvariant::StructureBuilder::new()
            .add_field("IBusEngineDesc")
            .add_field(dict());
        for f in [
            ENGINE_NAME,
            "Bangla (Avro Keyboard Revived)",
            "Type Bangla with Avro Phonetic or a fixed keyboard layout",
            "bn",
            "MPL-2.0",
            "Avro Keyboard Revived contributors",
            "",
            "us",
        ] {
            b = b.add_field(f);
        }
        b = b.add_field(99u32);
        for f in ["", "অ", "", "", "", VERSION, "avro-keyboard-revived", ""] {
            b = b.add_field(f);
        }
        let engine = Value::from(b.build()?);
        let engines: Vec<Value> = vec![engine];
        // IBusComponent: (sa{sv}ssssssssavav) — name, description, version,
        // license, author, homepage, exec, textdomain, observed paths, engines
        let component = Value::from((
            "IBusComponent",
            dict(),
            COMPONENT_NAME,
            APP_NAME,
            VERSION,
            "MPL-2.0",
            "Avro Keyboard Revived contributors",
            HOMEPAGE,
            exec_path(),
            "avro-keyboard-revived",
            observed,
            engines,
        ));
        conn.call_method(
            Some("org.freedesktop.IBus"),
            "/org/freedesktop/IBus",
            Some("org.freedesktop.IBus"),
            "RegisterComponent",
            &(component,),
        )?;
        Ok(())
    }
}

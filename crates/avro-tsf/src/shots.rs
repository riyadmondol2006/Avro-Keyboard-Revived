//! Pictures of our small windows in every state (`examples/shots.rs`), so a
//! change to their look can be seen, on a build machine too.

use std::io::{self, Write};
use std::path::Path;

use crate::bar_look::{Bubble, Look, Part};
use crate::candidate::{List, Sign, Style, draw_list, draw_sign};
use crate::paint::Canvas;

/// Save `<name>.pam` for every window and state.
pub fn save_all(dir: &Path, dpi: i32) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let bar = Look {
        dpi,
        size: 1.1,
        high_contrast: false,
        slide: 0.0,
        caps: false,
        bijoy: false,
        hover: None,
        pressed: None,
    };
    let bars = [
        ("bangla", bar),
        ("english", Look { slide: 1.0, ..bar }),
        ("sliding", Look { slide: 0.4, ..bar }),
        (
            "hover-english",
            Look {
                hover: Some(Part::English),
                ..bar
            },
        ),
        (
            "hover-menu",
            Look {
                hover: Some(Part::Menu),
                ..bar
            },
        ),
        ("caps", Look { caps: true, ..bar }),
        (
            "caps-bijoy",
            Look {
                caps: true,
                bijoy: true,
                ..bar
            },
        ),
        ("normal", Look { size: 1.0, ..bar }),
        ("huge", Look { size: 1.5, ..bar }),
        (
            "contrast-bangla",
            Look {
                high_contrast: true,
                caps: true,
                ..bar
            },
        ),
        (
            "contrast-english",
            Look {
                high_contrast: true,
                slide: 1.0,
                ..bar
            },
        ),
    ];
    for (name, look) in bars {
        save(dir, &format!("bar-{name}"), look.draw(&look.layout()))?;
    }

    for (name, below, high_contrast) in [
        ("below", true, false),
        ("above", false, false),
        ("contrast", true, true),
    ] {
        let bubble = Bubble {
            title: "বাংলা আর ইংরেজি এখানে বদলান",
            detail: "কিবোর্ডের F12 চাপলেও হবে",
            dpi,
            size: 1.1,
            high_contrast,
            below,
        };
        let drawn = bubble.draw(bubble.measure().0 / 2.0);
        save(dir, &format!("hint-{name}"), drawn.map(|d| d.canvas))?;
    }

    for (suffix, high_contrast) in [("", false), ("-contrast", true)] {
        let style = crate::menu::Style {
            dpi,
            size: 1.1,
            high_contrast,
        };
        let [main, layouts] = crate::topbar::menu_pictures(style);
        save(dir, &format!("menu{suffix}"), main)?;
        save(dir, &format!("menu-layouts{suffix}"), layouts)?;
    }

    let items: Vec<String> = ["আমি", "আমী", "অমি", "ami"].map(String::from).into();
    let style = Style::default();
    let lists = [
        ("normal", style, 0),
        ("second", style, 1),
        (
            "caps",
            Style {
                caps_lock: true,
                ..style
            },
            0,
        ),
        (
            "contrast",
            Style {
                high_contrast: true,
                ..style
            },
            0,
        ),
        (
            "english",
            Style {
                bangla_ui: false,
                points: 14.0,
                ..style
            },
            0,
        ),
    ];
    for (name, style, selected) in lists {
        let list = List {
            roman: "ami",
            items: &items,
            selected,
        };
        let drawn = draw_list(&list, &style, dpi).map(|(c, _, _)| c);
        save(dir, &format!("list-{name}"), drawn)?;
    }

    for (name, sign) in [
        ("bangla", Sign::Bangla),
        ("english", Sign::English),
        ("bijoy-on", Sign::BijoyOn),
        ("bijoy-off", Sign::BijoyOff),
    ] {
        save(dir, &format!("sign-{name}"), draw_sign(sign, false, dpi))?;
    }
    Ok(())
}

/// Save the canvas with its transparency.
fn save(dir: &Path, name: &str, canvas: Option<Canvas>) -> io::Result<()> {
    let Some(mut canvas) = canvas else {
        return Err(io::Error::other(format!("could not draw {name}")));
    };
    let (w, h, pixels) = canvas.image();
    let mut out =
        format!("P7\nWIDTH {w}\nHEIGHT {h}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n")
            .into_bytes();
    for p in pixels {
        // A menu is copied by GDI, which leaves the opacity at 0.
        let a = if name.starts_with("menu") {
            255
        } else {
            p >> 24
        };
        // The colours are stored multiplied by the opacity.
        out.extend([16, 8, 0].map(|shift| {
            (((p >> shift) & 0xff) * 255)
                .checked_div(a)
                .map_or(0, |v| v.min(255)) as u8
        }));
        out.push(a as u8);
    }
    std::fs::File::create(dir.join(format!("{name}.pam")))?.write_all(&out)
}

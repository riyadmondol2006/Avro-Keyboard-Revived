//! The input menu (the menu of our input source in the menu bar).
//!
//! The menu is shown by a system process, so its items have no target: when
//! one is chosen InputMethodKit calls the action on the input controller with
//! `sender` = a dictionary holding the menu item under
//! `kIMKCommandMenuItemName` (older systems pass the item itself). Layout
//! items are identified by their `tag`.

use std::process::Command;

use avro_core::engine::InputMode;
use avro_core::{PHONETIC_LAYOUT_ID, fixed};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Sel};
use objc2::{ClassType, MainThreadMarker, MainThreadOnly, Message, msg_send, sel};
use objc2_app_kit::{NSControlStateValueOff, NSControlStateValueOn, NSMenu, NSMenuItem};
use objc2_foundation::{NSDictionary, NSString, ns_string};
use objc2_input_method_kit::kIMKCommandMenuItemName;

use super::state::with_state;
use crate::text::{MAIN_APP_PATH, Texts};

fn item(mtm: MainThreadMarker, title: &str, action: Sel) -> Retained<NSMenuItem> {
    // SAFETY: `action` names a method of our input controller.
    unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &NSString::from_str(title),
            Some(action),
            ns_string!(""),
        )
    }
}

fn check(item: &NSMenuItem, on: bool) {
    item.setState(if on {
        NSControlStateValueOn
    } else {
        NSControlStateValueOff
    });
}

/// Layout ids in menu order; an item's tag is its index here.
fn layout_ids() -> Vec<(String, String)> {
    let mut v = vec![(PHONETIC_LAYOUT_ID.to_string(), String::new())];
    v.extend(
        fixed::builtin_layouts()
            .iter()
            .map(|l| (l.id.clone(), l.name.clone())),
    );
    v
}

pub fn build(mtm: MainThreadMarker) -> Retained<NSMenu> {
    let (bangla_mode, layout, suggestions, lang) = with_state(|s| {
        // Pick up changes from the settings app, unless that would
        // interrupt the word being typed.
        if !s.engine.is_composing() {
            let _ = s.reload_if_changed();
        }
        let st = s.engine.settings();
        (
            s.engine.mode() == InputMode::Bangla,
            st.layout.clone(),
            st.suggestions,
            s.config().ui.language,
        )
    })
    .unwrap_or_else(|| {
        (
            true,
            PHONETIC_LAYOUT_ID.to_string(),
            true,
            Default::default(),
        )
    });
    let t = Texts::new(lang);

    let menu = NSMenu::new(mtm);
    menu.addItem(&item(mtm, t.mode(bangla_mode), sel!(avroToggleMode:)));
    menu.addItem(&NSMenuItem::separatorItem(mtm));

    let layouts = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str(t.layouts()));
    for (tag, (id, name)) in layout_ids().into_iter().enumerate() {
        let title = if id == PHONETIC_LAYOUT_ID {
            t.phonetic().to_string()
        } else {
            name
        };
        let it = item(mtm, &title, sel!(avroSelectLayout:));
        it.setTag(tag as isize);
        check(&it, id == layout);
        layouts.addItem(&it);
    }
    let layouts_item = NSMenuItem::new(mtm);
    layouts_item.setTitle(&NSString::from_str(t.layouts()));
    layouts_item.setSubmenu(Some(&layouts));
    menu.addItem(&layouts_item);

    let sugg = item(mtm, t.suggestions(), sel!(avroToggleSuggestions:));
    check(&sugg, suggestions);
    menu.addItem(&sugg);

    menu.addItem(&NSMenuItem::separatorItem(mtm));
    menu.addItem(&item(mtm, t.settings(), sel!(avroOpenSettings:)));
    menu
}

/// The menu item a menu action was sent for.
fn menu_item(sender: &AnyObject) -> Option<Retained<NSMenuItem>> {
    if let Some(item) = sender.downcast_ref::<NSMenuItem>() {
        return Some(item.retain());
    }
    // SAFETY: class check first; `objectForKey:` on an NSDictionary.
    unsafe {
        let is_dict: bool =
            msg_send![sender, isKindOfClass: NSDictionary::<AnyObject, AnyObject>::class()];
        if !is_dict {
            return None;
        }
        let obj: Option<Retained<AnyObject>> =
            msg_send![sender, objectForKey: kIMKCommandMenuItemName];
        obj?.downcast::<NSMenuItem>().ok()
    }
}

/// The layout id chosen with a layout menu item.
pub fn layout_id_from_sender(sender: Option<&AnyObject>) -> Option<String> {
    let item = menu_item(sender?)?;
    let ids = layout_ids();
    let tag = item.tag();
    if let Some((id, _)) = usize::try_from(tag).ok().and_then(|i| ids.get(i)) {
        return Some(id.clone());
    }
    // Fall back to the title (should the tag not survive the trip).
    let title = item.title().to_string();
    ids.into_iter()
        .find(|(_, name)| !name.is_empty() && *name == title)
        .map(|(id, _)| id)
}

/// Open the main app (settings and help). Runs `open` on a helper thread so
/// the input method never blocks.
pub fn open_settings() {
    std::thread::spawn(|| {
        let run = |args: &[&str]| {
            Command::new("/usr/bin/open")
                .args(args)
                .status()
                .is_ok_and(|s| s.success())
        };
        if !run(&["-b", avro_shared::BUNDLE_ID]) && !run(&[MAIN_APP_PATH]) {
            log::warn!(
                "could not open the settings app ({} / {MAIN_APP_PATH})",
                avro_shared::BUNDLE_ID
            );
        }
    });
}

//! Calls into the client application: the `id<IMKTextInput>` object that
//! InputMethodKit passes as `sender` / `client`. The protocol is declared in
//! HIToolbox (not in the objc2 bindings), so the few methods we need are sent
//! with `msg_send!`:
//!
//! ```objc
//! - (void)insertText:(id)string replacementRange:(NSRange)replacementRange;
//! - (void)setMarkedText:(id)string selectionRange:(NSRange)selectionRange
//!          replacementRange:(NSRange)replacementRange;
//! - (NSDictionary *)attributesForCharacterIndex:(NSUInteger)index
//!                          lineHeightRectangle:(NSRect *)lineRect;
//! - (NSRange)selectedRange;
//! - (NSRect)firstRectForCharacterRange:(NSRange)range actualRange:(NSRangePointer)actual;
//! ```
//!
//! Ranges count UTF-16 code units, which is what `NSString.length` returns.
//!
//! Every call goes through [`objc_call`]: with the `objc-exceptions` feature
//! an Objective-C exception raised by the client (for example because the
//! application quit in the middle of the call) is caught and logged instead
//! of reaching Rust's panic handling, which cannot catch it and would abort.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AnyThread, msg_send};
use objc2_app_kit::{NSMarkedClauseSegmentAttributeName, NSUnderlineStyleAttributeName};
use objc2_foundation::{
    NSAttributedString, NSDictionary, NSNotFound, NSNumber, NSPoint, NSRange, NSRect, NSSize,
    NSString,
};

use super::controller::Controller;

/// `{NSNotFound, 0}`: "no replacement range" (replace the marked text, or
/// the selection when there is none).
fn not_found() -> NSRange {
    NSRange::new(NSNotFound as usize, 0)
}

/// `kTSMHiliteConvertedText` (TextServices.h): converted text, thin
/// underline. Passed to `-[IMKInputController markForStyle:atRange:]`.
const TSM_HILITE_CONVERTED_TEXT: isize = 4;

/// Run a call into the client, catching Objective-C exceptions when the
/// `objc-exceptions` feature is enabled. Returns `None` if one was raised.
pub fn objc_call<R>(what: &str, f: impl FnOnce() -> R) -> Option<R> {
    #[cfg(feature = "objc-exceptions")]
    {
        match objc2::exception::catch(std::panic::AssertUnwindSafe(f)) {
            Ok(r) => Some(r),
            Err(e) => {
                log::error!("Objective-C exception during {what}: {e:?}");
                None
            }
        }
    }
    #[cfg(not(feature = "objc-exceptions"))]
    {
        let _ = what;
        Some(f())
    }
}

/// Insert finished text (replaces any marked text).
pub fn insert_text(client: &AnyObject, text: &str) {
    let s = NSString::from_str(text);
    let s: &AnyObject = &s;
    // SAFETY: IMKTextInput method; `string` may be an NSString.
    objc_call("insertText:replacementRange:", || unsafe {
        let _: () = msg_send![client, insertText: s, replacementRange: not_found()];
    });
}

/// Show `text` as the word being composed (underlined, caret at its end).
/// An empty `text` removes the marked text.
pub fn set_marked_text(controller: &Controller, client: &AnyObject, text: &str) {
    let s = NSString::from_str(text);
    let len = s.length();
    if len == 0 {
        send_marked(client, &s, 0);
    } else {
        let attrs = marked_attributes(controller, NSRange::new(0, len));
        // SAFETY: the attribute dictionary holds valid NSAttributedString keys/values.
        let a = unsafe {
            NSAttributedString::initWithString_attributes(
                NSAttributedString::alloc(),
                &s,
                Some(&attrs),
            )
        };
        send_marked(client, &a, len);
    }
}

fn send_marked(client: &AnyObject, string: &AnyObject, len: usize) {
    // SAFETY: IMKTextInput method; `string` may be an NSString or NSAttributedString.
    objc_call(
        "setMarkedText:selectionRange:replacementRange:",
        || unsafe {
            let _: () = msg_send![
                client,
                setMarkedText: string,
                selectionRange: NSRange::new(len, 0),
                replacementRange: not_found()
            ];
        },
    );
}

/// The attributes InputMethodKit wants for marked text (underline + clause
/// segment), with a hand-made fallback.
fn marked_attributes(
    controller: &Controller,
    range: NSRange,
) -> Retained<NSDictionary<NSString, AnyObject>> {
    // SAFETY: `markForStyle:atRange:` returns an NSDictionary (or nil).
    let dict: Option<Retained<NSDictionary<NSString, AnyObject>>> =
        objc_call("markForStyle:atRange:", || unsafe {
            msg_send![controller, markForStyle: TSM_HILITE_CONVERTED_TEXT, atRange: range]
        })
        .flatten();
    if let Some(d) = dict {
        return d;
    }
    let underline = NSNumber::new_isize(1); // NSUnderlineStyleSingle
    let segment = NSNumber::new_isize(0);
    // SAFETY: AppKit attribute name constants.
    let (k1, k2) = unsafe {
        (
            NSUnderlineStyleAttributeName,
            NSMarkedClauseSegmentAttributeName,
        )
    };
    NSDictionary::from_slices(&[k1, k2], &[underline.as_ref(), segment.as_ref()])
}

/// Screen rectangle of the line at the start of the marked text (or the
/// caret), in Cocoa screen coordinates (origin bottom-left).
pub fn caret_rect(client: &AnyObject) -> Option<NSRect> {
    let empty = |r: &NSRect| {
        r.origin.x == 0.0 && r.origin.y == 0.0 && r.size.width == 0.0 && r.size.height == 0.0
    };
    let usable = |r: &NSRect| !empty(r) && r.origin.x.is_finite() && r.origin.y.is_finite();
    let mut rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(0.0, 0.0));
    let rect_ptr: *mut NSRect = &mut rect;
    // SAFETY: IMKTextInput method; `lineRect` is a valid out pointer.
    objc_call(
        "attributesForCharacterIndex:lineHeightRectangle:",
        || unsafe {
            let _: Option<Retained<AnyObject>> = msg_send![client, attributesForCharacterIndex: 0usize, lineHeightRectangle: rect_ptr];
        },
    );
    if usable(&rect) {
        return Some(rect);
    }
    // Fallback: the first rectangle of the selection.
    // SAFETY: IMKTextInput methods; `actualRange` may be NULL.
    let r: NSRect = objc_call("firstRectForCharacterRange:actualRange:", || unsafe {
        let sel: NSRange = msg_send![client, selectedRange];
        let range = if sel.location == NSNotFound as usize {
            NSRange::new(0, 0)
        } else {
            sel
        };
        msg_send![client, firstRectForCharacterRange: range, actualRange: std::ptr::null_mut::<NSRange>()]
    })?;
    usable(&r).then_some(r)
}

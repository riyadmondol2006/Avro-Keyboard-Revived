//! The suggestion (candidate) window: a borderless, non-activating `NSPanel`
//! drawn by hand. `IMKCandidates` is deliberately not used: it is buggy on
//! recent macOS versions (wrong positions, invisible panels, crashes).
//!
//! Layout (top to bottom): the typed English letters in a small font (if
//! enabled), then one row per suggestion, the selected row highlighted.
//! Clicking a row commits that suggestion.

use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAttributedStringNSStringDrawing, NSBackingStoreType, NSBezierPath, NSColor, NSEvent, NSFont,
    NSFontAttributeName, NSForegroundColorAttributeName, NSPanel, NSPopUpMenuWindowLevel,
    NSResponder, NSScreen, NSScreenSaverWindowLevel, NSView, NSWindowAnimationBehavior,
    NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::{NSAttributedString, NSDictionary, NSPoint, NSRect, NSSize, NSString};

/// What to show.
#[derive(Debug, Clone, PartialEq)]
pub struct PanelContent {
    /// The English letters typed so far (None = don't show the line).
    pub hint: Option<String>,
    /// The suggestions on this page.
    pub items: Vec<String>,
    /// Engine index of `items[0]` (the list is paged).
    pub first_index: usize,
    /// Highlighted entry of `items`.
    pub selected: usize,
    /// Point size of the suggestions.
    pub font_points: f64,
    pub high_contrast: bool,
}

/// Fonts that contain Bangla, best first. The system font falls back to a
/// Bangla font by itself, so it is the last resort.
const BANGLA_FONTS: [&str; 4] = [
    "KohinoorBangla-Regular",
    "Kohinoor Bangla",
    "BanglaSangamMN",
    "Bangla Sangam MN",
];

fn bangla_font(points: f64) -> Retained<NSFont> {
    for name in BANGLA_FONTS {
        if let Some(f) = NSFont::fontWithName_size(&NSString::from_str(name), points) {
            return f;
        }
    }
    NSFont::systemFontOfSize(points)
}

fn srgb(r: f64, g: f64, b: f64) -> Retained<NSColor> {
    NSColor::colorWithSRGBRed_green_blue_alpha(r, g, b, 1.0)
}

/// Colours of one theme. Normal: system colours (follow light/dark mode)
/// with a fixed deep blue selection, white text on it (contrast ≈ 5.8:1
/// regardless of the user's accent colour). High contrast: white on black,
/// black on yellow for the selection, thick white border.
struct Theme {
    background: Retained<NSColor>,
    border: Retained<NSColor>,
    border_width: f64,
    text: Retained<NSColor>,
    hint: Retained<NSColor>,
    selection: Retained<NSColor>,
    selected_text: Retained<NSColor>,
}

impl Theme {
    fn new(high_contrast: bool) -> Theme {
        if high_contrast {
            Theme {
                background: NSColor::blackColor(),
                border: NSColor::whiteColor(),
                border_width: 2.0,
                text: NSColor::whiteColor(),
                hint: srgb(1.0, 0.85, 0.0),
                selection: srgb(1.0, 0.85, 0.0),
                selected_text: NSColor::blackColor(),
            }
        } else {
            Theme {
                background: NSColor::textBackgroundColor(),
                border: NSColor::separatorColor(),
                border_width: 1.0,
                text: NSColor::labelColor(),
                hint: NSColor::secondaryLabelColor(),
                selection: srgb(0.04, 0.37, 0.84),
                selected_text: NSColor::whiteColor(),
            }
        }
    }
}

fn attributed(text: &str, font: &NSFont, color: &NSColor) -> Retained<NSAttributedString> {
    // SAFETY: AppKit attribute name constants with matching value types.
    unsafe {
        let attrs: Retained<NSDictionary<NSString, AnyObject>> = NSDictionary::from_slices(
            &[NSFontAttributeName, NSForegroundColorAttributeName],
            &[font.as_ref(), color.as_ref()],
        );
        NSAttributedString::initWithString_attributes(
            NSAttributedString::alloc(),
            &NSString::from_str(text),
            Some(&attrs),
        )
    }
}

/// Everything the view needs to draw and hit-test, measured once per update.
struct Prepared {
    theme: Theme,
    hint: Option<Retained<NSAttributedString>>,
    /// (normal, selected) rendering of each suggestion.
    items: Vec<(Retained<NSAttributedString>, Retained<NSAttributedString>)>,
    first_index: usize,
    selected: usize,
    pad_x: f64,
    pad_y: f64,
    hint_height: f64,
    /// y of the first suggestion row (flipped coordinates).
    list_top: f64,
    row_height: f64,
    row_pad_y: f64,
    size: NSSize,
}

impl Prepared {
    fn new(c: &PanelContent) -> Prepared {
        let theme = Theme::new(c.high_contrast);
        let points = c.font_points.max(8.0);
        let font = bangla_font(points);
        let hint_font = NSFont::systemFontOfSize((points * 0.7).max(11.0));
        let pad_x = (points * 0.6).round().max(8.0);
        let pad_y = 5.0;
        let row_pad_y = (points * 0.2).round().max(2.0);

        let hint = c
            .hint
            .as_deref()
            .filter(|h| !h.is_empty())
            .map(|h| attributed(h, &hint_font, &theme.hint));
        let items: Vec<_> = c
            .items
            .iter()
            .map(|s| {
                (
                    attributed(s, &font, &theme.text),
                    attributed(s, &font, &theme.selected_text),
                )
            })
            .collect();

        let mut width: f64 = 0.0;
        let mut text_h: f64 = font.ascender() - font.descender() + font.leading();
        for (a, _) in &items {
            let s = a.size();
            width = width.max(s.width);
            text_h = text_h.max(s.height);
        }
        let row_height = (text_h + 2.0 * row_pad_y).ceil();
        let (hint_height, hint_w) = match &hint {
            Some(h) => {
                let s = h.size();
                (s.height.ceil() + 4.0, s.width)
            }
            None => (0.0, 0.0),
        };
        width = width.max(hint_w);
        let list_top = pad_y + hint_height;
        let w = (width + 2.0 * pad_x).ceil().max(points * 4.0);
        let h = (list_top + row_height * items.len() as f64 + pad_y).ceil();
        Prepared {
            theme,
            hint,
            items,
            first_index: c.first_index,
            selected: c.selected,
            pad_x,
            pad_y,
            hint_height,
            list_top,
            row_height,
            row_pad_y,
            size: NSSize::new(w, h),
        }
    }

    /// Engine index of the suggestion at `y` (flipped view coordinates).
    fn index_at(&self, y: f64) -> Option<usize> {
        if y < self.list_top {
            return None;
        }
        let i = ((y - self.list_top) / self.row_height).floor() as usize;
        (i < self.items.len()).then_some(self.first_index + i)
    }

    fn draw(&self, bounds: NSRect) {
        let t = &self.theme;
        let inset = t.border_width / 2.0;
        let frame = NSRect::new(
            NSPoint::new(bounds.origin.x + inset, bounds.origin.y + inset),
            NSSize::new(
                bounds.size.width - 2.0 * inset,
                bounds.size.height - 2.0 * inset,
            ),
        );
        let bg = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(frame, 8.0, 8.0);
        t.background.setFill();
        bg.fill();

        if let Some(hint) = &self.hint {
            hint.drawAtPoint(NSPoint::new(self.pad_x, self.pad_y));
            // Thin separator under the typed letters.
            let y = self.pad_y + self.hint_height - 2.0;
            let line = NSRect::new(
                NSPoint::new(self.pad_x / 2.0, y),
                NSSize::new(bounds.size.width - self.pad_x, 1.0),
            );
            t.border.setFill();
            NSBezierPath::fillRect(line);
        }

        for (i, (normal, selected)) in self.items.iter().enumerate() {
            let y = self.list_top + i as f64 * self.row_height;
            let text = if i == self.selected {
                let r = NSRect::new(
                    NSPoint::new(self.pad_x / 2.0, y),
                    NSSize::new(bounds.size.width - self.pad_x, self.row_height),
                );
                t.selection.setFill();
                NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(r, 5.0, 5.0).fill();
                selected
            } else {
                normal
            };
            text.drawAtPoint(NSPoint::new(self.pad_x, y + self.row_pad_y));
        }

        t.border.setStroke();
        bg.setLineWidth(t.border_width);
        bg.stroke();
    }
}

#[derive(Default)]
pub struct ViewIvars {
    prepared: RefCell<Option<Prepared>>,
}

define_class!(
    // SAFETY: NSView has no subclassing requirements; no Drop impl.
    #[unsafe(super(NSView, NSResponder, objc2_foundation::NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "AvroRevivedCandidateView"]
    #[ivars = ViewIvars]
    pub struct CandidateView;

    impl CandidateView {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty: NSRect) {
            super::guard("drawRect:", (), || {
                if let Ok(p) = self.ivars().prepared.try_borrow()
                    && let Some(p) = p.as_ref()
                {
                    p.draw(self.bounds());
                }
            });
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            super::guard("mouseDown:", (), || {
                let p = self.convertPoint_fromView(event.locationInWindow(), None);
                let row = self.ivars().prepared.try_borrow().ok().and_then(|pr| pr.as_ref().and_then(|pr| pr.index_at(p.y)));
                if let Some(i) = row {
                    super::controller::candidate_clicked(i);
                }
            });
        }
    }
);

/// Window level of the panel: above menus (`NSPopUpMenuWindowLevel`) and
/// also above launcher panels such as Spotlight or Alfred, which sit higher
/// than menus (other input methods, e.g. Squirrel and vChewing, use similarly
/// high levels for the same reason). It is only visible while typing.
fn panel_level() -> isize {
    NSPopUpMenuWindowLevel.max(NSScreenSaverWindowLevel)
}

struct Window {
    panel: Retained<NSPanel>,
    view: Retained<CandidateView>,
    shown: Option<PanelContent>,
}

thread_local! {
    static WINDOW: RefCell<Option<Window>> = const { RefCell::new(None) };
}

fn create(mtm: MainThreadMarker) -> Window {
    let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(100.0, 40.0));
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(mtm),
        rect,
        NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
        NSBackingStoreType::Buffered,
        false,
    );
    // SAFETY: we keep our own strong reference and never `close` it.
    unsafe { panel.setReleasedWhenClosed(false) };
    // `setFloatingPanel:` resets the level to NSFloatingWindowLevel, so it
    // must come before `setLevel:`.
    panel.setFloatingPanel(true);
    panel.setLevel(panel_level());
    panel.setBecomesKeyOnlyIfNeeded(true);
    // We are a background-only app and never "active": without this the
    // panel would be hidden immediately.
    panel.setHidesOnDeactivate(false);
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(true);
    panel.setIgnoresMouseEvents(false);
    panel.setAnimationBehavior(NSWindowAnimationBehavior::None);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );

    let view = CandidateView::alloc(mtm).set_ivars(ViewIvars::default());
    // SAFETY: NSView's designated initializer.
    let view: Retained<CandidateView> = unsafe { msg_send![super(view), initWithFrame: rect] };
    panel.setContentView(Some(&view));
    Window {
        panel,
        view,
        shown: None,
    }
}

/// Where to put a panel of `size` for a caret line rectangle `caret`
/// (screen coordinates): below the line, or above it when there is no room
/// below; always inside the visible frame of the screen with the caret.
fn place(mtm: MainThreadMarker, caret: NSRect, size: NSSize, pad_x: f64) -> NSPoint {
    let screens = NSScreen::screens(mtm);
    let contains = |r: NSRect, p: NSPoint| {
        p.x >= r.origin.x
            && p.x <= r.origin.x + r.size.width
            && p.y >= r.origin.y
            && p.y <= r.origin.y + r.size.height
    };
    let visible = screens
        .iter()
        .find(|s| contains(s.frame(), caret.origin))
        .or_else(|| NSScreen::mainScreen(mtm))
        .map(|s| s.visibleFrame());
    let gap = 4.0;
    let mut x = caret.origin.x - pad_x;
    let mut y = caret.origin.y - gap - size.height;
    if let Some(v) = visible {
        let (min_x, max_x) = (v.origin.x, v.origin.x + v.size.width);
        let (min_y, max_y) = (v.origin.y, v.origin.y + v.size.height);
        if y < min_y {
            y = caret.origin.y + caret.size.height + gap; // above the line
        }
        x = x.min(max_x - size.width).max(min_x);
        y = y.min(max_y - size.height).max(min_y);
    }
    NSPoint::new(x.round(), y.round())
}

/// Show (or update) the window for `content` next to `caret`.
pub fn show(mtm: MainThreadMarker, content: PanelContent, caret: Option<NSRect>) {
    WINDOW.with(|w| {
        let Ok(mut slot) = w.try_borrow_mut() else {
            return;
        };
        let win = slot.get_or_insert_with(|| create(mtm));
        let prepared = Prepared::new(&content);
        let size = prepared.size;
        let pad_x = prepared.pad_x;
        if let Ok(mut p) = win.view.ivars().prepared.try_borrow_mut() {
            *p = Some(prepared);
        }
        let caret = caret.unwrap_or_else(|| {
            let m = NSEvent::mouseLocation();
            NSRect::new(NSPoint::new(m.x, m.y - 20.0), NSSize::new(0.0, 20.0))
        });
        let origin = place(mtm, caret, size, pad_x);
        win.panel.setLevel(panel_level());
        win.panel.setFrame_display(NSRect::new(origin, size), true);
        win.view.setNeedsDisplay(true);
        win.panel.invalidateShadow();
        // We are never the active app, so plain `orderFront:` is not enough.
        win.panel.orderFrontRegardless();
        win.shown = Some(content);
    });
}

/// Hide the window (if shown).
pub fn hide() {
    WINDOW.with(|w| {
        let Ok(mut slot) = w.try_borrow_mut() else {
            return;
        };
        if let Some(win) = slot.as_mut()
            && win.shown.take().is_some()
        {
            win.panel.orderOut(None);
        }
    });
}

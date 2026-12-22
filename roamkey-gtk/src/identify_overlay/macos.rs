//! macOS identify overlay: one borderless, non-activating `NSPanel` per
//! screen. All AppKit calls happen on the main thread (GTK's thread on
//! macOS), enforced by `MainThreadMarker`.

use std::time::Duration;

use gtk::glib;
use objc2::{MainThreadMarker, MainThreadOnly, rc::Retained, sel};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSBackingStoreType, NSBox, NSBoxType, NSColor,
    NSFont, NSLineBreakMode, NSPanel, NSScreen, NSScreenSaverWindowLevel, NSTextAlignment,
    NSTextField, NSTitlePosition, NSView, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::{
    NSArray, NSDate, NSObjectNSDelayedPerforming, NSPoint, NSRect, NSRunLoop, NSRunLoopCommonModes,
    NSSize, NSString,
};

use super::{corner_radius, fit_font_size, initial_font_size, max_text_width, panel_size};

/// Show `text` on every screen; returns how many panels went up.
pub(super) fn show(text: &str, secs: u32) -> Result<usize, String> {
    let mtm = MainThreadMarker::new().ok_or("not on the main thread")?;
    // Idempotent: returns GTK's existing NSApplication.
    let _app = NSApplication::sharedApplication(mtm);

    let screens = NSScreen::screens(mtm);
    if screens.is_empty() {
        return Err("no screens reported by NSScreen".to_owned());
    }
    let ns_text = NSString::from_str(text);
    let mut shown = 0;
    for screen in screens.iter() {
        let panel = make_panel(mtm, &screen, text, &ns_text);
        panel.orderFrontRegardless();
        schedule_close(&panel, secs);
        shown += 1;
    }
    Ok(shown)
}

fn make_panel(
    mtm: MainThreadMarker,
    screen: &NSScreen,
    text: &str,
    ns_text: &NSString,
) -> Retained<NSPanel> {
    let frame = screen.frame();
    let (sw, sh) = (frame.size.width, frame.size.height);

    let label = NSTextField::labelWithString(ns_text, mtm);
    label.setTextColor(Some(&NSColor::whiteColor()));
    label.setAlignment(NSTextAlignment::Center);
    label.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
    label.setUsesSingleLineMode(true);
    label.setMaximumNumberOfLines(1);

    // Estimate, measure, then shrink once if the real glyphs are wider.
    let mut font = initial_font_size(sw, sh, text);
    label.setFont(Some(&NSFont::boldSystemFontOfSize(font)));
    label.sizeToFit();
    let fitted = fit_font_size(font, label.frame().size.width, sw);
    if fitted < font {
        font = fitted;
        label.setFont(Some(&NSFont::boldSystemFontOfSize(font)));
        label.sizeToFit();
    }
    let measured = label.frame().size;
    // Past MIN_FONT the label truncates with an ellipsis instead.
    let text_w = measured.width.min(max_text_width(sw, font));
    let (pw, ph) = panel_size(text_w, measured.height, font, sw);

    let origin = NSPoint::new(
        frame.origin.x + ((sw - pw) / 2.0).round(),
        frame.origin.y + ((sh - ph) / 2.0).round(),
    );
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(mtm),
        NSRect::new(origin, NSSize::new(pw, ph)),
        NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
        NSBackingStoreType::Buffered,
        false,
    );
    // We own the panel through `Retained`; AppKit must not release it too.
    unsafe { panel.setReleasedWhenClosed(false) };
    panel.setFloatingPanel(true);
    panel.setBecomesKeyOnlyIfNeeded(true);
    panel.setHidesOnDeactivate(false);
    panel.setIgnoresMouseEvents(true);
    panel.setExcludedFromWindowsMenu(true);
    panel.setOpaque(false);
    panel.setHasShadow(true);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    // Above full-screen apps and the menu bar; it is gone in seconds.
    panel.setLevel(NSScreenSaverWindowLevel);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );

    let local = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(pw, ph));
    let container = NSView::initWithFrame(NSView::alloc(mtm), local);

    let background = NSBox::initWithFrame(NSBox::alloc(mtm), local);
    background.setBoxType(NSBoxType::Custom);
    background.setTitlePosition(NSTitlePosition::NoTitle);
    background.setBorderWidth(0.0);
    background.setCornerRadius(corner_radius(ph));
    background.setFillColor(&NSColor::colorWithWhite_alpha(0.08, 0.82));
    container.addSubview(&background);

    label.setFrame(NSRect::new(
        NSPoint::new(
            ((pw - text_w) / 2.0).round(),
            ((ph - measured.height) / 2.0).round(),
        ),
        NSSize::new(text_w, measured.height),
    ));
    container.addSubview(&label);

    panel.setContentView(Some(&container));
    panel
}

/// Close after `secs`. The run-loop perform (common modes, so it also
/// fires during menu tracking) retains the panel until it runs; the
/// glib timeout is a backstop in case the GTK loop isn't pumping that
/// run-loop mode. Closing twice is harmless.
fn schedule_close(panel: &Retained<NSPanel>, secs: u32) {
    // SAFETY: AppKit exports this constant; reading it has no side effects.
    let common = unsafe { NSRunLoopCommonModes };
    let modes = NSArray::from_slice(&[common]);
    // SAFETY: `close` is a valid NSWindow selector taking no argument.
    unsafe {
        panel.performSelector_withObject_afterDelay_inModes(
            sel!(close),
            None,
            f64::from(secs),
            &modes,
        );
    }
    let panel = panel.clone();
    glib::timeout_add_local_once(Duration::from_secs(u64::from(secs) + 1), move || {
        panel.close();
    });
}

/// Development entry: show once without a GTK application and spin the
/// run loop until the panels have closed.
pub(super) fn dev_run(text: &str, secs: u32) {
    let Some(mtm) = MainThreadMarker::new() else {
        log::error!("identify: dev_run must be called on the main thread");
        return;
    };
    let app = NSApplication::sharedApplication(mtm);
    // No Dock icon, no menu bar takeover for the dev process.
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    app.finishLaunching();
    match show(text, secs) {
        Ok(n) => log::info!("identify: dev overlay on {n} screen(s) for {secs}s"),
        Err(e) => {
            log::error!("identify: dev overlay failed: {e}");
            return;
        }
    }
    let until = NSDate::dateWithTimeIntervalSinceNow(f64::from(secs) + 0.5);
    NSRunLoop::currentRunLoop().runUntilDate(&until);
}

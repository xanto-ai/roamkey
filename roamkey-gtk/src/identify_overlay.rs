//! "Identify" overlay: briefly shows this computer's name, in large
//! type, on every screen it has (FR-025, research R11).
//!
//! - macOS: one non-activating, click-through `NSPanel` per screen that
//!   joins all Spaces and floats over full-screen apps ([`macos`]).
//! - Windows: one topmost, click-through, non-activating layered window
//!   per monitor, text drawn with GDI ([`win32`]).
//! - Everything else (Linux): a desktop notification through the running
//!   `adw::Application`, selected at runtime with `cfg!` so the code is
//!   compiled — and tested — on every platform (contracts 9.6).
//!
//! When the native overlay can't be created we fall back to the
//! notification; when that is impossible too, we only log.
//!
//! Threading: AppKit and the Win32 overlay windows must live on the GTK
//! thread (its main loop pumps both the Cocoa run loop and the Win32
//! message queue). [`show`] may be called from any thread; it hops onto
//! the default `glib::MainContext` first.

// The panel measurements are only used by the two native overlays.
#![cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]

#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod win32;

use gtk::{gio, glib, prelude::*};

/// Shown for this long when the caller passes `secs == 0`.
pub(crate) const DEFAULT_SECS: u32 = 4;
/// Upper bound so a bogus request can't cover the screen for minutes.
pub(crate) const MAX_SECS: u32 = 30;
/// Longest name (in chars, before the ellipsis) we put on screen.
const MAX_CHARS: usize = 48;
/// Notification id, so a repeated identify replaces the previous one.
const NOTIFICATION_ID: &str = "roamkey-identify";

/// Show `name` on every screen of this computer for `secs` seconds.
///
/// `secs == 0` means [`DEFAULT_SECS`]; values above [`MAX_SECS`] are
/// capped. Never blocks and never steals focus.
pub fn show(name: &str, secs: u32) {
    show_with_title(name, secs, None);
}

/// Like [`show`], with a caller-provided (localized) title for the
/// notification fallback. Without one the notification's title is the
/// name itself and it has no body.
pub fn show_with_title(name: &str, secs: u32, notification_title: Option<&str>) {
    let Some(text) = display_text(name) else {
        log::warn!("identify: empty computer name, nothing to show");
        return;
    };
    let secs = clamp_secs(secs);
    let title = notification_title.map(str::to_owned);
    glib::MainContext::default().invoke(move || show_on_main(&text, secs, title.as_deref()));
}

fn show_on_main(text: &str, secs: u32, title: Option<&str>) {
    if cfg!(target_os = "linux") {
        notify(text, title);
        return;
    }
    match show_native(text, secs) {
        Ok(screens) => log::info!("identify: showing overlay on {screens} screen(s) for {secs}s"),
        Err(e) => {
            log::warn!(
                "identify: native overlay unavailable ({e}), falling back to a notification"
            );
            notify(text, title);
        }
    }
}

/// Returns the number of screens the overlay went up on.
fn show_native(text: &str, secs: u32) -> Result<usize, String> {
    #[cfg(target_os = "macos")]
    let native = macos::show;
    #[cfg(windows)]
    let native = win32::show;
    #[cfg(not(any(target_os = "macos", windows)))]
    let native = |_: &str, _: u32| -> Result<usize, String> {
        Err("no native overlay on this platform".to_owned())
    };
    native(text, secs)
}

/// Desktop notification through the running application. Compiled on
/// every platform; only Linux (and native-overlay failures) use it.
fn notify(text: &str, title: Option<&str>) {
    let Some(app) = gio::Application::default() else {
        log::info!("identify: no application to notify through; name was {text:?}");
        return;
    };
    if !app.is_registered() {
        log::info!("identify: application not registered, cannot notify; name was {text:?}");
        return;
    }
    let notification = match title {
        Some(title) => {
            let n = gio::Notification::new(title);
            n.set_body(Some(text));
            n
        }
        None => gio::Notification::new(text),
    };
    notification.set_priority(gio::NotificationPriority::High);
    app.send_notification(Some(NOTIFICATION_ID), &notification);
}

/// Development entry: show the overlay once and block until it is gone,
/// running the platform event loop itself (no GTK application needed).
/// Must be called on the process's main thread.
pub(crate) fn dev_show_blocking(name: &str, secs: u32) {
    let Some(text) = display_text(name) else {
        log::warn!("identify: empty computer name, nothing to show");
        return;
    };
    let secs = clamp_secs(secs);
    #[cfg(target_os = "macos")]
    macos::dev_run(&text, secs);
    #[cfg(windows)]
    win32::dev_run(&text, secs);
    #[cfg(not(any(target_os = "macos", windows)))]
    log::info!("identify: no native overlay here; would notify {text:?} for {secs}s");
}

/// `0` → default, otherwise capped at [`MAX_SECS`].
pub(crate) fn clamp_secs(secs: u32) -> u32 {
    match secs {
        0 => DEFAULT_SECS,
        s => s.min(MAX_SECS),
    }
}

/// Normalise a name for display: control characters and whitespace runs
/// become one space, ends are trimmed, and overly long names are cut
/// (without splitting an emoji sequence or a base+mark pair) with `…`.
/// `None` if nothing printable is left.
pub(crate) fn display_text(name: &str) -> Option<String> {
    let mut chars: Vec<char> = Vec::with_capacity(name.len());
    for c in name.chars() {
        if c.is_whitespace() || c.is_control() {
            if chars.last().is_some_and(|&p| p != ' ') {
                chars.push(' ');
            }
        } else {
            chars.push(c);
        }
    }
    while chars.last() == Some(&' ') {
        chars.pop();
    }
    if chars.is_empty() {
        return None;
    }
    if chars.len() <= MAX_CHARS {
        return Some(chars.into_iter().collect());
    }

    let mut end = MAX_CHARS;
    // Back off while the first dropped char would attach to what we keep,
    // or the last kept char is a joiner waiting for its partner.
    while end > 1 && (attaches_to_previous(chars[end]) || chars[end - 1] == '\u{200D}') {
        end -= 1;
    }
    // Regional indicators pair up into flags; never keep half a pair.
    let ri_run = chars[..end]
        .iter()
        .rev()
        .take_while(|c| is_regional_indicator(**c))
        .count();
    if ri_run % 2 == 1 {
        end -= 1;
    }
    let mut out: String = chars[..end].iter().collect();
    out.truncate(out.trim_end().len());
    out.push('…');
    Some(out)
}

fn attaches_to_previous(c: char) -> bool {
    matches!(c as u32,
        0x200D                // zero-width joiner
        | 0x0300..=0x036F     // combining diacritics
        | 0x0483..=0x0489
        | 0x0591..=0x05C7     // Hebrew points
        | 0x064B..=0x065F     // Arabic harakat
        | 0x0670
        | 0x1AB0..=0x1AFF
        | 0x1DC0..=0x1DFF
        | 0x20D0..=0x20FF
        | 0xFE00..=0xFE0F     // variation selectors
        | 0xFE20..=0xFE2F
        | 0x1F3FB..=0x1F3FF   // emoji skin tones
        | 0xE0020..=0xE007F   // emoji tag sequences
        | 0xE0100..=0xE01EF)
}

fn is_regional_indicator(c: char) -> bool {
    matches!(c as u32, 0x1F1E6..=0x1F1FF)
}

/// Roughly full-width glyphs (CJK, Hangul, emoji) — about one em wide.
fn is_wide(c: char) -> bool {
    matches!(c as u32,
        0x1100..=0x115F
        | 0x2E80..=0xA4CF
        | 0xAC00..=0xD7A3
        | 0xF900..=0xFAFF
        | 0xFE30..=0xFE4F
        | 0xFF00..=0xFF60
        | 0xFFE0..=0xFFE6
        | 0x1F000..=0x1FAFF
        | 0x20000..=0x3FFFD)
}

/// Estimated text width in ems for a bold system font.
pub(crate) fn estimated_ems(text: &str) -> f64 {
    text.chars()
        .filter(|c| !attaches_to_previous(*c))
        .map(|c| if is_wide(c) { 1.0 } else { 0.62 })
        .sum()
}

/// Smallest font we drop to before relying on truncation.
pub(crate) const MIN_FONT: f64 = 18.0;
/// Largest font, so a short name on a huge display stays tasteful.
const MAX_FONT: f64 = 160.0;
/// Fraction of the screen width the panel may use.
const MAX_PANEL_WIDTH: f64 = 0.85;

/// Space left for the text itself on a screen `screen_w` wide, given
/// the horizontal padding that `font` implies.
pub(crate) fn max_text_width(screen_w: f64, font: f64) -> f64 {
    (screen_w * MAX_PANEL_WIDTH - 2.0 * pad_x(font)).max(1.0)
}

fn pad_x(font: f64) -> f64 {
    font * 0.6
}

fn pad_y(font: f64) -> f64 {
    font * 0.35
}

/// First guess at the font size (px / points) for `text` on a screen of
/// the given size: about an eighth of the height, shrunk so the estimated
/// width fits.
pub(crate) fn initial_font_size(screen_w: f64, screen_h: f64, text: &str) -> f64 {
    let by_height = (screen_h * 0.12).min(MAX_FONT);
    // Padding scales with the font, so solve width + 2·pad ≤ limit.
    let ems = estimated_ems(text).max(1.0);
    let by_width = screen_w * MAX_PANEL_WIDTH / (ems + 2.0 * pad_x(1.0));
    by_height.min(by_width).max(MIN_FONT)
}

/// Shrink `font` proportionally when the measured text is wider than
/// the room the screen leaves for it. Never below [`MIN_FONT`]; beyond
/// that the platform truncates with an ellipsis.
pub(crate) fn fit_font_size(font: f64, measured_w: f64, screen_w: f64) -> f64 {
    let room = max_text_width(screen_w, font);
    if measured_w <= room || measured_w <= 0.0 {
        font
    } else {
        // Slightly under-shoot so rounding never overflows by a pixel.
        (font * room / measured_w * 0.98).max(MIN_FONT)
    }
}

/// Panel size around text of the given measured size, never wider than
/// the screen allows.
pub(crate) fn panel_size(text_w: f64, text_h: f64, font: f64, screen_w: f64) -> (f64, f64) {
    let w = (text_w + 2.0 * pad_x(font)).min(screen_w * MAX_PANEL_WIDTH);
    let h = text_h + 2.0 * pad_y(font);
    (w.ceil(), h.ceil())
}

/// Corner radius for a panel of height `h`.
pub(crate) fn corner_radius(h: f64) -> f64 {
    (h * 0.18).clamp(8.0, 40.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secs_zero_means_default_and_large_is_capped() {
        assert_eq!(clamp_secs(0), DEFAULT_SECS);
        assert_eq!(clamp_secs(1), 1);
        assert_eq!(clamp_secs(4), 4);
        assert_eq!(clamp_secs(MAX_SECS), MAX_SECS);
        assert_eq!(clamp_secs(u32::MAX), MAX_SECS);
    }

    #[test]
    fn display_text_normalises_whitespace() {
        assert_eq!(
            display_text("  sample-mac \n").as_deref(),
            Some("sample-mac")
        );
        assert_eq!(display_text("a\t\tb\r\nc").as_deref(), Some("a b c"));
        assert_eq!(display_text(" \n\t\u{0}"), None);
        assert_eq!(display_text(""), None);
    }

    #[test]
    fn short_names_are_kept_verbatim() {
        for name in ["工作室的电脑", "مكتب", "🦀 dev box", "e\u{301}cole"] {
            assert_eq!(display_text(name).as_deref(), Some(name));
        }
    }

    #[test]
    fn long_names_are_cut_with_ellipsis() {
        let long = "x".repeat(200);
        let out = display_text(&long).unwrap();
        assert_eq!(out.chars().count(), MAX_CHARS + 1);
        assert!(out.ends_with('…'));

        let cjk = "漫".repeat(100);
        let out = display_text(&cjk).unwrap();
        assert_eq!(out.chars().count(), MAX_CHARS + 1);
    }

    #[test]
    fn truncation_does_not_split_clusters() {
        // A ZWJ family emoji straddling the cut must not leave a dangling joiner.
        let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}";
        let name = format!("{}{}{}", "a".repeat(MAX_CHARS - 2), family, "tail");
        let out = display_text(&name).unwrap();
        let kept: Vec<char> = out.trim_end_matches('…').chars().collect();
        assert_ne!(kept.last(), Some(&'\u{200D}'));
        assert!(!attaches_to_previous(name.chars().nth(kept.len()).unwrap()));

        // A base letter whose combining accent would be dropped is dropped too.
        let name = format!("{}e\u{301}{}", "a".repeat(MAX_CHARS - 1), "z".repeat(10));
        let out = display_text(&name).unwrap();
        assert_eq!(out, format!("{}…", "a".repeat(MAX_CHARS - 1)));

        // Never keep half a flag.
        let name = format!(
            "{}{}",
            "a".repeat(MAX_CHARS - 1),
            "\u{1F1E8}\u{1F1F3}".repeat(5)
        );
        let out = display_text(&name).unwrap();
        let ri = out.chars().filter(|c| is_regional_indicator(*c)).count();
        assert_eq!(ri % 2, 0);
    }

    #[test]
    fn short_name_font_is_bounded_by_height() {
        let f = initial_font_size(1920.0, 1080.0, "mac");
        assert!((f - 1080.0 * 0.12).abs() < 1e-9);
        assert!(initial_font_size(7680.0, 4320.0, "mac") <= MAX_FONT);
    }

    #[test]
    fn long_name_font_shrinks_to_fit_width() {
        let text = "very-long-computer-name-from-the-lab-floor-three";
        let f = initial_font_size(1440.0, 900.0, text);
        let est_w = estimated_ems(text) * f;
        assert!(est_w <= max_text_width(1440.0, f) + 1e-6);
        assert!(f >= MIN_FONT);
    }

    #[test]
    fn wide_glyphs_count_as_full_em() {
        assert!(estimated_ems("漫键") > estimated_ems("ab"));
        assert_eq!(estimated_ems("e\u{301}"), estimated_ems("e"));
    }

    #[test]
    fn fit_font_shrinks_only_when_too_wide() {
        assert_eq!(fit_font_size(100.0, 500.0, 1920.0), 100.0);
        let f = fit_font_size(100.0, 3000.0, 1920.0);
        assert!((MIN_FONT..100.0).contains(&f));
        assert!(3000.0 * f / 100.0 <= max_text_width(1920.0, f));
        assert_eq!(fit_font_size(100.0, 1e9, 1920.0), MIN_FONT);
    }

    #[test]
    fn panel_never_exceeds_screen() {
        let (w, h) = panel_size(5000.0, 120.0, 100.0, 1920.0);
        assert!(w <= 1920.0 * MAX_PANEL_WIDTH + 1.0);
        assert!(h > 120.0);
        let (w, _) = panel_size(300.0, 120.0, 100.0, 1920.0);
        assert_eq!(w, 300.0 + 2.0 * pad_x(100.0));
    }

    #[test]
    fn corner_radius_is_clamped() {
        assert_eq!(corner_radius(10.0), 8.0);
        assert_eq!(corner_radius(1000.0), 40.0);
    }
}

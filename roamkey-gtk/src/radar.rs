//! Discovery animation for the host screen: a faint dot grid with rings
//! that spread outwards from an anchor widget (the host's own tile).
//!
//! Everything is drawn in `snapshot`, so the widget needs no images and
//! can be pinned to one frame (`set_frozen_phase`) for deterministic
//! screenshots.

use std::cell::{Cell, RefCell};

use gtk::{gdk, glib, graphene, gsk, prelude::*, subclass::prelude::*};

/// Seconds for one ring to travel from the anchor to the edge.
const PERIOD_SECS: f64 = 2.4;
/// Rings visible at the same time, evenly spaced in phase.
const RINGS: usize = 3;
/// Distance between the dots of the background grid.
const DOT_SPACING: f32 = 22.0;
const DOT_SIZE: f32 = 2.0;

/// Radius and opacity of ring `index` at animation `phase` (0..1).
/// `start` is where rings are born (just outside the anchor), `end`
/// where they have faded out completely.
pub fn ring_geometry(phase: f64, index: usize, start: f32, end: f32) -> (f32, f32) {
    let t = (phase + index as f64 / RINGS as f64).rem_euclid(1.0) as f32;
    let radius = start + (end - start) * t;
    // Fade in quickly, then out linearly.
    let alpha = (t / 0.08).min(1.0) * (1.0 - t);
    (radius, alpha)
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Radar {
        pub anchor: glib::WeakRef<gtk::Widget>,
        pub running: Cell<bool>,
        pub frozen_phase: Cell<Option<f64>>,
        pub tick: RefCell<Option<gtk::TickCallbackId>>,
        pub phase: Cell<f64>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Radar {
        const NAME: &'static str = "RoamKeyRadar";
        type Type = super::Radar;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("radar");
        }
    }

    impl ObjectImpl for Radar {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();
            obj.set_hexpand(true);
            obj.set_vexpand(true);
            obj.set_can_target(false);
        }

        fn dispose(&self) {
            if let Some(id) = self.tick.take() {
                id.remove();
            }
        }
    }

    impl WidgetImpl for Radar {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let obj = self.obj();
            let (w, h) = (obj.width() as f32, obj.height() as f32);
            if w <= 0.0 || h <= 0.0 {
                return;
            }
            #[allow(deprecated)]
            let fg = obj.style_context().color();

            // Background dot grid, centred so it looks the same at any size.
            let dot = gdk::RGBA::new(fg.red(), fg.green(), fg.blue(), fg.alpha() * 0.16);
            let x0 = (w % DOT_SPACING) / 2.0;
            let y0 = (h % DOT_SPACING) / 2.0;
            let mut y = y0;
            while y < h {
                let mut x = x0;
                while x < w {
                    snapshot.append_color(
                        &dot,
                        &graphene::Rect::new(
                            x - DOT_SIZE / 2.0,
                            y - DOT_SIZE / 2.0,
                            DOT_SIZE,
                            DOT_SIZE,
                        ),
                    );
                    x += DOT_SPACING;
                }
                y += DOT_SPACING;
            }

            if !self.running.get() {
                return;
            }
            let phase = self.frozen_phase.get().unwrap_or(self.phase.get());
            let Some(anchor) = self.anchor.upgrade() else {
                return;
            };
            let Some(bounds) = anchor.compute_bounds(&*obj) else {
                return;
            };
            let cx = bounds.x() + bounds.width() / 2.0;
            let cy = bounds.y() + bounds.height() / 2.0;
            let start = bounds.width().max(bounds.height()) / 2.0 * 0.8;
            // Far enough to reach the corners of the canvas.
            let end = (cx.max(w - cx).powi(2) + cy.max(h - cy).powi(2)).sqrt() * 0.85;
            for i in 0..RINGS {
                let (r, alpha) = ring_geometry(phase, i, start, end);
                if alpha <= 0.0 {
                    continue;
                }
                let circle = gsk::RoundedRect::from_rect(
                    graphene::Rect::new(cx - r, cy - r, r * 2.0, r * 2.0),
                    r,
                );
                let fill = gdk::RGBA::new(fg.red(), fg.green(), fg.blue(), 0.06 * alpha);
                snapshot.push_rounded_clip(&circle);
                snapshot.append_color(&fill, circle.bounds());
                snapshot.pop();
                let edge = gdk::RGBA::new(fg.red(), fg.green(), fg.blue(), 0.55 * alpha);
                snapshot.append_border(&circle, &[3.0; 4], &[edge; 4]);
            }
        }
    }
}

glib::wrapper! {
    pub struct Radar(ObjectSubclass<imp::Radar>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for Radar {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl Radar {
    /// Rings are centred on `anchor`, which must share an ancestor with
    /// the radar (typically an overlay child above it).
    pub fn set_anchor(&self, anchor: &impl IsA<gtk::Widget>) {
        self.imp().anchor.set(Some(anchor.as_ref()));
        self.queue_draw();
    }

    /// Start or stop the ring animation. The dot grid is always drawn.
    pub fn set_running(&self, running: bool) {
        let imp = self.imp();
        if imp.running.replace(running) == running {
            return;
        }
        if running {
            let id = self.add_tick_callback(|radar, clock| {
                let secs = clock.frame_time() as f64 / 1_000_000.0;
                radar.imp().phase.set((secs / PERIOD_SECS).rem_euclid(1.0));
                radar.queue_draw();
                glib::ControlFlow::Continue
            });
            imp.tick.replace(Some(id));
        } else if let Some(id) = imp.tick.take() {
            id.remove();
        }
        self.queue_draw();
    }

    /// While running, draw the rings at a fixed phase (0..1) regardless
    /// of the clock, for screenshots. `None` returns to the live animation.
    pub fn set_frozen_phase(&self, phase: Option<f64>) {
        self.imp()
            .frozen_phase
            .set(phase.map(|p| p.rem_euclid(1.0)));
        self.queue_draw();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rings_grow_and_fade() {
        let (r0, a0) = ring_geometry(0.0, 0, 50.0, 250.0);
        let (r1, a1) = ring_geometry(0.5, 0, 50.0, 250.0);
        assert_eq!(r0, 50.0);
        assert_eq!(a0, 0.0, "a ring is invisible at birth");
        assert_eq!(r1, 150.0);
        assert!(a1 > 0.0 && a1 < 1.0);
        let (r2, a2) = ring_geometry(0.99, 0, 50.0, 250.0);
        assert!(r2 > r1 && a2 < a1);
    }

    #[test]
    fn rings_are_evenly_spaced() {
        let radii: Vec<f32> = (0..RINGS)
            .map(|i| ring_geometry(0.1, i, 0.0, 300.0).0)
            .collect();
        for pair in radii.windows(2) {
            assert!((pair[1] - pair[0] - 100.0).abs() < 0.01, "{radii:?}");
        }
    }

    #[test]
    fn phase_wraps() {
        assert_eq!(
            ring_geometry(1.25, 0, 0.0, 100.0),
            ring_geometry(0.25, 0, 0.0, 100.0)
        );
    }
}

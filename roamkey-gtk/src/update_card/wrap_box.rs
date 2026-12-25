//! A row of buttons that goes on in the next line when there is no room, as
//! translations can be long and the window cannot grow. (`AdwWrapBox` needs
//! libadwaita 1.7.) The lines end at the end of the box.

use std::{cell::Cell, ops::Range};

use gtk::{glib, prelude::*, subclass::prelude::*};

const GAP: i32 = 8;

/// Which children go into which line.
pub fn lines(widths: &[i32], available: i32) -> Vec<Range<usize>> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut used = 0;
    for (i, width) in widths.iter().enumerate() {
        if i > start && used + GAP + width > available {
            lines.push(start..i);
            start = i;
            used = 0;
        }
        used += width + if i > start { GAP } else { 0 };
    }
    if start < widths.len() {
        lines.push(start..widths.len());
    }
    lines
}

/// Width or height of things next to each other.
fn joined(sizes: impl Iterator<Item = i32>) -> i32 {
    sizes.reduce(|a, b| a + GAP + b).unwrap_or(0)
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct WrapBox {
        pub wrap: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for WrapBox {
        const NAME: &'static str = "RoamKeyWrapBox";
        type Type = super::WrapBox;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for WrapBox {
        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for WrapBox {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            let children = self.shown();
            let widths = Self::widths(&children);
            let natural = joined(widths.iter().copied());
            if orientation == gtk::Orientation::Horizontal {
                let min = if self.wrap.get() {
                    widths.iter().copied().max().unwrap_or(0)
                } else {
                    natural
                };
                return (min, natural, -1, -1);
            }
            let available = if for_size < 0 { natural } else { for_size };
            let height = joined(
                lines(&widths, available)
                    .into_iter()
                    .map(|line| Self::height(&children[line])),
            );
            (height, height, -1, -1)
        }

        fn size_allocate(&self, width: i32, _height: i32, _baseline: i32) {
            let children = self.shown();
            let widths = Self::widths(&children);
            let rtl = self.obj().direction() == gtk::TextDirection::Rtl;
            let mut y = 0;
            for line in lines(&widths, width) {
                let height = Self::height(&children[line.clone()]);
                let mut x = width - joined(widths[line.clone()].iter().copied());
                for i in line {
                    let w = widths[i].min(width);
                    let left = if rtl { width - x - w } else { x };
                    let place = gtk::Allocation::new(left, y, w, height);
                    children[i].size_allocate(&place, -1);
                    x += w + GAP;
                }
                y += height + GAP;
            }
        }
    }

    impl WrapBox {
        fn shown(&self) -> Vec<gtk::Widget> {
            std::iter::successors(self.obj().first_child(), |c| c.next_sibling())
                .filter(|c| c.should_layout())
                .collect()
        }

        fn widths(children: &[gtk::Widget]) -> Vec<i32> {
            let natural = |c: &gtk::Widget| c.measure(gtk::Orientation::Horizontal, -1).1;
            children.iter().map(natural).collect()
        }

        fn height(children: &[gtk::Widget]) -> i32 {
            let natural = |c: &gtk::Widget| c.measure(gtk::Orientation::Vertical, -1).1;
            children.iter().map(natural).max().unwrap_or(0)
        }
    }
}

glib::wrapper! {
    pub struct WrapBox(ObjectSubclass<imp::WrapBox>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for WrapBox {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl WrapBox {
    pub fn append(&self, child: &impl IsA<gtk::Widget>) {
        child.set_parent(self);
    }

    /// Whether the children may take several lines.
    pub fn set_wrap(&self, wrap: bool) {
        if self.imp().wrap.replace(wrap) != wrap {
            self.queue_resize();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::lines;

    /// The lines as (first, end) pairs.
    fn split(widths: &[i32], width: i32) -> Vec<(usize, usize)> {
        lines(widths, width)
            .into_iter()
            .map(|line| (line.start, line.end))
            .collect()
    }

    #[test]
    fn children_go_on_in_the_next_line() {
        assert_eq!(split(&[], 100), []);
        assert_eq!(split(&[40, 40], 100), [(0, 2)]);
        // The gap counts too.
        assert_eq!(split(&[40, 40], 88), [(0, 2)]);
        assert_eq!(split(&[40, 40], 87), [(0, 1), (1, 2)]);
        assert_eq!(split(&[40, 40, 40], 100), [(0, 2), (2, 3)]);
        // Too wide for any line: still one of its own.
        assert_eq!(split(&[200, 40], 100), [(0, 1), (1, 2)]);
    }
}

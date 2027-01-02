//! Trigger geometry for surfaces that open from the control that invoked them.

use gpui::{Bounds, Div, IntoElement, Pixels, Window, div, prelude::*};
use std::{cell::Cell, rc::Rc};

/// Painted window bounds of a trigger, shared with the surface it opens.
///
/// Wrap the trigger with [`AnchorBounds::track`] on every render. Geometry is
/// measured from the real layout, so hosts never supply offsets by hand.
#[derive(Clone, Default)]
pub struct AnchorBounds(Rc<Measured>);

#[derive(Default)]
struct Measured {
    bounds: Cell<Option<Bounds<Pixels>>>,
    live: Cell<bool>,
}

impl AnchorBounds {
    /// Bounds from the most recent layout, or `None` before the first one.
    pub fn get(&self) -> Option<Bounds<Pixels>> {
        self.0.bounds.get()
    }

    /// Whether a surface currently depends on this geometry. While live, a
    /// trigger that moves requests one more frame so the surface follows it.
    pub fn set_live(&self, live: bool) {
        self.0.live.set(live);
    }

    /// Wrap `trigger` in a container that records its bounds.
    pub fn track(&self, trigger: impl IntoElement) -> Div {
        let measured = self.0.clone();
        div()
            .on_children_prepainted(move |children, window, _| {
                let bounds = children.first().copied();
                if measured.bounds.replace(bounds) != bounds && measured.live.get() {
                    refresh_next_frame(window);
                }
            })
            .child(trigger)
    }
}

/// Repaint once after layout reported geometry the current frame did not have.
pub(crate) fn refresh_next_frame(window: &Window) {
    window.on_next_frame(|window, _| window.refresh());
}

//! Overflow-safe scrollable regions and stable scroll-position preservation.

use gpui::{
    Div, ElementId, InteractiveElement, Pixels, Point, ScrollHandle, Stateful,
    StatefulInteractiveElement, Styled, div, point, px,
};

/// Axes along which a [`scroll_area`] may scroll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollAxis {
    /// Vertical scrolling only.
    Vertical,
    /// Horizontal scrolling only.
    Horizontal,
    /// Both vertical and horizontal scrolling.
    Both,
}

/// Overflow-safe tracked scrollable region (`min_w(0)`, `min_h(0)`, `track_scroll`).
pub fn scroll_area(
    id: impl Into<ElementId>,
    axis: ScrollAxis,
    handle: &ScrollHandle,
) -> Stateful<Div> {
    let base = div()
        .id(id)
        .min_w(px(0.))
        .min_h(px(0.))
        .track_scroll(handle);
    match axis {
        ScrollAxis::Vertical => base.overflow_y_scroll(),
        ScrollAxis::Horizontal => base.overflow_x_scroll(),
        ScrollAxis::Both => base.overflow_scroll(),
    }
}

/// Captured logical scroll offset for preserving reading/work position across
/// surface rearrangements or content updates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrollPosition {
    offset: Point<Pixels>,
}

impl ScrollPosition {
    /// Capture the current offset from `handle`.
    pub fn capture(handle: &ScrollHandle) -> Self {
        Self {
            offset: handle.offset(),
        }
    }

    /// Construct from an explicit logical offset.
    pub const fn new(offset: Point<Pixels>) -> Self {
        Self { offset }
    }

    /// Stored logical offset.
    pub const fn offset(self) -> Point<Pixels> {
        self.offset
    }

    /// Restore the captured offset onto `handle`.
    pub fn restore(self, handle: &ScrollHandle) {
        handle.set_offset(self.offset);
    }
}

/// Apply a positive logical scroll distance (`y_from_top >= 0`) to a [`ScrollHandle`].
pub fn scroll_to_y(handle: &ScrollHandle, y_from_top: Pixels) {
    let current = handle.offset();
    let y = f32::from(y_from_top).max(0.);
    handle.set_offset(point(current.x, px(-y)));
}

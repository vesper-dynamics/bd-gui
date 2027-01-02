//! Overflow-safe scrollable regions and stable scroll-position preservation.

use gpui::{
    Div, ElementId, InteractiveElement, Pixels, Point, ScrollHandle, Stateful,
    StatefulInteractiveElement, Styled, div, point, px,
};

pub use gpui::{ScrollHandle as NativeScrollHandle, ScrollStrategy, UniformListScrollHandle};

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

/// Compute a normalized scroll progress fraction in `0.0..=1.0`, safely handling zero/NaN extents.
pub fn scroll_fraction(offset: f32, max_offset: f32) -> f32 {
    if !offset.is_finite() || !max_offset.is_finite() || max_offset <= 0. {
        return 0.;
    }
    (offset / max_offset).clamp(0., 1.)
}

/// Clamp a logical scroll offset to `0.0..=max_offset` (or `0.0` if non-finite/non-positive).
pub fn clamp_scroll_offset(offset: Pixels, max_offset: Pixels) -> Pixels {
    let off = f32::from(offset);
    let max = f32::from(max_offset);
    if !off.is_finite() || !max.is_finite() || max <= 0. {
        return px(0.);
    }
    px(off.clamp(0., max))
}

/// Apply a positive logical scroll distance (`y_from_top >= 0`) to a [`ScrollHandle`].
pub fn scroll_to_y(handle: &ScrollHandle, y_from_top: Pixels) {
    let current = handle.offset();
    let y = f32::from(y_from_top).max(0.);
    handle.set_offset(point(current.x, px(-y)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scroll_fraction_and_clamping_are_safe() {
        assert_eq!(scroll_fraction(0., 400.), 0.);
        assert_eq!(scroll_fraction(200., 400.), 0.5);
        assert_eq!(scroll_fraction(600., 400.), 1.);
        assert_eq!(scroll_fraction(f32::NAN, 400.), 0.);
        assert_eq!(scroll_fraction(50., 0.), 0.);

        assert_eq!(clamp_scroll_offset(px(-10.), px(200.)), px(0.));
        assert_eq!(clamp_scroll_offset(px(120.), px(200.)), px(120.));
        assert_eq!(clamp_scroll_offset(px(350.), px(200.)), px(200.));
    }
}

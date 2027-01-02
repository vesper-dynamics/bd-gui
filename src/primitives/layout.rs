//! Adaptable layout regions, overflow-safe containers, alignment, and sizing math.
//!
//! Ordinary flexbox styling uses `bd_gui::primitives::ui::div` directly; this module
//! provides overflow-safe flex regions and pure responsive sizing helpers without
//! prescribing any particular application layout.

use gpui::{Div, Pixels, Styled, div, px};

/// Responsive logical width tier for adapting regions without hard-coding screen sizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeClass {
    /// Narrow windows or sidebars (`< 640px`).
    Compact,
    /// Standard single-column or split workspaces (`640px..1024px`).
    Medium,
    /// Wide workspaces that can comfortably hold auxiliary regions (`>= 1024px`).
    Expanded,
}

impl SizeClass {
    /// Classify a logical width in pixels into a [`SizeClass`].
    pub fn from_width(width: f32) -> Self {
        if !width.is_finite() || width < 640. {
            Self::Compact
        } else if width < 1024. {
            Self::Medium
        } else {
            Self::Expanded
        }
    }

    /// Human-readable label for diagnostics and reference catalogues.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Medium => "Medium",
            Self::Expanded => "Expanded",
        }
    }
}

/// Growing, overflow-safe flex column (`flex_1`, `min_w(0)`, `min_h(0)`).
/// Prevents long content from breaking sibling layout or disabling inner scrolling.
pub fn region() -> Div {
    div().flex().flex_col().flex_1().min_w(px(0.)).min_h(px(0.))
}

/// Apply clipping and zero-minimum flexbox bounds so content stays inside its container.
pub fn clipped(container: Div) -> Div {
    container.overflow_hidden().min_w(px(0.)).min_h(px(0.))
}

/// Vertical stack with an explicit logical gap.
pub fn stack(gap: Pixels) -> Div {
    div().flex().flex_col().gap(gap)
}

/// Horizontal cluster aligned on the cross axis with an explicit logical gap.
pub fn cluster(gap: Pixels) -> Div {
    div().flex().items_center().gap(gap)
}

/// Flexible spacer that pushes adjacent flex items apart.
pub fn spacer() -> Div {
    div().flex_1().min_w(px(0.)).min_h(px(0.))
}

/// Centered flex container along both axes.
pub fn center() -> Div {
    div().flex().items_center().justify_center()
}

/// Clamp a desired logical extent to `[min, max]` and available space, safely handling NaN.
pub fn clamp_extent(available: f32, desired: f32, min: f32, max: f32) -> f32 {
    if !available.is_finite() || available <= 0. {
        return 0.;
    }
    let min = if min.is_finite() { min.max(0.) } else { 0. };
    let max = if max.is_finite() {
        max.max(min)
    } else {
        available
    };
    let upper = max.min(available);
    let lower = min.min(upper);
    let desired = if desired.is_finite() { desired } else { lower };
    desired.clamp(lower, upper)
}

/// Divide `available` logical space between a primary and secondary region by `ratio` (`0..=1`),
/// respecting `primary_min` and collapsing the secondary region to `0` if both minimums do not fit.
pub fn split_proportion(
    available: f32,
    primary_min: f32,
    secondary_min: f32,
    ratio: f32,
) -> (f32, f32) {
    if !available.is_finite() || available <= 0. {
        return (0., 0.);
    }
    let p_min = if primary_min.is_finite() {
        primary_min.max(0.)
    } else {
        0.
    };
    let s_min = if secondary_min.is_finite() {
        secondary_min.max(0.)
    } else {
        0.
    };
    if available < p_min + s_min {
        return (available, 0.);
    }
    let ratio = if ratio.is_finite() {
        ratio.clamp(0., 1.)
    } else {
        0.5
    };
    let primary = (available * ratio).clamp(p_min, (available - s_min).max(p_min));
    (primary, (available - primary).max(0.))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_class_and_proportion_handle_boundaries_and_nan() {
        assert_eq!(SizeClass::from_width(480.), SizeClass::Compact);
        assert_eq!(SizeClass::from_width(800.), SizeClass::Medium);
        assert_eq!(SizeClass::from_width(1280.), SizeClass::Expanded);
        assert_eq!(SizeClass::from_width(f32::NAN), SizeClass::Compact);

        assert_eq!(clamp_extent(500., 300., 100., 400.), 300.);
        assert_eq!(clamp_extent(250., 300., 100., 400.), 250.);
        assert_eq!(clamp_extent(f32::NAN, 300., 100., 400.), 0.);

        let (p, s) = split_proportion(1000., 320., 240., 0.7);
        assert!((p - 700.).abs() < 0.01 && (s - 300.).abs() < 0.01);
        assert_eq!(split_proportion(500., 320., 240., 0.5), (500., 0.));
    }
}

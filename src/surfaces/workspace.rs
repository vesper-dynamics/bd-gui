//! Continuous dual-region and split work surface.
//!
//! Combines a collapsible leading sidebar, a primary work sheet (with optional
//! smooth horizontal/vertical split view), and a collapsible trailing inspector.
//! Primary views, selection, scroll handles, and keyboard focus remain intact
//! while regions expand, contract, or reverse mid-flight.

use crate::{
    appearance::{BorderRole, SurfaceRole, apply_surface, border_style},
    motion::{MotionKind, MotionPolicy, MotionValue, request_frame_if_moving},
    primitives::layout::split_proportion,
    surfaces::chrome::SIDEBAR_RAIL_WIDTH,
};
use gpui::{Div, IntoElement, Window, div, prelude::*, px};
use std::time::Instant;

/// Axis along which a [`SplitWorkspace`] divides its primary sheet when split view is active.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SplitAxis {
    /// Side-by-side primary and secondary panes.
    #[default]
    Horizontal,
    /// Top-and-bottom primary and secondary panes.
    Vertical,
}

/// Desired arrangement state supplied by the host on each render.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorkspaceIntent {
    /// Whether the leading sidebar is expanded.
    pub leading_open: bool,
    /// Whether the trailing inspector is expanded.
    pub trailing_open: bool,
    /// Whether the secondary split pane is visible inside the primary sheet.
    pub split_open: bool,
    /// Desired fraction (`0.2..=0.8`) of the primary sheet allocated to the first split pane.
    pub split_ratio: f32,
}

impl Default for WorkspaceIntent {
    fn default() -> Self {
        Self {
            leading_open: false,
            trailing_open: false,
            split_open: false,
            split_ratio: 0.55,
        }
    }
}

/// Continuous work surface with animated leading sidebar, optional split primary sheet,
/// and animated trailing inspector.
pub struct SplitWorkspace {
    leading_expanded: f32,
    trailing_expanded: f32,
    minimum_content: f32,
    split_axis: SplitAxis,
    leading_width: MotionValue,
    trailing_width: MotionValue,
    split_fraction: MotionValue,
}

impl SplitWorkspace {
    /// Create a workspace starting with collapsed discoverable rails and unsplit primary work.
    pub fn new(leading_expanded: f32, trailing_expanded: f32, minimum_content: f32) -> Self {
        let now = Instant::now();
        Self {
            leading_expanded: leading_expanded.max(SIDEBAR_RAIL_WIDTH),
            trailing_expanded: trailing_expanded.max(SIDEBAR_RAIL_WIDTH),
            minimum_content: minimum_content.max(180.),
            split_axis: SplitAxis::Horizontal,
            leading_width: MotionValue::new(SIDEBAR_RAIL_WIDTH, now),
            trailing_width: MotionValue::new(SIDEBAR_RAIL_WIDTH, now),
            split_fraction: MotionValue::new(0., now),
        }
    }

    /// Choose horizontal (side-by-side) or vertical (stacked) split orientation.
    pub fn with_split_axis(mut self, axis: SplitAxis) -> Self {
        self.split_axis = axis;
        self
    }

    /// Sample clamped `(leading_width, trailing_width, secondary_split_fraction)` at `now`.
    pub fn sample(
        &mut self,
        intent: WorkspaceIntent,
        available_width: f32,
        policy: MotionPolicy,
        now: Instant,
    ) -> (f32, f32, f32) {
        let avail = available_width.max(0.);
        let rail = SIDEBAR_RAIL_WIDTH.min(avail / 2.);
        let budget = (avail - self.minimum_content).max(rail * 2.);

        let mut want_l = if intent.leading_open {
            self.leading_expanded.min(budget - rail)
        } else {
            rail
        };
        let mut want_r = if intent.trailing_open {
            self.trailing_expanded.min(budget - rail)
        } else {
            rail
        };
        if want_l + want_r > budget {
            let overflow = want_l + want_r - budget;
            let shrink_r = (want_r - rail).min(overflow);
            want_r -= shrink_r;
            let rem = overflow - shrink_r;
            want_l = (want_l - rem).max(rail);
        }

        let target_split = if intent.split_open {
            1.0 - intent.split_ratio.clamp(0.2, 0.8)
        } else {
            0.0
        };

        self.leading_width
            .retarget_with(want_l.max(rail), MotionKind::Morph, policy, now);
        self.trailing_width
            .retarget_with(want_r.max(rail), MotionKind::Morph, policy, now);
        self.split_fraction
            .retarget_with(target_split, MotionKind::Morph, policy, now);

        (
            self.leading_width
                .value(now)
                .clamp(rail, self.leading_expanded),
            self.trailing_width
                .value(now)
                .clamp(rail, self.trailing_expanded),
            self.split_fraction.value(now).clamp(0., 0.8),
        )
    }

    /// Whether any workspace region is currently animating.
    pub fn moving(&self, now: Instant) -> bool {
        self.leading_width.moving(now)
            || self.trailing_width.moving(now)
            || self.split_fraction.moving(now)
    }

    /// Compose the continuous workspace: leading rail/sidebar, primary sheet (+ optional split),
    /// and trailing inspector/rail.
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        window: &mut Window,
        intent: WorkspaceIntent,
        policy: MotionPolicy,
        leading_toggle: impl IntoElement,
        leading_body: impl IntoElement,
        primary: impl IntoElement,
        secondary: Option<impl IntoElement>,
        trailing_toggle: impl IntoElement,
        trailing_body: impl IntoElement,
    ) -> Div {
        let now = Instant::now();
        let viewport = window.viewport_size();
        let (lw, rw, split_frac) = self.sample(intent, f32::from(viewport.width), policy, now);
        request_frame_if_moving(self.moving(now), window);

        let hairline = border_style(BorderRole::Hairline).color;
        let make_rail = |toggle: gpui::AnyElement| {
            div()
                .w(px(SIDEBAR_RAIL_WIDTH))
                .h_full()
                .flex_none()
                .flex()
                .flex_col()
                .items_center()
                .py_1()
                .capture_any_mouse_down(|event, window, cx| {
                    if event.button == gpui::MouseButton::Left && window.focused(cx).is_some() {
                        window.prevent_default();
                    }
                })
                .child(toggle)
        };

        let leading = apply_surface(div(), SurfaceRole::Content)
            .w(px(lw))
            .h_full()
            .flex_none()
            .flex()
            .overflow_hidden()
            .border_r_1()
            .border_color(hairline)
            .child(make_rail(leading_toggle.into_any_element()))
            .when(lw > SIDEBAR_RAIL_WIDTH + 1., |d| {
                d.child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .h_full()
                        .overflow_hidden()
                        .child(leading_body),
                )
            });

        let trailing = apply_surface(div(), SurfaceRole::Content)
            .w(px(rw))
            .h_full()
            .flex_none()
            .flex()
            .overflow_hidden()
            .border_l_1()
            .border_color(hairline)
            .when(rw > SIDEBAR_RAIL_WIDTH + 1., |d| {
                d.child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .h_full()
                        .overflow_hidden()
                        .child(trailing_body),
                )
            })
            .child(make_rail(trailing_toggle.into_any_element()));

        let center_w = (f32::from(viewport.width) - lw - rw).max(1.);
        let center_h = f32::from(viewport.height).max(1.);
        let show_secondary = secondary.is_some() && split_frac > 0.01;
        let center = if let (Some(sec), true) = (secondary, show_secondary) {
            let axis_span = match self.split_axis {
                SplitAxis::Horizontal => center_w,
                SplitAxis::Vertical => center_h,
            };
            let (p_ext, s_ext) = split_proportion(axis_span, 140., 120., 1.0 - split_frac);
            let mut container = div()
                .flex_1()
                .min_w(px(0.))
                .min_h(px(0.))
                .h_full()
                .flex()
                .overflow_hidden();
            match self.split_axis {
                SplitAxis::Horizontal => {
                    container = container
                        .child(
                            div()
                                .w(px(p_ext))
                                .h_full()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .child(primary),
                        )
                        .when(s_ext > 1., |d| {
                            d.child(
                                div()
                                    .w(px(s_ext))
                                    .h_full()
                                    .min_w(px(0.))
                                    .overflow_hidden()
                                    .border_l_1()
                                    .border_color(hairline)
                                    .child(sec),
                            )
                        });
                }
                SplitAxis::Vertical => {
                    container = container
                        .flex_col()
                        .child(
                            div()
                                .w_full()
                                .h(px(p_ext))
                                .min_h(px(0.))
                                .overflow_hidden()
                                .child(primary),
                        )
                        .when(s_ext > 1., |d| {
                            d.child(
                                div()
                                    .w_full()
                                    .h(px(s_ext))
                                    .min_h(px(0.))
                                    .overflow_hidden()
                                    .border_t_1()
                                    .border_color(hairline)
                                    .child(sec),
                            )
                        });
                }
            }
            container
        } else {
            div()
                .flex_1()
                .min_w(px(0.))
                .min_h(px(0.))
                .h_full()
                .overflow_hidden()
                .child(primary)
        };

        div()
            .size_full()
            .flex()
            .overflow_hidden()
            .child(leading)
            .child(center)
            .child(trailing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::MORPH;

    #[test]
    fn split_workspace_interrupts_reverses_and_protects_primary_width() {
        let mut ws = SplitWorkspace::new(260., 300., 360.);
        let t0 = Instant::now();
        let open_all = WorkspaceIntent {
            leading_open: true,
            trailing_open: true,
            split_open: true,
            split_ratio: 0.6,
        };
        let (l0, r0, s0) = ws.sample(open_all, 1200., MotionPolicy::standard(), t0);
        assert_eq!((l0, r0, s0), (SIDEBAR_RAIL_WIDTH, SIDEBAR_RAIL_WIDTH, 0.));

        let mid = t0 + MORPH / 2;
        let (lm, rm, sm) = ws.sample(open_all, 1200., MotionPolicy::standard(), mid);
        assert!(lm > SIDEBAR_RAIL_WIDTH && lm < 260.);
        assert!(rm > SIDEBAR_RAIL_WIDTH && rm < 300.);
        assert!(sm > 0. && sm < 0.4);

        // Interrupt and reverse cleanly from displayed geometry.
        let closed = WorkspaceIntent::default();
        let (lr, rr, sr) = ws.sample(closed, 1200., MotionPolicy::standard(), mid);
        assert_eq!((lr, rr, sr), (lm, rm, sm));

        let settled = ws.sample(closed, 1200., MotionPolicy::standard(), mid + MORPH);
        assert_eq!(settled, (SIDEBAR_RAIL_WIDTH, SIDEBAR_RAIL_WIDTH, 0.));
        assert!(!ws.moving(mid + MORPH));

        // Narrow window protects minimum_content (360px).
        let (ln, rn, _) = ws.sample(open_all, 600., MotionPolicy::immediate(), mid + MORPH);
        assert!(ln + rn <= 600. - 360. + 0.5);
    }
}

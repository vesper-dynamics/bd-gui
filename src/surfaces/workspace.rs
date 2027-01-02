//! Continuous dual-region and split work surface.
//!
//! Combines a primary work sheet (with optional smooth horizontal/vertical split view)
//! with a collapsible leading sidebar, a trailing inspector, both, or neither. Open
//! regions and the split resize by dragging or from the keyboard.
//! Primary views, selection, scroll handles, and keyboard focus remain intact
//! while regions expand, contract, or reverse mid-flight.

use crate::{
    appearance::{BorderRole, SurfaceRole, apply_surface, border_style},
    motion::{MotionKind, MotionPolicy, MotionValue, request_frame_if_moving},
    primitives::{anchor::refresh_next_frame, layout::split_proportion},
    surfaces::{chrome::SIDEBAR_RAIL_WIDTH, resize::ResizeHandle},
};
use gpui::{
    AnyElement, App, Bounds, Div, IntoElement, Pixels, Stateful, Window, canvas, div, prelude::*,
    px,
};
use std::{cell::Cell, rc::Rc, time::Instant};

/// Narrowest useful width of an open side region, in logical pixels.
const MIN_REGION_WIDTH: f32 = 160.;
/// Keyboard resize step, in logical pixels.
const KEY_STEP: f32 = 16.;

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

/// A change requested by dragging or keying a resize handle. Apply it with
/// [`SplitWorkspace::apply_resize`]; hosts may persist the values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WorkspaceResize {
    /// New width of the leading region, including its rail.
    Leading(f32),
    /// New width of the trailing region, including its rail.
    Trailing(f32),
    /// New fraction of the primary sheet given to the first split pane.
    Split(f32),
}

/// What a [`SplitWorkspace`] shows. Regions that are not supplied take no space.
pub struct WorkspaceContent {
    primary: AnyElement,
    secondary: Option<AnyElement>,
    leading: Option<(AnyElement, AnyElement)>,
    trailing: Option<(AnyElement, AnyElement)>,
}

impl WorkspaceContent {
    /// Start with just the primary work.
    pub fn new(primary: impl IntoElement) -> Self {
        Self {
            primary: primary.into_any_element(),
            secondary: None,
            leading: None,
            trailing: None,
        }
    }

    /// Second view shown beside or below the primary work while the split is open.
    pub fn secondary(mut self, view: impl IntoElement) -> Self {
        self.secondary = Some(view.into_any_element());
        self
    }

    /// Leading sidebar: a `toggle` that stays on its rail, and the `body` it reveals.
    pub fn leading(mut self, toggle: impl IntoElement, body: impl IntoElement) -> Self {
        self.leading = Some((toggle.into_any_element(), body.into_any_element()));
        self
    }

    /// Trailing inspector: a `toggle` that stays on its rail, and the `body` it reveals.
    pub fn trailing(mut self, toggle: impl IntoElement, body: impl IntoElement) -> Self {
        self.trailing = Some((toggle.into_any_element(), body.into_any_element()));
        self
    }
}

/// Continuous work surface with optional animated side regions and an optional split
/// primary sheet.
pub struct SplitWorkspace {
    leading_expanded: f32,
    trailing_expanded: f32,
    minimum_content: f32,
    split_axis: SplitAxis,
    leading_width: MotionValue,
    trailing_width: MotionValue,
    split_fraction: MotionValue,
    has_leading: bool,
    has_trailing: bool,
    /// Painted bounds of the whole workspace and of its primary sheet.
    bounds: Rc<Cell<Bounds<Pixels>>>,
    sheet: Rc<Cell<Bounds<Pixels>>>,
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
            has_leading: true,
            has_trailing: true,
            bounds: Rc::default(),
            sheet: Rc::default(),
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
        let rail_l = if self.has_leading { rail } else { 0. };
        let rail_r = if self.has_trailing { rail } else { 0. };
        let budget = (avail - self.minimum_content).max(rail_l + rail_r);

        let mut want_l = if intent.leading_open && self.has_leading {
            self.leading_expanded.min(budget - rail_r)
        } else {
            rail_l
        };
        let mut want_r = if intent.trailing_open && self.has_trailing {
            self.trailing_expanded.min(budget - rail_l)
        } else {
            rail_r
        };
        if want_l + want_r > budget {
            let overflow = want_l + want_r - budget;
            let shrink_r = (want_r - rail_r).min(overflow);
            want_r -= shrink_r;
            let rem = overflow - shrink_r;
            want_l = (want_l - rem).max(rail_l);
        }

        let target_split = if intent.split_open {
            1.0 - intent.split_ratio.clamp(0.2, 0.8)
        } else {
            0.0
        };

        self.leading_width
            .retarget_with(want_l, MotionKind::Morph, policy, now);
        self.trailing_width
            .retarget_with(want_r, MotionKind::Morph, policy, now);
        self.split_fraction
            .retarget_with(target_split, MotionKind::Morph, policy, now);

        (
            self.leading_width
                .value(now)
                .clamp(rail_l, self.leading_expanded),
            self.trailing_width
                .value(now)
                .clamp(rail_r, self.trailing_expanded),
            self.split_fraction.value(now).clamp(0., 0.8),
        )
    }

    /// Whether any workspace region is currently animating.
    pub fn moving(&self, now: Instant) -> bool {
        self.leading_width.moving(now)
            || self.trailing_width.moving(now)
            || self.split_fraction.moving(now)
    }

    /// Set which side regions exist. An absent region leaves no empty rail.
    fn set_regions(&mut self, leading: bool, trailing: bool, now: Instant) {
        if self.has_leading != leading {
            self.has_leading = leading;
            self.leading_width
                .snap(if leading { SIDEBAR_RAIL_WIDTH } else { 0. }, now);
        }
        if self.has_trailing != trailing {
            self.has_trailing = trailing;
            self.trailing_width
                .snap(if trailing { SIDEBAR_RAIL_WIDTH } else { 0. }, now);
        }
    }

    /// Apply a resize without animation so the edge follows the pointer. Side regions
    /// keep a useful width and never take the primary sheet's minimum.
    pub fn apply_resize(
        &mut self,
        resize: WorkspaceResize,
        intent: &mut WorkspaceIntent,
        now: Instant,
    ) {
        let available = f32::from(self.bounds.get().size.width);
        let limit = |other: f32| (available - self.minimum_content - other).max(MIN_REGION_WIDTH);
        match resize {
            WorkspaceResize::Leading(width) if width.is_finite() => {
                let most = limit(self.trailing_width.target());
                self.leading_expanded = width.clamp(MIN_REGION_WIDTH, most);
                self.leading_width.snap(self.leading_expanded, now);
            }
            WorkspaceResize::Trailing(width) if width.is_finite() => {
                let most = limit(self.leading_width.target());
                self.trailing_expanded = width.clamp(MIN_REGION_WIDTH, most);
                self.trailing_width.snap(self.trailing_expanded, now);
            }
            WorkspaceResize::Split(ratio) if ratio.is_finite() => {
                intent.split_ratio = ratio.clamp(0.2, 0.8);
                self.split_fraction.snap(1. - intent.split_ratio, now);
            }
            _ => {}
        }
    }

    /// Compose the workspace from `content`. `on_resize` receives handle movements for
    /// the host to pass to [`SplitWorkspace::apply_resize`].
    pub fn render(
        &mut self,
        window: &mut Window,
        intent: WorkspaceIntent,
        policy: MotionPolicy,
        content: WorkspaceContent,
        on_resize: impl Fn(WorkspaceResize, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        let now = Instant::now();
        let on_resize: OnResize = Rc::new(on_resize);
        self.set_regions(content.leading.is_some(), content.trailing.is_some(), now);
        // Measured, so a workspace may sit inside any container; the window stands in
        // until the first layout.
        let measured = f32::from(self.bounds.get().size.width);
        let available = if measured > 0. {
            measured
        } else {
            f32::from(window.viewport_size().width)
        };
        let (lw, rw, split) = self.sample(intent, available, policy, now);
        request_frame_if_moving(self.moving(now), window);

        let leading = content
            .leading
            .map(|region| self.side(Side::Leading, lw, intent.leading_open, region, &on_resize));
        let trailing = content
            .trailing
            .map(|region| self.side(Side::Trailing, rw, intent.trailing_open, region, &on_resize));
        let center = self.center(
            (available - lw - rw).max(1.),
            split,
            intent.split_open,
            content.primary,
            content.secondary,
            &on_resize,
        );

        div()
            // Distinct per workspace, so several can share a window.
            .id(("split-workspace", Rc::as_ptr(&self.bounds) as usize))
            .relative()
            .size_full()
            .flex()
            .overflow_hidden()
            .child(measure(&self.bounds))
            .children(leading)
            .child(center)
            .children(trailing)
    }

    fn side(
        &self,
        side: Side,
        width: f32,
        open: bool,
        (toggle, body): (AnyElement, AnyElement),
        on_resize: &OnResize,
    ) -> Div {
        let rail = div()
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
            .child(toggle);
        let body = (width > SIDEBAR_RAIL_WIDTH + 1.).then(|| {
            div()
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .overflow_hidden()
                .child(body)
        });
        let handle = open.then(|| self.side_handle(side, width, on_resize.clone()));
        let region = apply_surface(div(), SurfaceRole::Content)
            .w(px(width))
            .h_full()
            .flex_none()
            .flex()
            .overflow_hidden()
            .border_color(border_style(BorderRole::Hairline).color);
        match side {
            Side::Leading => region
                .border_r_1()
                .child(rail)
                .children(body)
                .children(handle),
            Side::Trailing => region
                .border_l_1()
                .children(handle)
                .children(body)
                .child(rail),
        }
    }

    fn side_handle(&self, side: Side, width: f32, on_resize: OnResize) -> ResizeHandle {
        let bounds = self.bounds.clone();
        let (id, label, toward) = match side {
            Side::Leading => ("workspace-resize-leading", "Resize sidebar", 1.),
            Side::Trailing => ("workspace-resize-trailing", "Resize inspector", -1.),
        };
        ResizeHandle::new(
            id,
            label,
            SplitAxis::Horizontal,
            width,
            KEY_STEP * toward,
            move |position| {
                let b = bounds.get();
                f32::from(match side {
                    Side::Leading => position.x - b.left(),
                    Side::Trailing => b.right() - position.x,
                })
            },
            move |width, window, cx| {
                let resize = match side {
                    Side::Leading => WorkspaceResize::Leading(width),
                    Side::Trailing => WorkspaceResize::Trailing(width),
                };
                on_resize(resize, window, cx);
            },
        )
    }

    fn center(
        &self,
        width: f32,
        split: f32,
        open: bool,
        primary: AnyElement,
        secondary: Option<AnyElement>,
        on_resize: &OnResize,
    ) -> Div {
        let sheet = div()
            .relative()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .h_full()
            .flex()
            .overflow_hidden()
            .child(measure(&self.sheet));
        let Some(secondary) = secondary.filter(|_| split > 0.01) else {
            return sheet.child(pane().size_full().child(primary));
        };

        let (axis, measured) = (self.split_axis, self.sheet.clone());
        let handle = open.then(|| {
            let on_resize = on_resize.clone();
            ResizeHandle::new(
                "workspace-resize-split",
                "Resize split",
                axis,
                1. - split,
                0.02,
                move |position| {
                    let b = measured.get();
                    match axis {
                        SplitAxis::Horizontal => (position.x - b.left()) / b.size.width.max(px(1.)),
                        SplitAxis::Vertical => (position.y - b.top()) / b.size.height.max(px(1.)),
                    }
                },
                move |ratio, window, cx| {
                    on_resize(WorkspaceResize::Split(ratio), window, cx);
                },
            )
        });
        let hairline = border_style(BorderRole::Hairline).color;
        match axis {
            SplitAxis::Horizontal => {
                let (first, second) = split_proportion(width, 140., 120., 1. - split);
                sheet
                    .child(pane().w(px(first)).h_full().child(primary))
                    .child(
                        pane()
                            .w(px(second))
                            .h_full()
                            .flex()
                            .border_l_1()
                            .border_color(hairline)
                            .children(handle)
                            .child(pane().flex_1().h_full().child(secondary)),
                    )
            }
            SplitAxis::Vertical => {
                let height = f32::from(self.sheet.get().size.height).max(1.);
                let (first, second) = split_proportion(height, 140., 120., 1. - split);
                sheet
                    .flex_col()
                    .child(pane().w_full().h(px(first)).child(primary))
                    .child(
                        pane()
                            .w_full()
                            .h(px(second))
                            .flex()
                            .flex_col()
                            .border_t_1()
                            .border_color(hairline)
                            .children(handle)
                            .child(pane().w_full().flex_1().child(secondary)),
                    )
            }
        }
    }
}

type OnResize = Rc<dyn Fn(WorkspaceResize, &mut Window, &mut App)>;

#[derive(Clone, Copy)]
enum Side {
    Leading,
    Trailing,
}

fn pane() -> Div {
    div().min_w(px(0.)).min_h(px(0.)).overflow_hidden()
}

/// Record the parent's painted bounds, repainting once when they change.
fn measure(into: &Rc<Cell<Bounds<Pixels>>>) -> impl IntoElement {
    let into = into.clone();
    canvas(
        move |bounds, window, _| {
            if into.replace(bounds) != bounds {
                refresh_next_frame(window);
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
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

    #[test]
    fn absent_regions_take_no_space_and_resizing_follows_without_lag() {
        let mut ws = SplitWorkspace::new(260., 300., 360.);
        let t = Instant::now();
        let mut intent = WorkspaceIntent {
            leading_open: true,
            trailing_open: true,
            ..WorkspaceIntent::default()
        };
        ws.set_regions(true, false, t);
        let (l, r, _) = ws.sample(intent, 1200., MotionPolicy::immediate(), t);
        assert_eq!((l, r), (260., 0.));

        ws.bounds.set(Bounds {
            origin: gpui::point(px(0.), px(0.)),
            size: gpui::size(px(1200.), px(700.)),
        });
        ws.apply_resize(WorkspaceResize::Leading(420.), &mut intent, t);
        let (l, _, _) = ws.sample(intent, 1200., MotionPolicy::standard(), t);
        assert_eq!(l, 420.);
        assert!(!ws.moving(t));

        // Neither a useful region nor the primary sheet's minimum is given away.
        ws.apply_resize(WorkspaceResize::Leading(2000.), &mut intent, t);
        assert_eq!(
            ws.sample(intent, 1200., MotionPolicy::standard(), t).0,
            840.
        );
        ws.apply_resize(WorkspaceResize::Leading(10.), &mut intent, t);
        assert_eq!(
            ws.sample(intent, 1200., MotionPolicy::standard(), t).0,
            MIN_REGION_WIDTH
        );
        ws.apply_resize(WorkspaceResize::Leading(f32::NAN), &mut intent, t);
        assert!(!ws.moving(t));

        intent.split_open = true;
        ws.apply_resize(WorkspaceResize::Split(0.95), &mut intent, t);
        assert_eq!(intent.split_ratio, 0.8);
    }
}

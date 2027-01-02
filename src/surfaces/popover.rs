//! In-window popovers attached to the trigger that opened them.
//!
//! The surface takes its position from the trigger's painted bounds, flips to the
//! opposite side when space runs out, stays inside the window, and grows with its
//! content. Dismissal never swallows a click meant for something else.

use crate::{
    appearance::{Elevation, Shape, Space, SurfaceRole, apply_elevation, apply_surface},
    motion::{MotionPolicy, SurfaceTransform, request_frame_if_moving},
    primitives::{anchor::AnchorBounds, focus::FocusReturn, input::is_escape},
};
use gpui::{
    Anchor, App, Bounds, Deferred, Div, FocusHandle, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, Pixels, Point, Stateful, Window, anchored, deferred, div, point, prelude::*,
    px, size,
};
use std::{rc::Rc, time::Instant};

const WINDOW_MARGIN: Pixels = px(8.);
const MIN_WIDTH: f32 = 120.;

/// Preferred side and alignment of a popover relative to its trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PopoverPlacement {
    /// Below the trigger, sharing its leading edge.
    #[default]
    BelowStart,
    /// Below the trigger, sharing its trailing edge.
    BelowEnd,
    /// Above the trigger, sharing its leading edge.
    AboveStart,
    /// Above the trigger, sharing its trailing edge.
    AboveEnd,
}

impl PopoverPlacement {
    /// `(popover corner, trigger corner, direction away from the trigger)`.
    const fn corners(self) -> (Anchor, Anchor, f32) {
        match self {
            Self::BelowStart => (Anchor::TopLeft, Anchor::BottomLeft, 1.),
            Self::BelowEnd => (Anchor::TopRight, Anchor::BottomRight, 1.),
            Self::AboveStart => (Anchor::BottomLeft, Anchor::TopLeft, -1.),
            Self::AboveEnd => (Anchor::BottomRight, Anchor::TopRight, -1.),
        }
    }
}

/// Interruptible popover with Escape and outside-click dismissal and automatic
/// [`FocusReturn`].
///
/// Render the trigger through [`AnchoredPopover::trigger`], and place the result
/// of [`AnchoredPopover::render`] anywhere in the same window.
pub struct AnchoredPopover {
    placement: PopoverPlacement,
    width: f32,
    trigger: AnchorBounds,
    pointer: Option<Point<Pixels>>,
    transform: SurfaceTransform,
    focus: FocusHandle,
    focus_return: FocusReturn,
}

impl AnchoredPopover {
    /// Create a dismissed popover of logical `width`. Height follows the content
    /// and scrolls when the window cannot hold it.
    pub fn new(placement: PopoverPlacement, width: f32, cx: &mut App) -> Self {
        let width = width.max(MIN_WIDTH);
        Self {
            placement,
            width,
            trigger: AnchorBounds::default(),
            pointer: None,
            transform: SurfaceTransform::new(nominal(width), false, Instant::now()),
            focus: cx.focus_handle(),
            focus_return: FocusReturn::default(),
        }
    }

    /// Wrap the control that opens this popover so the surface stays attached to it.
    pub fn trigger(&self, trigger: impl IntoElement) -> Div {
        self.trigger.track(trigger)
    }

    /// Whether the popover is currently open (not dismissing or hidden).
    pub fn is_open(&self) -> bool {
        self.transform.is_open()
    }

    /// Open from the tracked trigger, capturing previous focus and moving keyboard
    /// focus into the popover.
    pub fn open(&mut self, window: &mut Window, cx: &mut App) {
        let policy = MotionPolicy::from_app(cx);
        self.open_with(None, window, cx, policy, Instant::now());
    }

    /// Open at a window position, such as the pointer for a context menu.
    pub fn open_at_pointer(&mut self, position: Point<Pixels>, window: &mut Window, cx: &mut App) {
        // Opened during a press: the surface under the pointer would otherwise take
        // the keyboard back as that press finishes bubbling.
        window.prevent_default();
        let policy = MotionPolicy::from_app(cx);
        self.open_with(Some(position), window, cx, policy, Instant::now());
    }

    /// Open when closed, close when open.
    pub fn toggle(&mut self, window: &mut Window, cx: &mut App) {
        if self.is_open() {
            self.close(window, cx);
        } else {
            self.open(window, cx);
        }
    }

    fn open_with(
        &mut self,
        pointer: Option<Point<Pixels>>,
        window: &mut Window,
        cx: &mut App,
        policy: MotionPolicy,
        now: Instant,
    ) {
        if !self.transform.is_open() {
            self.focus_return = FocusReturn::capture(window, cx);
            window.focus(&self.focus, cx);
        }
        self.pointer = pointer;
        self.trigger.set_live(true);
        self.transform.reveal(nominal(self.width), policy, now);
    }

    /// Dismiss the popover and restore prior focus.
    pub fn close(&mut self, window: &mut Window, cx: &mut App) {
        if self.transform.is_open() {
            let policy = MotionPolicy::from_app(cx);
            self.transform
                .dismiss(nominal(self.width), policy, Instant::now());
            self.trigger.set_live(false);
            self.focus_return.restore(window, cx);
        }
    }

    /// Current sampled transform at `now`.
    pub fn sample(&self, now: Instant) -> crate::motion::TransformSample {
        self.transform.sample(now)
    }

    /// Render the popover while visible. Without an opening pointer position it
    /// needs a trigger wrapped by [`AnchoredPopover::trigger`].
    pub fn render(
        &self,
        window: &mut Window,
        content: impl IntoElement,
        on_dismiss: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Option<Deferred> {
        self.render_card(window, on_dismiss, |card| card.p(Space::MD).child(content))
    }

    /// Shared surface for popovers and menus; `fill` supplies padding and content.
    pub(super) fn render_card(
        &self,
        window: &mut Window,
        on_dismiss: impl Fn(&mut Window, &mut App) + 'static,
        fill: impl FnOnce(Stateful<Div>) -> Stateful<Div>,
    ) -> Option<Deferred> {
        let sample = self.transform.sample(Instant::now());
        request_frame_if_moving(sample.moving, window);
        if !sample.visible {
            return None;
        }
        let (corner, trigger_corner, away) = self.placement.corners();
        let drift = Space::XS + px(4. * (1. - sample.opacity));
        let place = anchored().snap_to_window_with_margin(WINDOW_MARGIN);
        let (place, keep_open_over) = match self.pointer {
            Some(position) => (place.anchor(Anchor::TopLeft).position(position), None),
            None => {
                let target = self.trigger.get()?;
                (
                    place
                        .anchor(corner)
                        .attach(target, trigger_corner)
                        .offset(point(px(0.), drift * away)),
                    Some(target),
                )
            }
        };

        let viewport = window.viewport_size();
        let on_escape = Rc::new(on_dismiss);
        let on_outside = on_escape.clone();
        let card = apply_surface(div(), SurfaceRole::Overlay)
            .id("anchored-popover-card")
            .track_focus(&self.focus)
            .w(px(self.width))
            .max_w((viewport.width - WINDOW_MARGIN * 2.).max(px(0.)))
            .max_h((viewport.height - WINDOW_MARGIN * 2.).max(px(0.)))
            .overflow_y_scroll()
            .rounded(Shape::lg())
            .opacity(sample.opacity)
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if is_escape(event) && !window.default_prevented() {
                    window.prevent_default();
                    cx.stop_propagation();
                    on_escape(window, cx);
                }
            })
            .when(sample.interactive, |card| {
                card.occlude()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_mouse_down_out(move |event: &MouseDownEvent, window, cx| {
                        // The trigger toggles on click; closing here would reopen it.
                        if !keep_open_over.is_some_and(|b| b.contains(&event.position)) {
                            on_outside(window, cx);
                        }
                    })
            });
        let card = apply_elevation(fill(card), Elevation::Floating);
        Some(deferred(place.child(card)).with_priority(1))
    }
}

/// Motion carries opacity and drift only; real height belongs to the content.
fn nominal(width: f32) -> Bounds<Pixels> {
    Bounds {
        origin: point(px(0.), px(0.)),
        size: size(px(width), px(1.)),
    }
}

//! In-window anchored popovers and slide-in edge sheets with interruptible motion
//! and automatic focus continuity via [`FocusReturn`].

use crate::{
    appearance::{
        BorderRole, Elevation, Shape, Space, SurfaceRole, TextRole, apply_elevation, apply_surface,
        apply_text, border_style, palette,
    },
    components::icons::{Icon, icon_button},
    motion::{MotionKind, MotionPolicy, SurfaceTransform, request_frame_if_moving},
    primitives::{
        focus::FocusReturn,
        input::is_escape,
        layout::{cluster, spacer},
    },
};
use gpui::{
    App, Bounds, Div, FocusHandle, IntoElement, KeyDownEvent, MouseButton, SharedString, Window,
    div, point, prelude::*, px, size,
};
use std::time::Instant;

/// Corner/edge anchor for an in-window [`AnchoredPopover`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PopoverAnchor {
    /// Below a top-left trigger.
    TopLeft,
    /// Below a top-right trigger.
    TopRight,
    /// Above a bottom-left trigger.
    BottomLeft,
    /// Above a bottom-right trigger.
    BottomRight,
}

/// Interruptible in-window anchored popover with Escape/outside-click dismissal
/// and automatic [`FocusReturn`].
pub struct AnchoredPopover {
    anchor: PopoverAnchor,
    width: f32,
    height: f32,
    inset_x: f32,
    inset_y: f32,
    transform: SurfaceTransform,
    focus: FocusHandle,
    focus_return: FocusReturn,
}

impl AnchoredPopover {
    /// Create a dismissed popover anchored at `anchor` with logical `(width, height)` and edge insets.
    pub fn new(
        anchor: PopoverAnchor,
        width: f32,
        height: f32,
        inset_x: f32,
        inset_y: f32,
        cx: &mut App,
    ) -> Self {
        let now = Instant::now();
        let start = Self::closed_bounds(width, height);
        Self {
            anchor,
            width: width.max(120.),
            height: height.max(60.),
            inset_x: inset_x.max(0.),
            inset_y: inset_y.max(0.),
            transform: SurfaceTransform::new(start, false, now),
            focus: cx.focus_handle(),
            focus_return: FocusReturn::default(),
        }
    }

    fn closed_bounds(width: f32, height: f32) -> Bounds<gpui::Pixels> {
        Bounds {
            origin: point(px(0.), px(0.)),
            size: size(px(width.max(120.)), px((height * 0.88).max(40.))),
        }
    }

    fn open_bounds(&self) -> Bounds<gpui::Pixels> {
        Bounds {
            origin: point(px(0.), px(0.)),
            size: size(px(self.width), px(self.height)),
        }
    }

    /// Whether the popover is currently open (not dismissing or hidden).
    pub fn is_open(&self) -> bool {
        self.transform.is_open()
    }

    /// Open the popover, capturing previous focus and moving keyboard focus into it.
    pub fn open(&mut self, window: &mut Window, cx: &mut App) {
        let policy = MotionPolicy::from_app(cx);
        self.open_at(window, cx, policy, Instant::now());
    }

    /// Deterministic open helper for tests and explicit policies.
    pub fn open_at(
        &mut self,
        window: &mut Window,
        cx: &mut App,
        policy: MotionPolicy,
        now: Instant,
    ) {
        if !self.transform.is_open() {
            self.focus_return = FocusReturn::capture(window, cx);
            window.focus(&self.focus, cx);
        }
        self.transform.reveal(self.open_bounds(), policy, now);
    }

    /// Dismiss the popover and restore prior focus.
    pub fn close(&mut self, window: &mut Window, cx: &mut App) {
        let policy = MotionPolicy::from_app(cx);
        self.close_at(window, cx, policy, Instant::now());
    }

    /// Deterministic close helper for tests and explicit policies.
    pub fn close_at(
        &mut self,
        window: &mut Window,
        cx: &mut App,
        policy: MotionPolicy,
        now: Instant,
    ) {
        if self.transform.is_open() {
            self.transform
                .dismiss(Self::closed_bounds(self.width, self.height), policy, now);
            self.focus_return.restore(window, cx);
        }
    }

    /// Current sampled transform at `now`.
    pub fn sample(&self, now: Instant) -> crate::motion::TransformSample {
        self.transform.sample(now)
    }

    /// Render the popover layer over its parent container when visible.
    pub fn render(
        &self,
        window: &mut Window,
        content: impl IntoElement,
        on_dismiss: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Option<Div> {
        let now = Instant::now();
        let sample = self.transform.sample(now);
        request_frame_if_moving(sample.moving, window);
        if !sample.visible {
            return None;
        }
        let on_esc = std::rc::Rc::new(on_dismiss);
        let on_outside = on_esc.clone();
        let slide = px(8. * (1. - sample.opacity));
        let mut card = apply_elevation(
            apply_surface(div(), SurfaceRole::Overlay)
                .id("anchored-popover-card")
                .track_focus(&self.focus)
                .w(sample.bounds.size.width)
                .max_h(sample.bounds.size.height)
                .rounded(Shape::lg())
                .p(Space::MD)
                .opacity(sample.opacity)
                .overflow_hidden()
                .occlude()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_key_down(move |ev: &KeyDownEvent, w, cx| {
                    if is_escape(ev) && !w.default_prevented() {
                        w.prevent_default();
                        cx.stop_propagation();
                        on_esc(w, cx);
                    }
                })
                .child(content),
            Elevation::Floating,
        );
        card = match self.anchor {
            PopoverAnchor::TopLeft => card
                .absolute()
                .top(px(self.inset_y) + slide)
                .left(px(self.inset_x)),
            PopoverAnchor::TopRight => card
                .absolute()
                .top(px(self.inset_y) + slide)
                .right(px(self.inset_x)),
            PopoverAnchor::BottomLeft => card
                .absolute()
                .bottom(px(self.inset_y) + slide)
                .left(px(self.inset_x)),
            PopoverAnchor::BottomRight => card
                .absolute()
                .bottom(px(self.inset_y) + slide)
                .right(px(self.inset_x)),
        };

        Some(
            div()
                .absolute()
                .inset_0()
                .when(sample.interactive, |d| {
                    d.on_mouse_down(MouseButton::Left, move |_, w, cx| on_outside(w, cx))
                })
                .child(card),
        )
    }
}

/// Edge from which a [`SideSheet`] emerges over the primary work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetEdge {
    /// Slide in from the left edge.
    Leading,
    /// Slide in from the right edge.
    Trailing,
    /// Slide up from the bottom edge.
    Bottom,
}

/// Interruptible slide-in edge sheet with subtle scrim, Escape dismissal, and [`FocusReturn`].
pub struct SideSheet {
    edge: SheetEdge,
    extent: f32,
    transform: SurfaceTransform,
    focus: FocusHandle,
    focus_return: FocusReturn,
}

impl SideSheet {
    /// Create a dismissed sheet along `edge` with target logical `extent` (width for Leading/Trailing, height for Bottom).
    pub fn new(edge: SheetEdge, extent: f32, cx: &mut App) -> Self {
        let now = Instant::now();
        let extent = extent.max(180.);
        Self {
            edge,
            extent,
            transform: SurfaceTransform::new(Self::bounds(edge, 0.), false, now),
            focus: cx.focus_handle(),
            focus_return: FocusReturn::default(),
        }
    }

    fn bounds(edge: SheetEdge, extent: f32) -> Bounds<gpui::Pixels> {
        match edge {
            SheetEdge::Leading | SheetEdge::Trailing => Bounds {
                origin: point(px(0.), px(0.)),
                size: size(px(extent.max(0.)), px(100.)),
            },
            SheetEdge::Bottom => Bounds {
                origin: point(px(0.), px(0.)),
                size: size(px(100.), px(extent.max(0.))),
            },
        }
    }

    /// Whether the sheet is currently open.
    pub fn is_open(&self) -> bool {
        self.transform.is_open()
    }

    /// Open the sheet, capturing previous focus.
    pub fn open(&mut self, window: &mut Window, cx: &mut App) {
        let policy = MotionPolicy::from_app(cx);
        self.open_at(window, cx, policy, Instant::now());
    }

    /// Deterministic open helper for tests and explicit policies.
    pub fn open_at(
        &mut self,
        window: &mut Window,
        cx: &mut App,
        policy: MotionPolicy,
        now: Instant,
    ) {
        if !self.transform.is_open() {
            self.focus_return = FocusReturn::capture(window, cx);
            window.focus(&self.focus, cx);
        }
        self.transform.morph_to(
            Self::bounds(self.edge, self.extent),
            MotionKind::Morph,
            policy,
            now,
        );
    }

    /// Dismiss the sheet and restore prior focus.
    pub fn close(&mut self, window: &mut Window, cx: &mut App) {
        let policy = MotionPolicy::from_app(cx);
        self.close_at(window, cx, policy, Instant::now());
    }

    /// Deterministic close helper for tests and explicit policies.
    pub fn close_at(
        &mut self,
        window: &mut Window,
        cx: &mut App,
        policy: MotionPolicy,
        now: Instant,
    ) {
        if self.transform.is_open() {
            self.transform
                .dismiss(Self::bounds(self.edge, 0.), policy, now);
            self.focus_return.restore(window, cx);
        }
    }

    /// Current sampled transform at `now`.
    pub fn sample(&self, now: Instant) -> crate::motion::TransformSample {
        self.transform.sample(now)
    }

    /// Render the sheet and translucent scrim over its parent container when visible.
    pub fn render(
        &self,
        window: &mut Window,
        title: impl Into<SharedString>,
        content: impl IntoElement,
        on_dismiss: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Option<Div> {
        let now = Instant::now();
        let sample = self.transform.sample(now);
        request_frame_if_moving(sample.moving, window);
        if !sample.visible {
            return None;
        }
        let cb = std::rc::Rc::new(on_dismiss);
        let cb_esc = cb.clone();
        let cb_close = cb.clone();
        let cb_scrim = cb;
        let scrim = palette().scrim.opacity(palette().scrim.a * sample.opacity);
        let hairline = border_style(BorderRole::Hairline).color;

        let header = cluster(Space::SM)
            .pb(Space::SM)
            .border_b_1()
            .border_color(hairline)
            .child(apply_text(div(), TextRole::Heading).child(title.into()))
            .child(spacer())
            .child(
                icon_button("sheet-close", Icon::Close, "Close sheet", false)
                    .on_click(move |_, w, cx| cb_close(w, cx)),
            );

        let mut panel = apply_elevation(
            apply_surface(div(), SurfaceRole::Overlay)
                .id("side-sheet-panel")
                .track_focus(&self.focus)
                .flex()
                .flex_col()
                .gap(Space::MD)
                .p(Space::LG)
                .opacity(sample.opacity)
                .overflow_hidden()
                .occlude()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_key_down(move |ev: &KeyDownEvent, w, cx| {
                    if is_escape(ev) && !w.default_prevented() {
                        w.prevent_default();
                        cx.stop_propagation();
                        cb_esc(w, cx);
                    }
                })
                .child(header)
                .child(
                    div()
                        .flex_1()
                        .min_h(px(0.))
                        .overflow_hidden()
                        .child(content),
                ),
            Elevation::Overlay,
        );

        panel = match self.edge {
            SheetEdge::Leading => panel
                .w(sample.bounds.size.width)
                .h_full()
                .border_r_1()
                .border_color(hairline),
            SheetEdge::Trailing => panel
                .w(sample.bounds.size.width)
                .h_full()
                .border_l_1()
                .border_color(hairline),
            SheetEdge::Bottom => panel
                .w_full()
                .h(sample.bounds.size.height)
                .rounded_t(Shape::lg())
                .border_t_1()
                .border_color(hairline),
        };

        let mut wrapper = div()
            .absolute()
            .inset_0()
            .bg(scrim)
            .flex()
            .when(sample.interactive, |d| {
                d.on_mouse_down(MouseButton::Left, move |_, w, cx| cb_scrim(w, cx))
            });
        wrapper = match self.edge {
            SheetEdge::Leading => wrapper.justify_start().child(panel),
            SheetEdge::Trailing => wrapper.justify_end().child(panel),
            SheetEdge::Bottom => wrapper.items_end().child(panel),
        };
        Some(wrapper)
    }
}

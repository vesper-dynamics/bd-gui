//! Coordinated 2D point, size, rectangle, and surface transformation motion
//! composed directly from [`MotionValue`].

use super::value::{MotionKind, MotionPolicy, MotionValue};
use crate::runtime::lifecycle::{set_input_bounds, set_pass_through};
use gpui::{Bounds, Pixels, Point, Size, Styled, Window, point, px, size};
use std::time::{Duration, Instant};

/// Interruptible 2D logical position built from two [`MotionValue`] channels.
#[derive(Clone, Copy, Debug)]
pub struct MotionPoint {
    x: MotionValue,
    y: MotionValue,
}

impl MotionPoint {
    /// Start settled at `origin`.
    pub fn new(origin: Point<Pixels>, now: Instant) -> Self {
        Self {
            x: MotionValue::new(f32::from(origin.x), now),
            y: MotionValue::new(f32::from(origin.y), now),
        }
    }

    /// Snap immediately to `origin`.
    pub fn snap(&mut self, origin: Point<Pixels>, now: Instant) {
        self.x.snap(f32::from(origin.x), now);
        self.y.snap(f32::from(origin.y), now);
    }

    /// Retarget toward `target` over `duration`.
    pub fn retarget(&mut self, target: Point<Pixels>, duration: Duration, now: Instant) {
        self.x.retarget(f32::from(target.x), duration, now);
        self.y.retarget(f32::from(target.y), duration, now);
    }

    /// Retarget toward `target` using a shared [`MotionKind`] and [`MotionPolicy`].
    pub fn retarget_with(
        &mut self,
        target: Point<Pixels>,
        kind: MotionKind,
        policy: MotionPolicy,
        now: Instant,
    ) {
        self.retarget(target, policy.duration(kind), now);
    }

    /// Current sampled position.
    pub fn value(&self, now: Instant) -> Point<Pixels> {
        point(px(self.x.value(now)), px(self.y.value(now)))
    }

    /// Whether either axis is still moving.
    pub fn is_moving(&self, now: Instant) -> bool {
        self.x.is_moving(now) || self.y.is_moving(now)
    }
}

/// Interruptible 2D logical extent for expansion and contraction.
#[derive(Clone, Copy, Debug)]
pub struct MotionSize {
    width: MotionValue,
    height: MotionValue,
}

impl MotionSize {
    /// Start settled at `extent`.
    pub fn new(extent: Size<Pixels>, now: Instant) -> Self {
        Self {
            width: MotionValue::new(f32::from(extent.width).max(0.), now),
            height: MotionValue::new(f32::from(extent.height).max(0.), now),
        }
    }

    /// Snap immediately to `extent`.
    pub fn snap(&mut self, extent: Size<Pixels>, now: Instant) {
        self.width.snap(f32::from(extent.width).max(0.), now);
        self.height.snap(f32::from(extent.height).max(0.), now);
    }

    /// Retarget toward `target` over `duration`.
    pub fn retarget(&mut self, target: Size<Pixels>, duration: Duration, now: Instant) {
        self.width
            .retarget(f32::from(target.width).max(0.), duration, now);
        self.height
            .retarget(f32::from(target.height).max(0.), duration, now);
    }

    /// Retarget toward `target` using a shared [`MotionKind`] and [`MotionPolicy`].
    pub fn retarget_with(
        &mut self,
        target: Size<Pixels>,
        kind: MotionKind,
        policy: MotionPolicy,
        now: Instant,
    ) {
        self.retarget(target, policy.duration(kind), now);
    }

    /// Current sampled extent (always non-negative).
    pub fn value(&self, now: Instant) -> Size<Pixels> {
        size(
            px(self.width.value(now).max(0.)),
            px(self.height.value(now).max(0.)),
        )
    }

    /// Whether either dimension is still moving.
    pub fn is_moving(&self, now: Instant) -> bool {
        self.width.is_moving(now) || self.height.is_moving(now)
    }
}

/// Interruptible logical bounds combining [`MotionPoint`] and [`MotionSize`].
#[derive(Clone, Copy, Debug)]
pub struct MotionRect {
    origin: MotionPoint,
    size: MotionSize,
}

impl MotionRect {
    /// Start settled at `bounds`.
    pub fn new(bounds: Bounds<Pixels>, now: Instant) -> Self {
        Self {
            origin: MotionPoint::new(bounds.origin, now),
            size: MotionSize::new(bounds.size, now),
        }
    }

    /// Snap immediately to `bounds`.
    pub fn snap(&mut self, bounds: Bounds<Pixels>, now: Instant) {
        self.origin.snap(bounds.origin, now);
        self.size.snap(bounds.size, now);
    }

    /// Retarget toward `bounds` over `duration`.
    pub fn retarget(&mut self, bounds: Bounds<Pixels>, duration: Duration, now: Instant) {
        self.origin.retarget(bounds.origin, duration, now);
        self.size.retarget(bounds.size, duration, now);
    }

    /// Retarget toward `bounds` using a shared [`MotionKind`] and [`MotionPolicy`].
    pub fn retarget_with(
        &mut self,
        bounds: Bounds<Pixels>,
        kind: MotionKind,
        policy: MotionPolicy,
        now: Instant,
    ) {
        self.retarget(bounds, policy.duration(kind), now);
    }

    /// Current sampled bounds.
    pub fn bounds(&self, now: Instant) -> Bounds<Pixels> {
        Bounds {
            origin: self.origin.value(now),
            size: self.size.value(now),
        }
    }

    /// Whether origin or size is still moving.
    pub fn is_moving(&self, now: Instant) -> bool {
        self.origin.is_moving(now) || self.size.is_moving(now)
    }
}

/// Single-instant sample coordinating geometry, opacity, visibility, and input eligibility.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformSample {
    /// Current logical bounds.
    pub bounds: Bounds<Pixels>,
    /// Current clamped opacity (`0.0..=1.0`).
    pub opacity: f32,
    /// Whether another frame should be requested.
    pub moving: bool,
    /// Whether anything is currently visible (`opacity > 0.005` and positive size).
    pub visible: bool,
    /// Whether the surface should accept pointer/keyboard input (false while dismissing or hidden).
    pub interactive: bool,
}

/// Coordinated geometry + opacity + interactivity controller for continuous surface transforms,
/// anchored reveals, and interruptible dismissals.
#[derive(Clone, Copy, Debug)]
pub struct SurfaceTransform {
    rect: MotionRect,
    opacity: MotionValue,
    open: bool,
}

impl SurfaceTransform {
    /// Create a settled surface transform at `bounds` with initial visibility (`open`).
    pub fn new(bounds: Bounds<Pixels>, open: bool, now: Instant) -> Self {
        Self {
            rect: MotionRect::new(bounds, now),
            opacity: MotionValue::new(if open { 1. } else { 0. }, now),
            open,
        }
    }

    /// Morph or reposition a visible surface to `bounds`.
    pub fn morph_to(
        &mut self,
        bounds: Bounds<Pixels>,
        kind: MotionKind,
        policy: MotionPolicy,
        now: Instant,
    ) {
        self.open = true;
        self.rect.retarget_with(bounds, kind, policy, now);
        self.opacity
            .retarget_with(1., MotionKind::Reveal, policy, now);
    }

    /// Reveal the surface at `bounds` using [`MotionKind::Reveal`].
    pub fn reveal(&mut self, bounds: Bounds<Pixels>, policy: MotionPolicy, now: Instant) {
        self.morph_to(bounds, MotionKind::Reveal, policy, now);
    }

    /// Dismiss the surface toward `target_bounds`, disabling interactivity immediately.
    pub fn dismiss(&mut self, target_bounds: Bounds<Pixels>, policy: MotionPolicy, now: Instant) {
        self.open = false;
        self.rect
            .retarget_with(target_bounds, MotionKind::Dismiss, policy, now);
        self.opacity
            .retarget_with(0., MotionKind::Dismiss, policy, now);
    }

    /// Whether the surface is intended to stay open (rather than dismissing/hidden).
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Evaluate one coherent sample of geometry, opacity, visibility, and interactivity.
    pub fn sample(&self, now: Instant) -> TransformSample {
        let bounds = self.rect.bounds(now);
        let opacity = self.opacity.value(now).clamp(0., 1.);
        let moving = self.rect.is_moving(now) || self.opacity.is_moving(now);
        let visible = opacity > 0.005
            && f32::from(bounds.size.width) > 0.5
            && f32::from(bounds.size.height) > 0.5;
        let interactive = self.open && visible;
        TransformSample {
            bounds,
            opacity,
            moving,
            visible,
            interactive,
        }
    }
}

/// Apply sampled width, height, opacity, and clipping (`overflow_hidden`) to any [`Styled`] element.
pub fn apply_transform<E: Styled>(element: E, sample: TransformSample) -> E {
    element
        .w(sample.bounds.size.width)
        .h(sample.bounds.size.height)
        .opacity(sample.opacity)
        .overflow_hidden()
}

/// Coordinate a native surface's pointer input region with its sampled transform:
/// non-interactive (hidden or dismissing) surfaces pass clicks through immediately;
/// interactive surfaces restrict input to their current visible bounds.
pub fn sync_surface_input(window: &mut Window, sample: TransformSample) {
    if sample.interactive {
        set_input_bounds(window, &[sample.bounds]);
    } else {
        set_pass_through(window, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::value::{LEAVE, MORPH};

    #[test]
    fn surface_transform_reverses_mid_flight_without_jump_and_gates_input() {
        let t = Instant::now();
        let compact = Bounds {
            origin: point(px(20.), px(20.)),
            size: size(px(200.), px(48.)),
        };
        let expanded = Bounds {
            origin: point(px(20.), px(20.)),
            size: size(px(480.), px(260.)),
        };

        let mut surface = SurfaceTransform::new(compact, true, t);
        let initial = surface.sample(t);
        assert!(!initial.moving && initial.visible && initial.interactive);

        // Start expanding, then interrupt and reverse halfway through.
        surface.morph_to(expanded, MotionKind::Morph, MotionPolicy::standard(), t);
        let mid = t + Duration::from_millis(120);
        let mid_sample = surface.sample(mid);
        assert!(mid_sample.moving);
        assert!(mid_sample.bounds.size.width > compact.size.width);
        assert!(mid_sample.bounds.size.width < expanded.size.width);

        surface.morph_to(compact, MotionKind::Morph, MotionPolicy::standard(), mid);
        let reversed_start = surface.sample(mid);
        assert_eq!(reversed_start.bounds, mid_sample.bounds);

        let settled = surface.sample(mid + MORPH);
        assert!(!settled.moving);
        assert_eq!(settled.bounds, compact);

        // Dismissing immediately disables interactivity and clears visibility when done.
        surface.dismiss(compact, MotionPolicy::standard(), mid + MORPH);
        let leaving = surface.sample(mid + MORPH + Duration::from_millis(20));
        assert!(!leaving.interactive);
        let gone = surface.sample(mid + MORPH + LEAVE);
        assert!(!gone.moving && !gone.visible && !gone.interactive);
    }
}

//! Scalar interruptible motion, shared motion vocabulary, policy, and control feedback.
//! Monotonic time, position-continuous Hermite retargeting, no background frame loop.

use gpui::App;
use std::time::{Duration, Instant};

/// Short transitions for ordinary controls.
pub const CONTROL: Duration = Duration::from_millis(140);
/// A surface arriving from its anchor.
pub const ENTER: Duration = Duration::from_millis(200);
/// A surface disappearing.
pub const LEAVE: Duration = Duration::from_millis(130);
/// A contextual island or work surface changing its extent.
pub const MORPH: Duration = Duration::from_millis(280);

/// Shared motion vocabulary aligned with Baby Dragon UX transitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionKind {
    /// Immediate local press, hover, or selection acknowledgement.
    Feedback,
    /// Surface or control emerging from its logical anchor.
    Reveal,
    /// Surface or control receding toward its origin.
    Dismiss,
    /// Continuous expansion, contraction, or shape morph.
    Morph,
    /// Smooth repositioning of a visible element or surface.
    Reposition,
}

impl MotionKind {
    /// Default duration for this motion role when animation is enabled.
    pub const fn duration(self) -> Duration {
        match self {
            Self::Feedback => CONTROL,
            Self::Reveal => ENTER,
            Self::Dismiss => LEAVE,
            Self::Morph | Self::Reposition => MORPH,
        }
    }
}

/// Runtime animation policy respecting reduced motion and immediate keyboard interaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MotionPolicy {
    /// User prefers reduced motion (replace travel/morphs with immediate settle).
    pub reduced: bool,
    /// Interaction should settle immediately (e.g. keyboard invocation that should not delay typing).
    pub immediate: bool,
}

impl MotionPolicy {
    /// Read the active reduced-motion preference from the GPUI application context.
    pub fn from_app(cx: &App) -> Self {
        Self {
            reduced: cx.reduce_motion(),
            immediate: false,
        }
    }

    /// Standard animated policy with reduced motion disabled.
    pub const fn standard() -> Self {
        Self {
            reduced: false,
            immediate: false,
        }
    }

    /// Reduced-motion policy (zero duration).
    pub const fn reduced() -> Self {
        Self {
            reduced: true,
            immediate: false,
        }
    }

    /// Immediate policy for keyboard-invoked or initial layout snaps.
    pub const fn immediate() -> Self {
        Self {
            reduced: false,
            immediate: true,
        }
    }

    /// Effective duration for `kind` under this policy (`Duration::ZERO` when reduced or immediate).
    pub const fn duration(self, kind: MotionKind) -> Duration {
        if self.reduced || self.immediate {
            Duration::ZERO
        } else {
            kind.duration()
        }
    }
}

/// A scalar presentation value with position-continuous retargeting with bounded velocity.
/// Consumers request display frames only while this value is in motion.
#[derive(Clone, Copy, Debug)]
pub struct MotionValue {
    from: f32,
    target: f32,
    velocity: f32,
    started: Instant,
    duration: Duration,
}

impl MotionValue {
    /// Create a settled value.
    pub fn new(value: f32, now: Instant) -> Self {
        let value = if value.is_finite() { value } else { 0. };
        Self {
            from: value,
            target: value,
            velocity: 0.,
            started: now,
            duration: Duration::ZERO,
        }
    }

    /// Current target value.
    pub const fn target(&self) -> f32 {
        self.target
    }

    /// Reset immediately (keyboard interaction, reduced motion, initial layout).
    pub fn snap(&mut self, value: f32, now: Instant) {
        *self = Self::new(value, now);
    }

    /// Target a new value using a shared [`MotionKind`] and [`MotionPolicy`].
    pub fn retarget_with(
        &mut self,
        target: f32,
        kind: MotionKind,
        policy: MotionPolicy,
        now: Instant,
    ) {
        self.retarget(target, policy.duration(kind), now);
    }

    /// Target a new value without resetting the currently displayed position.
    pub fn retarget(&mut self, target: f32, duration: Duration, now: Instant) {
        if !target.is_finite() {
            return;
        }
        if duration.is_zero() {
            self.snap(target, now);
            return;
        }
        if target == self.target {
            return;
        }
        let moving = self.is_moving(now);
        let (from, velocity) = self.sample(now);
        self.from = from;
        self.target = target;
        // Hermite interpolation, with a bounded tangent toward the destination
        // to avoid overshooting it. An interrupted reversal decelerates naturally.
        let distance = target - from;
        let limit = 3. * distance.abs() / duration.as_secs_f32();
        self.velocity = if moving {
            velocity.clamp(-limit, limit)
        } else {
            2.5 * distance / duration.as_secs_f32()
        };
        self.started = now;
        self.duration = duration;
    }

    /// Current presentation value, evaluated from monotonic time.
    pub fn value(&self, now: Instant) -> f32 {
        self.sample(now).0
    }

    /// Whether a future frame is needed.
    pub fn is_moving(&self, now: Instant) -> bool {
        !self.duration.is_zero() && now.saturating_duration_since(self.started) < self.duration
    }

    fn sample(&self, now: Instant) -> (f32, f32) {
        if !self.is_moving(now) {
            return (self.target, 0.);
        }
        let seconds = self.duration.as_secs_f32();
        let t = now.saturating_duration_since(self.started).as_secs_f32() / seconds;
        let d = self.target - self.from;
        let tangent = self.velocity * seconds;
        let t2 = t * t;
        let t3 = t2 * t;
        let value = self.from + d * (3. * t2 - 2. * t3) + tangent * (t3 - 2. * t2 + t);
        let v = (d * (6. * t - 6. * t2) + tangent * (3. * t2 - 4. * t + 1.)) / seconds;
        (value, v)
    }
}

/// Interruptible `0.0..=1.0` control feedback scalar for press, hover, and selection emphasis.
#[derive(Clone, Copy, Debug)]
pub struct FeedbackMotion {
    emphasis: MotionValue,
}

impl FeedbackMotion {
    /// Start settled at `initial` (clamped to `0.0..=1.0`).
    pub fn new(initial: f32, now: Instant) -> Self {
        let initial = if initial.is_finite() {
            initial.clamp(0., 1.)
        } else {
            0.
        };
        Self {
            emphasis: MotionValue::new(initial, now),
        }
    }

    /// Retarget emphasis (`0.0..=1.0`) using [`MotionKind::Feedback`].
    pub fn set(&mut self, target: f32, policy: MotionPolicy, now: Instant) {
        let target = if target.is_finite() {
            target.clamp(0., 1.)
        } else {
            0.
        };
        self.emphasis
            .retarget_with(target, MotionKind::Feedback, policy, now);
    }

    /// Current clamped emphasis in `0.0..=1.0`.
    pub fn value(&self, now: Instant) -> f32 {
        self.emphasis.value(now).clamp(0., 1.)
    }

    /// Whether another frame is needed.
    pub fn is_moving(&self, now: Instant) -> bool {
        self.emphasis.is_moving(now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retarget_is_continuous_and_finishes_exactly() {
        let t = Instant::now();
        let mut v = MotionValue::new(100., t);
        v.retarget(300., MORPH, t);
        let mid = t + Duration::from_millis(90);
        let seen = v.value(mid);
        assert!(seen > 100. && seen < 300.);
        v.retarget(100., LEAVE, mid);
        assert_eq!(v.value(mid), seen);
        assert_eq!(v.value(mid + LEAVE), 100.);
        assert!(!v.is_moving(mid + LEAVE));
        v.retarget(200., Duration::ZERO, mid + LEAVE);
        assert_eq!(v.value(mid + LEAVE), 200.);
    }

    #[test]
    fn unchanged_target_never_restarts_a_frame() {
        let t = Instant::now();
        let mut v = MotionValue::new(0., t);
        v.retarget(1., ENTER, t);
        v.retarget(1., ENTER, t + Duration::from_millis(50));
        assert_eq!(v.value(t + ENTER), 1.);
        assert!(!v.is_moving(t + ENTER));
    }

    #[test]
    fn policy_honors_reduced_and_immediate_modes() {
        let t = Instant::now();
        assert_eq!(MotionPolicy::standard().duration(MotionKind::Reveal), ENTER);
        assert_eq!(
            MotionPolicy::reduced().duration(MotionKind::Morph),
            Duration::ZERO
        );
        assert_eq!(
            MotionPolicy::immediate().duration(MotionKind::Feedback),
            Duration::ZERO
        );

        let mut fb = FeedbackMotion::new(0., t);
        fb.set(1., MotionPolicy::immediate(), t);
        assert_eq!(fb.value(t), 1.);
        assert!(!fb.is_moving(t));
    }
}

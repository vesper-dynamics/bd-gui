//! Shared, interruptible UI motion. Monotonic time, no background frame loop.
use std::time::{Duration, Instant};

/// Short transitions for ordinary controls.
pub const CONTROL: Duration = Duration::from_millis(140);
/// A surface arriving from its anchor.
pub const ENTER: Duration = Duration::from_millis(200);
/// A surface disappearing.
pub const LEAVE: Duration = Duration::from_millis(130);
/// A contextual island changing its extent.
pub const MORPH: Duration = Duration::from_millis(280);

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
    /// Reset immediately (keyboard interaction, reduced motion, initial layout).
    pub fn snap(&mut self, value: f32, now: Instant) {
        *self = Self::new(value, now);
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
        let moving = self.moving(now);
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
    pub fn moving(&self, now: Instant) -> bool {
        !self.duration.is_zero() && now.saturating_duration_since(self.started) < self.duration
    }
    fn sample(&self, now: Instant) -> (f32, f32) {
        if !self.moving(now) {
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
        assert!(!v.moving(mid + LEAVE));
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
        assert!(!v.moving(t + ENTER));
    }
}

/// A contextual surface that remains visible while useful, then fades away.
/// The host supplies interaction, hold conditions (menus, paused media, drag)
/// and an explicit monotonic time. It does not own a polling loop.
pub struct ContextChrome {
    interacted: Option<Instant>,
    target_visible: bool,
    opacity: MotionValue,
}
impl ContextChrome {
    /// Begin visible and settled.
    pub fn new(now: Instant) -> Self {
        Self {
            interacted: Some(now),
            target_visible: true,
            opacity: MotionValue::new(1., now),
        }
    }
    /// An ordinary pointer or keyboard action makes the surface available.
    pub fn interact(&mut self, now: Instant) {
        self.interacted = Some(now);
    }
    /// The pointer left the complete surface.
    pub fn leave(&mut self) {
        self.interacted = None;
    }
    /// Update a finite visibility target. Returns whether it needs a repaint.
    pub fn update(&mut self, now: Instant, hold: Duration, pinned: bool, reduced: bool) -> bool {
        let next = pinned
            || self
                .interacted
                .is_some_and(|t| now.saturating_duration_since(t) < hold);
        let changed = next != self.target_visible;
        self.target_visible = next;
        self.opacity.retarget(
            if next { 1. } else { 0. },
            if reduced {
                Duration::ZERO
            } else if next {
                ENTER
            } else {
                LEAVE
            },
            now,
        );
        changed || self.opacity.moving(now)
    }
    /// Current clamped alpha.
    pub fn opacity(&self, now: Instant) -> f32 {
        self.opacity.value(now).clamp(0., 1.)
    }
    /// A display frame is required only during a transition.
    pub fn moving(&self, now: Instant) -> bool {
        self.opacity.moving(now)
    }
}

#[cfg(test)]
mod chrome_tests {
    use super::*;
    #[test]
    fn contextual_controls_pin_hide_and_reveal_without_jumps() {
        let now = Instant::now();
        let hold = Duration::from_secs(2);
        let mut c = ContextChrome::new(now);
        c.update(now + hold, hold, true, false);
        assert_eq!(c.opacity(now + hold), 1.);
        c.leave();
        c.update(now + hold, hold, false, false);
        assert_eq!(c.opacity(now + hold + LEAVE), 0.);
        let end = now + hold + LEAVE;
        c.interact(end);
        c.update(end, hold, false, false);
        assert_eq!(c.opacity(end + ENTER), 1.);
        c.leave();
        c.update(end + ENTER, hold, false, true);
        assert_eq!(c.opacity(end + ENTER), 0.);
    }
}

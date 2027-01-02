//! Contextual chrome visibility controller with hold, pin, and reduced-motion support.

use super::value::{MotionKind, MotionPolicy, MotionValue};
use std::time::{Duration, Instant};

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
    pub fn update(
        &mut self,
        now: Instant,
        hold: Duration,
        pinned: bool,
        policy: MotionPolicy,
    ) -> bool {
        let next = pinned
            || self
                .interacted
                .is_some_and(|t| now.saturating_duration_since(t) < hold);
        let changed = next != self.target_visible;
        self.target_visible = next;
        let (target, kind) = if next {
            (1., MotionKind::Reveal)
        } else {
            (0., MotionKind::Dismiss)
        };
        self.opacity.retarget_with(target, kind, policy, now);
        changed || self.opacity.is_moving(now)
    }

    /// Current clamped alpha.
    pub fn opacity(&self, now: Instant) -> f32 {
        self.opacity.value(now).clamp(0., 1.)
    }

    /// A display frame is required only during a transition.
    pub fn is_moving(&self, now: Instant) -> bool {
        self.opacity.is_moving(now)
    }
}

#[cfg(test)]
mod chrome_tests {
    use super::*;
    use crate::motion::{ENTER, LEAVE};

    #[test]
    fn contextual_controls_pin_hide_and_reveal_without_jumps() {
        let now = Instant::now();
        let hold = Duration::from_secs(2);
        let mut c = ContextChrome::new(now);
        c.update(now + hold, hold, true, MotionPolicy::standard());
        assert_eq!(c.opacity(now + hold), 1.);
        c.leave();
        c.update(now + hold, hold, false, MotionPolicy::standard());
        assert_eq!(c.opacity(now + hold + LEAVE), 0.);
        let end = now + hold + LEAVE;
        c.interact(end);
        c.update(end, hold, false, MotionPolicy::standard());
        assert_eq!(c.opacity(end + ENTER), 1.);
        c.leave();
        c.update(end + ENTER, hold, false, MotionPolicy::reduced());
        assert_eq!(c.opacity(end + ENTER), 0.);
    }
}

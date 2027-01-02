//! Pointer, keyboard, wheel, touch, and direct-manipulation input primitives.

use super::focus::FocusDirection;
use gpui::{Bounds, KeyDownEvent, Pixels, Point, ScrollDelta, px};

pub use gpui::{
    ClickEvent, ClipboardItem, CursorStyle, KeyUpEvent, Keystroke, Modifiers, MouseButton,
    MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent, PlatformInput, ScrollEvent,
};

/// Logical pixel distance a pointer must travel before a press becomes a deliberate drag.
pub const DRAG_THRESHOLD_PX: f32 = 6.0;

/// Whether `event` is an unmodified Escape key press.
pub fn is_escape(event: &KeyDownEvent) -> bool {
    let k = &event.keystroke;
    k.key == "escape" && !(k.modifiers.control || k.modifiers.alt || k.modifiers.platform)
}

/// Whether `event` is an unmodified Enter or Space activation key press.
pub fn is_activate_key(event: &KeyDownEvent) -> bool {
    let k = &event.keystroke;
    matches!(k.key.as_str(), "enter" | "space")
        && !event.prefer_character_input
        && !(k.modifiers.control || k.modifiers.alt || k.modifiers.platform || k.modifiers.function)
}

/// Returns the keyboard traversal direction if `event` is a plain Tab or Shift+Tab.
pub fn tab_direction(event: &KeyDownEvent) -> Option<FocusDirection> {
    let k = &event.keystroke;
    let m = &k.modifiers;
    if k.key == "tab"
        && !event.prefer_character_input
        && !(m.control || m.alt || m.platform || m.function)
    {
        Some(if m.shift {
            FocusDirection::Previous
        } else {
            FocusDirection::Next
        })
    } else {
        None
    }
}

/// Whether the primary platform command modifier (Ctrl on Linux/Windows, Platform on macOS) is held.
pub fn has_primary_modifier(modifiers: &Modifiers) -> bool {
    #[cfg(target_os = "macos")]
    {
        modifiers.platform
    }
    #[cfg(not(target_os = "macos"))]
    {
        modifiers.control
    }
}

/// Tracks pointer movement from an initial press to distinguish a tap/click from a deliberate drag.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragThreshold {
    origin: Point<Pixels>,
    threshold: f32,
    engaged: bool,
}

impl DragThreshold {
    /// Start tracking from `origin` with the standard [`DRAG_THRESHOLD_PX`] threshold.
    pub const fn start(origin: Point<Pixels>) -> Self {
        Self {
            origin,
            threshold: DRAG_THRESHOLD_PX,
            engaged: false,
        }
    }

    /// Update with a new pointer position; returns `true` once the drag threshold has been crossed.
    pub fn update(&mut self, position: Point<Pixels>) -> bool {
        if !self.engaged {
            let dx = f32::from(position.x - self.origin.x);
            let dy = f32::from(position.y - self.origin.y);
            if (dx * dx + dy * dy).sqrt() >= self.threshold {
                self.engaged = true;
            }
        }
        self.engaged
    }

    /// Whether the gesture has crossed into an active drag.
    pub const fn is_engaged(&self) -> bool {
        self.engaged
    }
}

/// Axis for a direct-manipulation linear track (slider, scrubber, or splitter).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackAxis {
    /// Left (`0.0`) to right (`1.0`).
    Horizontal,
    /// Bottom (`0.0`) to top (`1.0`) or top-to-bottom depending on caller mapping;
    /// `fraction_at` maps top (`0.0`) to bottom (`1.0`).
    Vertical,
}

/// Stateless coordinate mapper for direct-manipulation linear tracks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinearTrack {
    /// Logical bounds of the interactive track.
    pub bounds: Bounds<Pixels>,
    /// Orientation of the track.
    pub axis: TrackAxis,
}

impl LinearTrack {
    /// Map a pointer position to a clamped normalized fraction in `0.0..=1.0`.
    pub fn fraction_at(self, position: Point<Pixels>) -> f32 {
        let (pos, start, extent) = match self.axis {
            TrackAxis::Horizontal => (
                f32::from(position.x),
                f32::from(self.bounds.origin.x),
                f32::from(self.bounds.size.width),
            ),
            TrackAxis::Vertical => (
                f32::from(position.y),
                f32::from(self.bounds.origin.y),
                f32::from(self.bounds.size.height),
            ),
        };
        if !extent.is_finite() || extent <= 0. {
            return 0.;
        }
        ((pos - start) / extent).clamp(0., 1.)
    }

    /// Apply a signed step delta to `current`, clamping to `0.0..=1.0`.
    pub fn step(current: f32, delta: f32) -> f32 {
        if !current.is_finite() {
            return 0.;
        }
        let delta = if delta.is_finite() { delta } else { 0. };
        (current + delta).clamp(0., 1.)
    }
}

/// Normalize a GPUI [`ScrollDelta`] (wheel lines or touchpad pixels) into signed vertical steps.
/// Positive values correspond to scrolling up/increasing; negative to scrolling down/decreasing.
pub fn wheel_step(delta: ScrollDelta, line_height: Pixels) -> f32 {
    let lh = f32::from(line_height).max(1.);
    match delta {
        ScrollDelta::Lines(pt) => pt.y,
        ScrollDelta::Pixels(pt) => f32::from(pt.y) / lh,
    }
}

/// Convenience constructor for a zero-origin logical point.
pub fn zero_point() -> Point<Pixels> {
    Point::new(px(0.), px(0.))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, size};

    #[test]
    fn drag_threshold_distinguishes_tap_from_drag() {
        let mut drag = DragThreshold::start(point(px(10.), px(10.)));
        assert!(!drag.update(point(px(13.), px(12.))));
        assert!(!drag.is_engaged());
        assert!(drag.update(point(px(17.), px(10.))));
        assert!(drag.is_engaged());
    }

    #[test]
    fn linear_track_clamps_pointer_and_steps() {
        let track = LinearTrack {
            bounds: Bounds {
                origin: point(px(100.), px(20.)),
                size: size(px(200.), px(24.)),
            },
            axis: TrackAxis::Horizontal,
        };
        assert_eq!(track.fraction_at(point(px(50.), px(30.))), 0.);
        assert!((track.fraction_at(point(px(200.), px(30.))) - 0.5).abs() < 0.001);
        assert_eq!(track.fraction_at(point(px(400.), px(30.))), 1.);
        assert_eq!(LinearTrack::step(0.95, 0.2), 1.);
        assert_eq!(LinearTrack::step(0.05, -0.2), 0.);
    }
}

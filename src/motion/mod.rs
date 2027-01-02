//! Shared, interruptible UI motion for Baby Dragon.
//!
//! All transitions build on [`MotionValue`] with monotonic time, bounded-velocity
//! Hermite retargeting, reduced-motion/keyboard-immediate policy, and zero idle
//! frame requests once settled.

pub(crate) mod chrome;
pub(crate) mod composite;
pub(crate) mod value;

pub use chrome::ContextChrome;
pub use composite::{
    MotionPoint, MotionRect, MotionSize, SurfaceTransform, TransformSample, apply_transform,
    sync_surface_input,
};
pub use value::{
    CONTROL, ENTER, FeedbackMotion, LEAVE, MORPH, MotionKind, MotionPolicy, MotionValue,
};

use gpui::Window;

/// Request a display frame on `window` only while `moving` is true, ensuring zero
/// idle frame work once motion settles.
pub fn request_frame_if_moving(moving: bool, window: &mut Window) {
    if moving {
        window.request_animation_frame();
    }
}

//! Continuous, in-flow work surface with an interruptible contextual side region.
use crate::{
    Role, SIDEBAR_RAIL_WIDTH, color,
    motion::{MotionKind, MotionPolicy, MotionValue},
};
use gpui::{Div, IntoElement, Window, div, prelude::*, px};
use std::time::Instant;

/// Edge at which a contextual region grows into the existing work surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceSide {
    /// A leading region, such as a project or folder browser.
    Leading,
    /// A trailing region, such as a detail or inspector view.
    Trailing,
}

/// Presentation state for a window-wide, adaptive work surface.
/// The host owns the work and the open/closed intent, including persistent
/// content entities, selection, and scroll handles. The surface only animates
/// their arrangement; it neither replaces the work nor runs its own frame loop.
pub struct WorkSurface {
    side: SurfaceSide,
    expanded_width: f32,
    minimum_content: f32,
    width: MotionValue,
}

impl WorkSurface {
    /// Start with a discoverable collapsed rail. Widths are logical pixels.
    pub fn new(side: SurfaceSide, expanded_width: f32, minimum_content: f32) -> Self {
        Self {
            side,
            expanded_width: expanded_width.max(SIDEBAR_RAIL_WIDTH),
            minimum_content: minimum_content.max(0.),
            width: MotionValue::new(SIDEBAR_RAIL_WIDTH, Instant::now()),
        }
    }

    fn sample(
        &mut self,
        expanded: bool,
        available: f32,
        policy: MotionPolicy,
        now: Instant,
    ) -> (f32, f32) {
        let rail = SIDEBAR_RAIL_WIDTH.min(available.max(0.));
        let limit = (available - self.minimum_content)
            .max(rail)
            .min(self.expanded_width);
        let target = if expanded { limit } else { rail };
        self.width
            .retarget_with(target, MotionKind::Morph, policy, now);
        (rail, self.width.value(now).clamp(rail, limit))
    }

    /// Compose persistent work, a fixed edge toggle, and a contextual side body.
    /// Call with the host's current open/closed intent on each render. Both the
    /// content and side region take part in real layout, so painted geometry and
    /// pointer targets move together. The toggle stays on its own rail.
    /// `work` should be a persistent view or element tree with stable identities.
    /// The contextual body is removed from the input tree when fully closed.
    pub fn render(
        &mut self,
        window: &mut Window,
        expanded: bool,
        policy: MotionPolicy,
        work: impl IntoElement,
        toggle: impl IntoElement,
        contextual: impl IntoElement,
    ) -> Div {
        let now = Instant::now();
        let (rail, width) = self.sample(
            expanded,
            f32::from(window.viewport_size().width),
            policy,
            now,
        );
        if self.width.is_moving(now) {
            window.request_animation_frame();
        }
        let rail = div()
            .w(px(rail))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .items_center()
            .py_1()
            // Pointer activation changes layout, not the current text/input focus.
            // Keyboard users can still tab to and activate the toggle normally.
            .capture_any_mouse_down(|event, window, cx| {
                if event.button == gpui::MouseButton::Left && window.focused(cx).is_some() {
                    window.prevent_default();
                }
            })
            .child(toggle);
        let body = div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .overflow_hidden()
            .child(contextual);
        let mut region = div()
            .w(px(width))
            .h_full()
            .flex_none()
            .flex()
            .overflow_hidden()
            .bg(color(Role::Panel))
            .border_color(color(Role::Border));
        let visible = width > SIDEBAR_RAIL_WIDTH;
        region = match self.side {
            SurfaceSide::Leading => region
                .border_r_1()
                .child(rail)
                .when(visible, |d| d.child(body)),
            SurfaceSide::Trailing => region
                .border_l_1()
                .when(visible, |d| d.child(body))
                .child(rail),
        };
        let work = div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .overflow_hidden()
            .child(work);
        let root = div().size_full().flex().overflow_hidden();
        match self.side {
            SurfaceSide::Leading => root.child(region).child(work),
            SurfaceSide::Trailing => root.child(work).child(region),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::MORPH;

    #[test]
    fn open_reverse_and_resize_preserve_the_continuous_layout() {
        let mut surface = WorkSurface::new(SurfaceSide::Trailing, 280., 320.);
        let now = Instant::now();
        assert_eq!(
            surface.sample(true, 800., MotionPolicy::standard(), now).1,
            SIDEBAR_RAIL_WIDTH
        );
        let halfway = now + MORPH / 2;
        let width = surface
            .sample(true, 800., MotionPolicy::standard(), halfway)
            .1;
        assert!(width > SIDEBAR_RAIL_WIDTH && width < 280.);
        assert_eq!(
            surface
                .sample(false, 800., MotionPolicy::standard(), halfway)
                .1,
            width
        );
        assert_eq!(
            surface
                .sample(false, 800., MotionPolicy::standard(), halfway + MORPH)
                .1,
            SIDEBAR_RAIL_WIDTH
        );
        assert_eq!(
            surface
                .sample(true, 480., MotionPolicy::reduced(), halfway + MORPH)
                .1,
            160.
        );
        assert_eq!(
            surface
                .sample(true, 800., MotionPolicy::reduced(), halfway + MORPH)
                .1,
            280.
        );
        assert!(!surface.width.is_moving(halfway + MORPH));
    }
}

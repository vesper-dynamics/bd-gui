//! Fullscreen and immersive surface with auto-revealing/receding contextual chrome.

use crate::{
    motion::{ContextChrome, request_frame_if_moving},
    runtime::app::{is_fullscreen, toggle_fullscreen},
};
use gpui::{Div, IntoElement, MouseMoveEvent, Window, div, prelude::*};
use std::time::{Duration, Instant};

/// Full-bleed primary surface whose contextual header and floating controls reveal
/// on deliberate interaction, stay pinned while menus or playback controls require
/// them, and recede smoothly to idle when attention returns to the content.
pub struct ImmersiveSurface {
    chrome: ContextChrome,
    hold: Duration,
}

impl ImmersiveSurface {
    /// Create an immersive surface with a contextual chrome hold duration (e.g. `2s`).
    pub fn new(hold: Duration) -> Self {
        Self {
            chrome: ContextChrome::new(Instant::now()),
            hold,
        }
    }

    /// Reveal chrome in response to pointer motion, key input, or touch.
    pub fn interact(&mut self, now: Instant) {
        self.chrome.interact(now);
    }

    /// Allow chrome to recede once the pointer leaves the surface.
    pub fn leave(&mut self) {
        self.chrome.leave();
    }

    /// Advance contextual chrome visibility and return `(opacity, moving)`.
    pub fn sample(&mut self, now: Instant, pinned: bool, reduced: bool) -> (f32, bool) {
        self.chrome.update(now, self.hold, pinned, reduced);
        (self.chrome.opacity(now), self.chrome.moving(now))
    }

    /// Whether the host window is currently fullscreen.
    pub fn is_fullscreen(window: &Window) -> bool {
        is_fullscreen(window)
    }

    /// Toggle fullscreen on the host window while keeping underlying state intact.
    pub fn toggle_fullscreen(window: &mut Window) {
        toggle_fullscreen(window);
    }

    /// Compose full-bleed `content` with auto-receding `top_chrome` and `bottom_chrome` overlays.
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        window: &mut Window,
        pinned: bool,
        reduced: bool,
        content: impl IntoElement,
        top_chrome: Option<impl IntoElement>,
        bottom_chrome: Option<impl IntoElement>,
        on_interact: impl Fn(&MouseMoveEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Div {
        let now = Instant::now();
        let (opacity, moving) = self.sample(now, pinned, reduced);
        request_frame_if_moving(moving, window);
        let visible = opacity > 0.01;

        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .on_mouse_move(on_interact)
            .child(div().size_full().child(content))
            .when_some(top_chrome.filter(|_| visible), |d, top| {
                d.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .opacity(opacity)
                        .child(top),
                )
            })
            .when_some(bottom_chrome.filter(|_| visible), |d, bottom| {
                d.child(
                    div()
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .right_0()
                        .opacity(opacity)
                        .child(bottom),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::{ENTER, LEAVE};

    #[test]
    fn immersive_chrome_pins_recedes_to_idle_and_reveals_again() {
        let mut surf = ImmersiveSurface::new(Duration::from_secs(2));
        let now = Instant::now();
        let (op, _) = surf.sample(now + Duration::from_secs(3), true, false);
        assert_eq!(op, 1.);

        surf.leave();
        let t_leave = now + Duration::from_secs(3);
        let _ = surf.sample(t_leave, false, false);
        let (gone_op, gone_moving) = surf.sample(t_leave + LEAVE, false, false);
        assert_eq!(gone_op, 0.);
        assert!(!gone_moving);

        let t_back = t_leave + LEAVE;
        surf.interact(t_back);
        let _ = surf.sample(t_back, false, false);
        let (back_op, back_moving) = surf.sample(t_back + ENTER, false, false);
        assert_eq!(back_op, 1.);
        assert!(!back_moving);
    }
}

//! Unified application header: left actions/menu, middle context/navigation, right window controls.

use crate::{
    appearance::{Space, SurfaceRole, apply_surface},
    surfaces::chrome::{drag_spacer, header_window_buttons, titlebar_shell},
};
use gpui::{App, ClickEvent, Div, IntoElement, Window, div, prelude::*, px};

/// Unified 42px application header combining window chrome, app actions, context/navigation,
/// drag space, and optional client-decorated window buttons.
///
/// - **Left:** application actions or `header_menu_region`.
/// - **Middle:** current location, title, or tabs alongside real drag space.
/// - **Right:** trailing contextual controls and window buttons (when client-decorated).
pub struct AppHeader {
    left: Option<gpui::AnyElement>,
    middle: Option<gpui::AnyElement>,
    right: Option<gpui::AnyElement>,
    opacity: f32,
}

impl Default for AppHeader {
    fn default() -> Self {
        Self::new()
    }
}

impl AppHeader {
    /// Start an empty unified header.
    pub fn new() -> Self {
        Self {
            left: None,
            middle: None,
            right: None,
            opacity: 1.0,
        }
    }

    /// Leading application actions or expanding header menu strip.
    pub fn left(mut self, element: impl IntoElement) -> Self {
        self.left = Some(element.into_any_element());
        self
    }

    /// Center contextual identity, breadcrumbs, or tab strip.
    pub fn middle(mut self, element: impl IntoElement) -> Self {
        self.middle = Some(element.into_any_element());
        self
    }

    /// Trailing contextual actions placed before the window buttons.
    pub fn right(mut self, element: impl IntoElement) -> Self {
        self.right = Some(element.into_any_element());
        self
    }

    /// Optional opacity for immersive receding headers (`0.0..=1.0`).
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = if opacity.is_finite() {
            opacity.clamp(0., 1.)
        } else {
            1.
        };
        self
    }

    /// Render the unified header inside [`titlebar_shell`] with negotiated window controls.
    pub fn render(
        self,
        window: &Window,
        on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Div {
        let mut bar = apply_surface(titlebar_shell(), SurfaceRole::Content)
            .gap(Space::SM)
            .opacity(self.opacity);
        if let Some(left) = self.left {
            bar = bar.child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(Space::XS)
                    .child(left),
            );
        }
        if let Some(middle) = self.middle {
            bar = bar.child(
                div()
                    .flex_none()
                    .min_w(px(0.))
                    .flex()
                    .items_center()
                    .child(middle),
            );
        }
        let client_decorations = matches!(
            window.window_decorations(),
            gpui::Decorations::Client { .. }
        );
        bar = bar.child(drag_spacer(client_decorations));
        if let Some(right) = self.right {
            bar = bar.child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(Space::XS)
                    .child(right),
            );
        }
        bar.child(header_window_buttons(window, on_close))
    }
}

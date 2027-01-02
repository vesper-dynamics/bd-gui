//! Modal dialog backdrop and framed overlay cards.
use crate::appearance::{
    BorderRole, Elevation, Shape, Space, SurfaceRole, TextRole, apply_elevation, apply_surface,
    apply_text, border_style, palette,
};
use gpui::{Div, SharedString, div, prelude::*, px};

/// Full-window translucent scrim that occludes underlying pointer events.
/// This is presentation, not a modal keyboard/focus barrier. The host must
/// gate or remove underlying actions and route focus until explicitly dismissed.
pub fn modal_backdrop() -> Div {
    div()
        .absolute()
        .inset_0()
        .occlude()
        .bg(palette().scrim)
        .flex()
        .items_center()
        .justify_center()
        .p(Space::XL)
}

/// Framed modal dialog surface with title header and bounded width.
pub fn modal_card(title: impl Into<SharedString>, max_width_px: f32) -> Div {
    apply_elevation(
        apply_surface(div(), SurfaceRole::Overlay)
            .rounded(Shape::lg())
            .w_full()
            .max_w(px(max_width_px))
            .p(Space::LG)
            .flex()
            .flex_col()
            .gap(Space::MD),
        Elevation::Overlay,
    )
    .child(
        apply_text(
            div()
                .pb(Space::SM)
                .border_b_1()
                .border_color(border_style(BorderRole::Hairline).color),
            TextRole::Title,
        )
        .child(title.into()),
    )
}
